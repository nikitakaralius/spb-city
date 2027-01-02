use super::clouds::{Capture, Clouds, read_color, shape_of};
use super::materials::{show_blank_clouds, without_depth};
use super::system::{WeatherFrame, WeatherStage};
use super::volume_clouds::{CloudMood, SkyState};
use crate::sky::WeatherKind;
use gpu::scene::{MaterialKey, TargetKey, TargetOptions};
use gpu::shaders::engine::page::shaders::{lite::LITE_CLOUD_DOME_FRAG, postprocess::SCREEN_VERT};
use shared::js;
use shared::math::{Vec2, Vec4, length2, lerp};

const SIZE: u32 = 1024;
const SLICES: u32 = 16;

/// При чём рисовали последний купол.
#[derive(Clone, Copy, Debug)]
struct Drawn {
    bakes_left: usize,
    coverage: f64,
    kind: WeatherKind,
}

/// Купол, который сейчас рисуется полосами.
#[derive(Clone, Copy, Debug)]
struct Work {
    capture: Capture,
    cloud_height: f64,
    slice: u32,
}

/// Простой купол облаков для слабых устройств: рисуется полосами в две картинки по очереди.
#[derive(Debug)]
pub(super) struct LiteClouds {
    material: Option<MaterialKey>,
    /// рисуемый и показанный
    targets: Option<[TargetKey; 2]>,
    work: Option<Work>,
    has_dome: bool,
    /// насколько новый купол уже сменил старый
    blend: f64,
    drawn: Option<Drawn>,
}

impl LiteClouds {
    pub fn new() -> Self {
        Self { material: None, targets: None, work: None, has_dome: false, blend: 1.0, drawn: None }
    }

    /// Создаёт материал при первом шаге.
    pub fn prepare(&mut self, stage: &mut WeatherStage, clouds: &Clouds) -> MaterialKey {
        *self.material.get_or_insert_with(|| {
            let uniforms = clouds.uniforms.all();
            let material = stage.workshop.create_material(stage.store, SCREEN_VERT, LITE_CLOUD_DOME_FRAG, uniforms, &without_depth);
            if stage.shared.get("uClA").expect("общее значение есть").texture().is_none() {
                show_blank_clouds(stage.store, stage.shared);
            }
            material
        })
    }

    fn start(&mut self, stage: &WeatherStage, clouds: &Clouds, frame: &WeatherFrame, kind: WeatherKind) -> Work {
        clouds.uniforms.copy_light(stage.shared);
        let cloud_height = clouds.raise(frame.eye, 0.0);
        clouds.place(frame.now, frame.eye);
        self.drawn = Some(Drawn { bakes_left: frame.bakes_left, coverage: clouds.shape[2], kind });
        Work { capture: Capture { eye: frame.eye, time: frame.now }, cloud_height, slice: 0 }
    }

    fn draw(&mut self, stage: &mut WeatherStage, clouds: &mut Clouds, sky: &mut SkyState, mut work: Work, is_hurried: bool) {
        let store = &mut *stage.store;
        let targets = *self.targets.get_or_insert_with(|| [(); 2].map(|()| store.add_target(SIZE, SIZE, TargetOptions::default())));
        let rows = SIZE / SLICES;
        loop {
            let target = &mut store[targets[0]];
            target.is_scissored = true;
            target.scissor = Vec4::new(0.0, (work.slice * rows).into(), SIZE.into(), rows.into());
            stage.workshop.paint(store, self.material, targets[0], 0);
            work.slice += 1;
            if work.slice >= SLICES || !is_hurried {
                break;
            }
        }
        if work.slice < SLICES {
            self.work = Some(work);
            return;
        }
        self.work = None;
        let is_first = !std::mem::replace(&mut self.has_dome, true);
        let [fresh, last] = targets;
        self.targets = Some([last, fresh]);
        sky.cloud_height = work.cloud_height;
        clouds.older = if is_first { work.capture } else { clouds.newer };
        clouds.newer = work.capture;
        stage.shared.set("uClB", store[fresh].color);
        stage.shared.set("uClA", store[if is_first { fresh } else { last }].color);
        self.blend = if is_first { 1.0 } else { 0.0 };
        clouds.domes = 0;
    }

    /// Купол устарел: сменились свет, погода, облачность или игрок ушёл далеко.
    fn is_stale(&self, stage: &WeatherStage, clouds: &Clouds, frame: &WeatherFrame, kind: WeatherKind) -> bool {
        let (shared, uniforms) = (stage.shared, &clouds.uniforms);
        let Some(drawn) = self.drawn.filter(|_| self.has_dome) else { return true };
        let shift = read_color(shared, "uCb");
        let light = uniforms.drift("uSunC", shared) + uniforms.drift("uHor", shared) * 2.0;
        length2(shift.x, shift.z) > 0.35
            || (frame.bakes_left != drawn.bakes_left && frame.bakes_left == 0)
            || light > 0.01 + 0.03 * uniforms.color("uSunC").length()
            || (clouds.shape[2] - drawn.coverage).abs() > 0.015
            || kind != drawn.kind
            || uniforms.color("uSun").distance_squared(read_color(shared, "uSun")) > 0.0001
    }

    pub fn step(&mut self, stage: &mut WeatherStage, clouds: &mut Clouds, frame: &WeatherFrame, sky: &mut SkyState, mood: CloudMood) {
        let CloudMood { kind, time, is_hurried, .. } = mood;
        let goal = shape_of(kind, time);
        clouds.step_shape(&goal, 1.0 - js::exp(-frame.dt * if is_hurried { 60.0 } else { 1.6 }));
        self.blend = js::min(1.0, self.blend + frame.dt / if is_hurried { 0.1 } else { 1.2 });
        if self.work.is_none() && self.blend >= 1.0 && self.is_stale(stage, clouds, frame, kind) {
            self.work = Some(self.start(stage, clouds, frame, kind));
        }
        if let Some(work) = self.work {
            self.draw(stage, clouds, sky, work, is_hurried);
        }
        let shared = stage.shared;
        let shadow = shared.get("uClP").expect("общее значение есть");
        shadow.set(Vec4 { w: 0.0, ..shadow.vec4() });
        let shown = shared.get("uCx").expect("общее значение есть");
        let ease = if is_hurried { 0.3 } else { 1.0 - js::exp(-frame.dt * 2.5) };
        shown.set(Vec2::new(self.blend, lerp(shown.vec2().y, if self.has_dome { 1.0 } else { 0.0 }, ease)));
        clouds.shift_captures(shared, frame.now, frame.eye, sky.cloud_height);
    }
}
