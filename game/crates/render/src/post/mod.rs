//! Обработка кадра: затенение углов, лучи, отражения, отражённый свет, сглаживание по прошлым кадрам,
//! свечение и последний проход на экран.
//!
//! Порядок кадра: [`PostPipeline::jitter`], сцена в [`PostPipeline::scene_target`], [`PostPipeline::restore`],
//! шаг [`Exposure`], движение через [`PostPipeline::motion`], потом [`PostPipeline::run`].

mod bloom;
mod bounced_light;
mod compose;
mod exposure;
mod final_image;
mod motion;
mod nearby_lamps;
mod occlusion;
mod passes;
mod settings;
mod shafts;
mod targets;
#[cfg(test)]
mod trace;
mod uniforms;
mod view_history;

pub use exposure::{Exposure, ExposureClock, ExposureStep, exposure_key};
pub use final_image::sun_on_screen;
pub use motion::{Motion, VehicleBox, VehicleTrack, WalkerTrack};
pub use nearby_lamps::NearbyLamps;
pub use passes::{FinalParts, LightParts, Occlusion, Pass};
pub use settings::{FrameSize, Grade, PostSettings, Smoothing};
pub use targets::{Frame, Plan, Targets};
pub use uniforms::PostUniforms;
pub use view_history::{Lens, ViewHistory, jitter};

use crate::screen_pass::ScreenPass;
use gpu::draw::Renderer;
use gpu::scene::{PixelFormat, Pixels, Store, TargetKey, Texture, TextureKey, UniformValue, Uniforms, View};
use passes::{Paint, PassMaterials};
use shared::js;
use shared::math::{Mat4, Vec2, Vec3, Vec4};

/// Вся цепочка обработки и то, что она помнит от кадра к кадру.
#[derive(Debug)]
pub struct PostPipeline {
    frame: Frame,
    uniforms: PostUniforms,
    shared: Uniforms,
    targets: Targets,
    materials: PassMaterials,
    motion: Motion,
    view: ViewHistory,
    lamps: NearbyLamps,
    /// затенение, которого нет
    white: TextureKey,
    #[cfg(test)]
    trace: trace::Trace,
}

impl PostPipeline {
    /// `shared`: общие значения игры. Размер кадра задаёт [`PostPipeline::resize`].
    pub fn new(store: &mut Store, shared: &Uniforms) -> Self {
        Self {
            frame: Frame::default(),
            uniforms: PostUniforms::new(shared),
            shared: shared.clone(),
            targets: Targets::default(),
            materials: PassMaterials::new(shared),
            motion: Motion::default(),
            view: ViewHistory::default(),
            lamps: NearbyLamps::default(),
            white: store.add_texture(Texture::new(1, 1, PixelFormat::Rgba8, Pixels::Bytes(vec![255; 4]))),
            #[cfg(test)]
            trace: trace::Trace::new(shared),
        }
    }

    pub fn resize(&mut self, store: &mut Store, size: &FrameSize, settings: &PostSettings) {
        let plan = Plan::new(size, settings);
        self.targets.resize(store, &plan);
        self.frame.resize(&plan, size, &self.uniforms, &self.shared);
    }

    /// Картинка, в которую рисуют сцену.
    pub fn scene_target(&self) -> Option<TargetKey> {
        self.targets.scene
    }

    /// Картинка, в которую рисуют отражение в воде.
    pub fn reflection_target(&self) -> Option<TargetKey> {
        self.targets.reflection
    }

    pub fn targets(&self) -> &Targets {
        &self.targets
    }

    pub fn frame(&self) -> &Frame {
        &self.frame
    }

    /// Прошлые кадры больше не годятся: камера прыгнула.
    pub fn forget_history(&mut self) {
        self.frame.reset = 1;
    }

    /// Фонари города: по пять чисел, первые три это место.
    pub fn set_lamps(&mut self, lamps: &[f32]) {
        self.lamps.set(lamps);
    }

    /// Машина едет: чтобы сглаживание её не смазало.
    pub fn track_vehicle(&mut self, track: &mut VehicleTrack, place: Vec3, heading: f64, size: VehicleBox, distance: f64) {
        self.motion.track_vehicle(&self.frame, track, place, heading, size, distance);
    }

    /// Номер сдвига идущего человека для шейдера, 0 у стоящего.
    pub fn track_walker(&mut self, track: &mut WalkerTrack, place: Vec3) -> usize {
        self.motion.track_walker(&self.frame, &self.uniforms, track, place)
    }

    /// Транспорт игрока: шар вокруг него и его матрица.
    pub fn track_own(&mut self, ball: Vec4, matrix: &Mat4, extra: Option<Mat4>) {
        self.motion.track_own(&self.uniforms, ball, matrix, extra);
    }

    /// Сдвигает камеру на долю точки. Зовут один раз в начале кадра.
    pub fn jitter(&mut self, view: &mut View) {
        self.view.jitter(&mut self.frame, &self.uniforms, &self.shared, view);
    }

    pub fn restore(&mut self, view: &mut View) {
        self.view.restore(view);
    }

    pub fn jitter_mirror(&mut self, store: &Store, view: &mut View) {
        if let Some(target) = self.targets.reflection.map(|target| &store[target]) {
            self.view.jitter_mirror(&self.frame, [target.width(), target.height()], view);
        }
    }

    pub fn restore_mirror(&self, view: &mut View) {
        self.view.restore_mirror(view);
    }

    /// Вся обработка: от нарисованной сцены до экрана.
    #[allow(clippy::too_many_arguments)]
    pub fn run(
        &mut self,
        renderer: &mut Renderer,
        store: &mut Store,
        screen: &ScreenPass,
        view: &View,
        lens: &Lens,
        settings: &PostSettings,
        grade: &Grade,
    ) {
        let Some(scene) = self.targets.scene else { return };
        let tangent = js::tan(lens.fov * std::f64::consts::PI / 360.);
        let half = Vec2::new(tangent * lens.aspect, tangent);
        let depth = UniformValue::Texture(store[scene].depth);
        self.view.load_camera(&self.frame, &self.uniforms, view, half, lens, depth);
        self.motion.load_own(&self.frame, &self.uniforms, &self.view.previous_screen, &self.view.from_screen);
        self.view.load_reprojection(&self.uniforms);
        self.motion.load_movers(&self.frame, &self.uniforms);
        self.view.load_directions(&self.uniforms, view, half);

        let shared = self.shared.clone();
        #[cfg(test)]
        let mut trace = std::mem::replace(&mut self.trace, trace::Trace::new(&shared));
        let paint = &mut Paint {
            renderer,
            store,
            screen,
            #[cfg(test)]
            trace: &mut trace,
        };
        let light = LightParts {
            occlusion: self.draw_occlusion(paint, settings),
            has_shafts: self.draw_shafts(paint, &shared, &view.world, settings, grade),
            has_reflections: self.draw_reflections(paint, scene, settings),
            has_indirect: self.draw_indirect_light(paint, &shared, scene, settings, grade),
        };
        let composed = self.compose(paint, scene, light, settings);
        let bloom = self.draw_bloom(paint, composed.color, settings, grade);
        let light = composed.is_raw.then_some(light);
        self.draw_final(paint, &shared, composed.color, light, bloom, settings, grade);
        #[cfg(test)]
        {
            self.trace = trace;
        }

        self.view.end_frame(&mut self.frame);
        self.motion.end_frame();
        self.materials.end_frame();
    }
}
