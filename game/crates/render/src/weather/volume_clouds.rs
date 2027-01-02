use super::cloud_noise::CloudNoise;
use super::cloud_shadow::{CloudShadow, ShadowFrame};
use super::clouds::{Capture, Clouds, shape_of};
use super::materials::WeatherMaterials;
use super::system::{WeatherFrame, WeatherStage};
use crate::sky::WeatherKind;
use crate::time_of_day::TimeOfDay;
use gpu::scene::{PixelFormat, Store, TargetKey, TargetOptions, Uniforms};
use shared::js;
use shared::math::{Vec2, Vec3, Vec4, lerp};

/// Купола: прошлый, свежий и тот, что сейчас рисуется.
#[derive(Clone, Copy, Debug)]
struct Domes {
    older: TargetKey,
    newer: TargetKey,
    working: TargetKey,
    size: u32,
}

/// Объёмные облака: купол дорисовывается полосами за несколько кадров.
#[derive(Debug, Default)]
pub(super) struct VolumeClouds {
    domes: Option<Domes>,
    working: Capture,
    /// строка, с которой рисовать дальше
    row: u32,
    jitter: u32,
    last_step: Option<f64>,
    noise: CloudNoise,
    pub shadow: CloudShadow,
}

/// Что про погоду нужно знать облакам.
#[derive(Clone, Copy, Debug)]
pub(super) struct CloudMood {
    pub kind: WeatherKind,
    pub time: Option<TimeOfDay>,
    pub is_hurried: bool,
    pub flash: f64,
    /// насколько игрок уже в облаках
    pub proximity: f64,
}

impl VolumeClouds {
    fn resize(&mut self, stage: &mut WeatherStage, clouds: &mut Clouds, size: u32) -> Domes {
        let options = TargetOptions { format: PixelFormat::Rgba16F, ..TargetOptions::default() };
        let [older, newer, working] = [(); 3].map(|()| {
            let target = stage.store.add_target(size, size, options);
            stage.workshop.paint(stage.store, None, target, 0);
            target
        });
        if let Some(old) = self.domes {
            for target in [old.older, old.newer, old.working] {
                stage.store.remove_target(target);
            }
        }
        self.row = 0;
        clouds.domes = 0;
        clouds.urgent = 3;
        *self.domes.insert(Domes { older, newer, working, size })
    }

    fn start_dome(&mut self, store: &Store, shared: &Uniforms, clouds: &Clouds, frame: &WeatherFrame, sky: &mut SkyState, proximity: f64) {
        let WeatherFrame { now, eye, .. } = *frame;
        let uniforms = &clouds.uniforms;
        uniforms.copy_light(shared);
        let next_height = clouds.raise(eye, 0.3 * proximity);
        self.working = Capture { eye, time: now };
        clouds.place(now, eye);
        let [drift_x, drift_z] = clouds.drift(now);
        uniforms.aurora.set(Vec4::new(sky.aurora, now, drift_x, drift_z));
        self.jitter += 1;
        uniforms.jitter.set(f64::from(self.jitter % 16));
        let Vec3 { x, z, .. } = clouds.newer.shift(now, eye, sky.cloud_height);
        if let Some(domes) = self.domes {
            uniforms.last_dome.set(store[domes.newer].color);
        }
        let share = if clouds.urgent > 0 || clouds.domes < 2 { 0.0 } else { 0.72 };
        uniforms.last_shift.set(Vec4::new(x, 0.0, z, share));
        uniforms.steps.set(match (frame.has_volume_clouds, frame.quality) {
            (false, _) => 34,
            (true, 3..) => 84,
            (true, _) => 60,
        });
        sky.cloud_height = next_height;
    }

    fn finish_dome(&mut self, store: &Store, shared: &Uniforms, clouds: &mut Clouds, domes: Domes) {
        self.row = 0;
        let Domes { older, newer, working, size } = domes;
        self.domes = Some(Domes { older: newer, newer: working, working: older, size });
        let previous = clouds.older;
        (clouds.older, clouds.newer) = (clouds.newer, self.working);
        self.working = previous;
        clouds.domes += 1;
        clouds.urgent = clouds.urgent.saturating_sub(1);
        shared.set("uClA", store[newer].color);
        shared.set("uClB", store[working].color);
    }

    /// За сколько кадров рисовать купол.
    fn slices(clouds: &Clouds, frame: &WeatherFrame, kind: WeatherKind) -> u32 {
        let is_fine = frame.has_volume_clouds;
        match (clouds.domes, clouds.urgent) {
            (0, _) => 2,
            (_, 0) => {
                let seconds = if frame.viewer.eye_height > 60.0 || kind == WeatherKind::Storm { 0.9 } else { 1.6 };
                js::max(8.0, js::min(if is_fine { 48.0 } else { 72.0 }, seconds / js::max(frame.dt, 0.004))) as u32
            }
            _ if is_fine => 6,
            _ => 8,
        }
    }

    pub fn step(
        &mut self,
        stage: &mut WeatherStage,
        materials: &WeatherMaterials,
        clouds: &mut Clouds,
        frame: &WeatherFrame,
        sky: &mut SkyState,
        mood: CloudMood,
    ) {
        let CloudMood { kind, time, is_hurried, flash, proximity } = mood;
        let (now, eye, shared, is_fine) = (frame.now, frame.eye, stage.shared, frame.has_volume_clouds);
        let goal = shape_of(kind, time);
        let ease = 1.0 - js::exp(-frame.dt * if is_hurried { 60.0 } else { 0.9 });
        clouds.step_shape(&goal, ease);
        let aurora_goal = if kind == WeatherKind::Aurora { 1.0 } else { 0.0 };
        sky.aurora = lerp(sky.aurora, aurora_goal, ease);
        if self.noise.bake(stage.workshop, stage.store, materials, clouds, is_fine) {
            return;
        }
        let size = match (is_fine, frame.quality) {
            (false, _) => 512,
            (true, 3..) => 1536,
            (true, _) => 1024,
        };
        let domes = match self.domes {
            Some(domes) if domes.size == size => domes,
            _ => self.resize(stage, clouds, size),
        };
        let shadow = ShadowFrame { now, eye, is_clear: kind == WeatherKind::Clear, flash, is_large: size > 600 };
        self.shadow.update(stage.workshop, stage.store, shared, materials, clouds, shadow);
        let uniforms = &clouds.uniforms;
        let is_changing = uniforms.drift("uSunC", shared) > 0.04 + 0.05 * uniforms.color("uSunC").length()
            || uniforms.drift("uHor", shared) > 0.01 + 0.05 * uniforms.color("uHor").length()
            || (clouds.shape[2] - goal[2]).abs() > 0.02
            || (sky.aurora - aurora_goal).abs() > 0.05;
        if is_changing {
            clouds.hurry(2);
        }
        let slices = Self::slices(clouds, frame, kind);
        if self.row == 0 {
            self.start_dome(stage.store, shared, clouds, frame, sky, proximity);
        }
        let rows = size.div_ceil(slices);
        let working = &mut stage.store[domes.working];
        working.is_scissored = true;
        working.scissor = Vec4::new(0.0, self.row.into(), size.into(), rows.min(size - self.row).into());
        stage.workshop.paint(stage.store, Some(materials.dome), domes.working, 0);
        self.row += rows;
        if self.row >= size {
            self.finish_dome(stage.store, shared, clouds, domes);
        }
        let blend = if clouds.domes > 1 { f64::from(self.row) / f64::from(size) } else { 1.0 };
        let pause = js::min(1.0, now - self.last_step.unwrap_or(now));
        let ease = if is_hurried { 0.12 } else { 1.0 - js::exp(-pause * 2.5) };
        let shown = shared.get("uCx").expect("общее значение есть");
        shown.set(Vec2::new(js::min(1.0, blend), lerp(shown.vec2().y, if clouds.domes > 0 { 1.0 } else { 0.0 }, ease)));
        self.last_step = Some(now);
        clouds.shift_captures(shared, now, eye, sky.cloud_height);
    }
}

/// Общее у полных и простых облаков.
#[derive(Clone, Copy, Debug)]
pub(super) struct SkyState {
    /// высота, на которой облака кажутся игроку
    pub cloud_height: f64,
    /// сила сияния
    pub aurora: f64,
}
