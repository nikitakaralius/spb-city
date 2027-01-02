use super::{CASCADES, Job, ShadowCanvas, ShadowFrame, ShadowMap, ShadowSplit, aim_sun, shadow_matrix, sun_camera};
use crate::pass::Casters;
use gpu::scene::TargetKey;
use shared::js;
use shared::math::Vec3;

const CALL_COST: f64 = 400.;
/// На какую долю стороны карта может отстать от игрока.
const DRIFT: [f64; CASCADES] = [0.16, 0.1, 0.08];
const MAX_AGE: [f64; CASCADES] = [150., 300., 600.];

/// Как обновлять тени в этом кадре.
#[derive(Clone, Copy, Debug)]
pub struct StreamingFrame {
    pub is_low: bool,
    /// памятники в ближней тени грубее
    pub is_lite: bool,
    /// через сколько кадров собирать среднюю карту
    pub compose_interval: u32,
    /// собрать ближнюю карту
    pub draws_near: bool,
    /// в кадре и так много работы
    pub can_wait: bool,
}

/// Тени компьютера. Ближняя и средняя карты хранятся без движущихся предметов, их дорисовывают поверх копии.
#[derive(Debug)]
pub struct StreamingCascades {
    still: [Option<TargetKey>; 2],
    spare: Option<TargetKey>,
    job: Option<Job>,
    jobs: u32,
    budget: f64,
    /// None: всё устарело
    last_frame: Option<i64>,
    frames_since_compose: u32,
    /// ближнюю карту рисуют каждый кадр целиком: солнце движется
    is_near_direct: bool,
    is_lite: bool,
    waited_frames: u32,
    previous_sun: Vec3,
}

impl Default for StreamingCascades {
    fn default() -> Self {
        Self {
            still: [None; 2],
            spare: None,
            job: None,
            jobs: 0,
            budget: 100_000.,
            last_frame: None,
            frames_since_compose: 0,
            is_near_direct: false,
            is_lite: true,
            waited_frames: 0,
            previous_sun: Vec3::ZERO,
        }
    }
}

impl StreamingCascades {
    /// Рисуется ли карта по частям.
    pub fn is_busy(&self) -> bool {
        self.job.is_some()
    }

    fn start(&mut self, canvas: &mut impl ShadowCanvas, maps: &[ShadowMap; CASCADES], frame: &ShadowFrame, cascade: usize) {
        let size = maps[cascade].size;
        self.spare.get_or_insert_with(|| canvas.create_map(size, false));
        self.jobs += 1;
        let (half_size, drawn) = (frame.half_sizes[cascade], frame.drawn(cascade));
        let mut camera = sun_camera();
        aim_sun(&mut camera, size, drawn.center, half_size, frame.sun, cascade == 0);
        self.job = Some(Job { cascade, half_size, drawn, camera, split: ShadowSplit::new(self.jobs, self.budget, CALL_COST) });
    }

    fn limit_landmarks(&self, canvas: &mut impl ShadowCanvas, cascade: usize) {
        if cascade > 0 || self.is_lite {
            canvas.limit_landmarks(Some(cascade + 1));
        }
    }

    fn run(&mut self, canvas: &mut impl ShadowCanvas, maps: &mut [ShadowMap; CASCADES], is_whole: bool) {
        let (Some(mut job), Some(spare)) = (self.job.take(), self.spare) else { return };
        self.limit_landmarks(canvas, job.cascade);
        loop {
            if job.split.parts_done == 0 {
                canvas.clear(spare);
            }
            job.split.set_budget(self.budget);
            canvas.draw(spare, &job.camera, job.cascade, Casters::Still, Some(&mut job.split));
            job.split.parts_done += 1;
            if !is_whole || job.split.is_done() {
                break;
            }
        }
        canvas.limit_landmarks(None);
        if job.split.is_done() {
            self.apply(canvas, maps, job, spare);
        } else {
            self.job = Some(job);
        }
    }

    fn apply(&mut self, canvas: &mut impl ShadowCanvas, maps: &mut [ShadowMap; CASCADES], job: Job, ready: TargetKey) {
        let cascade = job.cascade;
        let map = &mut maps[cascade];
        if cascade > 1 {
            self.spare = Some(std::mem::replace(&mut map.target, ready));
            canvas.show_map(cascade, ready);
        } else {
            self.spare = self.still[cascade].replace(ready);
            if cascade > 0 {
                self.frames_since_compose = 1_000_000_000;
            } else {
                self.is_near_direct = false;
            }
        }
        map.drawn = Some(job.drawn);
        map.half_size = Some(job.half_size);
        map.camera = job.camera;
        if cascade != 1 {
            canvas.show_matrix(cascade, shadow_matrix(&map.camera));
        }
    }

    fn compose(&mut self, canvas: &mut impl ShadowCanvas, maps: &[ShadowMap; CASCADES], cascade: usize) {
        let (map, Some(still)) = (&maps[cascade], self.still[cascade]) else { return };
        canvas.copy(still, map.target);
        canvas.draw(map.target, &map.camera, cascade, Casters::Moving, None);
        if cascade > 0 {
            canvas.show_matrix(1, shadow_matrix(&map.camera));
            self.frames_since_compose = 0;
        }
    }

    fn draw_near_whole(&mut self, canvas: &mut impl ShadowCanvas, near: &mut ShadowMap, frame: &ShadowFrame) {
        aim_sun(&mut near.camera, near.size, frame.center(0), frame.half_sizes[0], frame.sun, true);
        self.limit_landmarks(canvas, 0);
        canvas.clear(near.target);
        canvas.draw(near.target, &near.camera, 0, Casters::All, None);
        canvas.limit_landmarks(None);
        canvas.show_matrix(0, shadow_matrix(&near.camera));
        self.is_near_direct = true;
    }

    /// Самая устаревшая карта; None: всё ещё годится.
    fn choose(maps: &[ShadowMap; CASCADES], frame: &ShadowFrame, drifts: [f64; CASCADES], is_sun_jump: bool) -> Option<usize> {
        let (mut chosen, mut best) = (None, 1.);
        for (cascade, map) in maps.iter().enumerate().skip(usize::from(is_sun_jump)) {
            let Some(drawn) = map.drawn else { continue };
            let age = (frame.frame - drawn.frame) as f64;
            let sun_turn = 1. - drawn.sun.dot(frame.sun);
            let is_new_scene = drawn.scene_version != frame.scene_version && age > if cascade > 0 { 12. } else { 40. };
            let urgency = [
                (drifts[cascade] / DRIFT[cascade]) * if cascade > 0 { 1. } else { 3. },
                age / MAX_AGE[cascade],
                if is_new_scene { 1.01 + age / 1000. } else { 0. },
                if sun_turn > 0.00001 { 1. + sun_turn * 1000. + age * 0.1 } else { 0. },
            ]
            .into_iter()
            .fold(f64::NEG_INFINITY, js::max);
            if urgency > best {
                (chosen, best) = (Some(cascade), urgency);
            }
        }
        chosen
    }

    pub(super) fn step(
        &mut self,
        canvas: &mut impl ShadowCanvas,
        maps: &mut [ShadowMap; CASCADES],
        frame: &ShadowFrame,
        plan: StreamingFrame,
    ) {
        self.is_lite = plan.is_lite;
        let is_sun_jump = self.previous_sun.dot(frame.sun) < 1. - 1e-9 && frame.frame > 9;
        self.previous_sun = frame.sun;
        let is_fresh = self.last_frame.is_some_and(|last| frame.frame >= last)
            && self.still.iter().all(Option::is_some)
            && maps.iter().zip(frame.half_sizes).all(|(map, half_size)| map.drawn.is_some() && map.half_size == Some(half_size));
        self.last_frame = Some(frame.frame);
        if !is_fresh {
            for cascade in [1, 2, 0] {
                self.start(canvas, maps, frame, cascade);
                self.run(canvas, maps, true);
            }
            self.compose(canvas, maps, 1);
            return self.compose(canvas, maps, 0);
        }
        let drifts = std::array::from_fn(|cascade| {
            let center = maps[cascade].drawn.map_or(Vec3::ZERO, |drawn| drawn.center);
            center.distance(frame.center(cascade)) / frame.half_sizes[cascade]
        });
        self.budget = (if plan.is_low { 80_000. } else { 120_000. }) * if is_sun_jump || drifts[0] > 0.5 { 1.6 } else { 1. };
        let is_far_job_late = |job: &Job| {
            let (done, all) = job.split.progress();
            job.cascade > 0 && !is_sun_jump && drifts[0] > 0.45 && f64::from(done) < f64::from(all) * 0.6
        };
        if self.job.as_ref().is_some_and(is_far_job_late) {
            self.job = None;
        }
        if self.job.is_none()
            && let Some(cascade) = Self::choose(maps, frame, drifts, is_sun_jump)
        {
            self.start(canvas, maps, frame, cascade);
        }
        self.frames_since_compose = self.frames_since_compose.saturating_add(1);
        let (mut did_run, mut draws_near) = (false, plan.draws_near);
        match &self.job {
            Some(job) if !(plan.can_wait && self.waited_frames < 2) => {
                let is_near = job.cascade == 0;
                self.waited_frames = 0;
                if self.frames_since_compose <= plan.compose_interval * 2 {
                    self.run(canvas, maps, false);
                    did_run = true;
                    draws_near |= is_near && self.job.is_none();
                }
            }
            _ => self.waited_frames += 1,
        }
        if is_sun_jump || self.is_near_direct {
            self.draw_near_whole(canvas, &mut maps[0], frame);
        } else if draws_near {
            self.compose(canvas, maps, 0);
        }
        if !did_run && self.frames_since_compose >= plan.compose_interval {
            self.compose(canvas, maps, 1);
        }
    }

    pub(super) fn reset(&mut self) {
        self.last_frame = None;
    }

    pub(super) fn free(&mut self, canvas: &mut impl ShadowCanvas) {
        self.job = None;
        let kept = std::mem::take(&mut self.still);
        for target in kept.into_iter().chain([self.spare.take()]).flatten() {
            canvas.remove_map(target);
        }
    }
}
