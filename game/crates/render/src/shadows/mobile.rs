use super::{CASCADES, Drawn, Job, ShadowCanvas, ShadowFrame, ShadowMap, ShadowSplit, aim_sun, shadow_matrix, sun_camera};
use crate::pass::Casters;
use gpu::scene::TargetKey;

const BUDGET: f64 = 90_000.;
const FLYING_BUDGET: f64 = 45_000.;

/// Тени слабого телефона: по одной части карты за кадр. Ближняя карта хранится без движущихся предметов,
/// их дорисовывают поверх копии.
#[derive(Debug, Default)]
pub struct MobileCascades {
    near_still: Option<(TargetKey, Drawn)>,
    spare: Option<TargetKey>,
    job: Option<Job>,
    jobs: u32,
    budget: f64,
    is_flying: bool,
    /// None: всё устарело
    last_frame: Option<i64>,
    last_apply: i64,
}

impl MobileCascades {
    fn start(&mut self, canvas: &mut impl ShadowCanvas, maps: &[ShadowMap; CASCADES], frame: &ShadowFrame, cascade: usize) {
        let size = maps[cascade].size;
        self.spare.get_or_insert_with(|| canvas.create_map(size, false));
        self.jobs += 1;
        let (half_size, drawn) = (frame.half_sizes[cascade], frame.drawn(cascade));
        let mut camera = sun_camera();
        aim_sun(&mut camera, size, drawn.center, half_size, frame.sun, half_size < 40.);
        self.job = Some(Job { cascade, half_size, drawn, camera, split: ShadowSplit::new(self.jobs, self.budget, 0.) });
    }

    /// Рисует очередную часть или всё сразу. true: готова ближняя карта, её пора собирать заново.
    fn run(&mut self, canvas: &mut impl ShadowCanvas, maps: &mut [ShadowMap; CASCADES], is_whole: bool) -> bool {
        let (Some(mut job), Some(spare)) = (self.job.take(), self.spare) else { return false };
        let cascade = job.cascade;
        if cascade > 0 {
            canvas.limit_landmarks(Some(cascade + 1));
        }
        loop {
            if job.split.parts_done == 0 {
                canvas.clear(spare);
            }
            job.split.set_budget(self.budget);
            let casters = if cascade > 0 { Casters::All } else { Casters::Still };
            canvas.draw(spare, &job.camera, cascade, casters, Some(&mut job.split));
            job.split.parts_done += 1;
            if !is_whole || job.split.is_done() {
                break;
            }
        }
        if cascade > 0 {
            canvas.limit_landmarks(None);
        }
        if !job.split.is_done() {
            self.job = Some(job);
            return false;
        }
        let map = &mut maps[cascade];
        if cascade > 0 {
            self.spare = Some(std::mem::replace(&mut map.target, spare));
            canvas.show_map(cascade, spare);
            map.drawn = Some(job.drawn);
        } else {
            self.spare = self.near_still.replace((spare, job.drawn)).map(|(target, _)| target);
            map.drawn = Some(job.drawn);
        }
        map.half_size = Some(job.half_size);
        map.camera = job.camera;
        canvas.show_matrix(cascade, shadow_matrix(&map.camera));
        self.last_apply = self.last_frame.unwrap_or_default();
        cascade == 0
    }

    /// Ближняя карта: копия неподвижной и движущиеся поверх.
    fn compose(&mut self, canvas: &mut impl ShadowCanvas, near: &mut ShadowMap) {
        let Some((still, _)) = self.near_still else { return };
        near.skipped_frames = 0;
        canvas.copy(still, near.target);
        if !self.is_flying {
            canvas.draw(near.target, &near.camera, 0, Casters::Moving, None);
        }
    }

    /// Какую карту пора рисовать заново.
    fn choose(&self, maps: &[ShadowMap; CASCADES], frame: &ShadowFrame, still: &Drawn, is_gentle: bool) -> Option<usize> {
        let near_size = frame.half_sizes[0];
        let is_near_same = maps[0].half_size == Some(near_size);
        if self.is_flying && is_near_same && frame.frame - self.last_apply < 8 {
            return None;
        }
        let age = frame.frame - still.frame;
        if !is_near_same
            || still.center.distance(frame.center(0)) > (if self.is_flying { near_size * 0.2 } else { 5. })
            || age > 150
            || (still.scene_version != frame.scene_version && age > if is_gentle { 90 } else { 40 })
            || still.is_sun_moved(frame.sun)
        {
            return Some(0);
        }
        [1, 2].into_iter().find(|&cascade| {
            let (half_size, drawn) = (frame.half_sizes[cascade], maps[cascade].drawn);
            drawn.is_none_or(|drawn| {
                let age = frame.frame - drawn.frame;
                maps[cascade].half_size != Some(half_size)
                    || age > (if cascade > 1 { 400 } else { 90 })
                    || drawn.center.distance(frame.center(cascade)) / half_size > (if self.is_flying { 0.16 } else { 0.09 })
                    || (drawn.scene_version != frame.scene_version && age > if is_gentle { 45 } else { 12 })
                    || (drawn.is_sun_moved(frame.sun) && age > 3)
            })
        })
    }

    /// rest: сколько кадров ближнюю карту можно не трогать.
    pub(super) fn step(
        &mut self,
        canvas: &mut impl ShadowCanvas,
        maps: &mut [ShadowMap; CASCADES],
        frame: &ShadowFrame,
        rest: u32,
        is_flying: bool,
        is_gentle: bool,
    ) {
        self.budget = if is_flying { FLYING_BUDGET } else { BUDGET };
        self.is_flying = is_flying;
        let is_fresh = self.last_frame.is_some_and(|last| frame.frame >= last) && maps[1..].iter().all(|map| map.drawn.is_some());
        self.last_frame = Some(frame.frame);
        let Some((_, still)) = self.near_still.filter(|_| is_fresh) else {
            for cascade in [1, 2, 0] {
                self.start(canvas, maps, frame, cascade);
                self.run(canvas, maps, true);
            }
            return self.compose(canvas, &mut maps[0]);
        };
        if self.job.is_none()
            && let Some(cascade) = self.choose(maps, frame, &still, is_gentle)
        {
            self.start(canvas, maps, frame, cascade);
        }
        let runs = self.job.is_some() && !(is_gentle && frame.frame % 2 != 0);
        let is_near_done = runs && self.run(canvas, maps, false);
        if is_near_done || (!is_flying && maps[0].skipped_frames >= rest.max(if runs { 2 } else { 0 })) {
            self.compose(canvas, &mut maps[0]);
        } else {
            maps[0].skipped_frames += 1;
        }
    }

    pub(super) fn reset(&mut self) {
        self.last_frame = None;
    }

    pub(super) fn free(&mut self, canvas: &mut impl ShadowCanvas) {
        self.job = None;
        for target in [self.near_still.take().map(|(target, _)| target), self.spare.take()].into_iter().flatten() {
            canvas.remove_map(target);
        }
    }
}
