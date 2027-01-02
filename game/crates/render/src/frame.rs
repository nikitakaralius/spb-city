use crate::ambient_map::{AmbientMap, AmbientWork};
use crate::camera::Camera;
use crate::camera_rig::{CameraPose, FovGlide, headlights, target_fov};
use crate::film_look::FilmLook;
use crate::frame_view::{FrameView, PlayerMode};
use crate::landmarks::{Landmark, LandmarkShape};
use crate::mirror::{MirrorMemory, MirrorPlan, cut_by_water};
use crate::pass::Pass;
use crate::post::{Exposure, ExposureClock, Grade, Lens, PostPipeline, VehicleBox, VehicleTrack, WalkerTrack, exposure_key};
use crate::scene::Scene;
use crate::screen_pass::ScreenPass;
use crate::settings::Setting;
use crate::shadows::{ShadowSituation, Shadows};
use crate::stage::Stage;
use gpu::scene::{Sight, TargetKey, View};
use shared::math::{Color, Mat4, Vec2, Vec3, Vec4, clamp, lerp};

/// Матрица зеркала, в котором ничего не видно.
const NO_MIRROR: Mat4 = {
    let mut elements = [0.; 16];
    elements[4] = 9.;
    elements[15] = 1.;
    Mat4 { elements }
};

/// Транспорт игрока для сглаживания: шар вокруг него и его матрица.
#[derive(Clone, Copy, Debug)]
pub struct OwnVehicle {
    pub center: Vec3,
    pub radius: f64,
    pub matrix: Mat4,
    /// возвращает глубину, которую сжали, чтобы салон не резало улицей
    pub depth: Option<Mat4>,
}

/// Едущая мимо машина: место на карте (x, y, высота) и куда повёрнута.
#[derive(Clone, Copy, Debug)]
pub struct MovingVehicle {
    pub place: Vec3,
    pub yaw: f64,
    pub size: VehicleBox,
}

/// Какой нужна круговая картинка берега.
#[derive(Clone, Copy, Debug)]
pub struct PanoramaWish {
    /// памятники в ней грубее
    pub is_coarse: bool,
    /// воду недавно было видно
    pub is_water_seen: bool,
    /// номер кадра с перемещения или смены качества
    pub frame: u32,
}

/// Всё, что кадру делает остальная игра. Методы стоят в том порядке, в каком их зовут.
pub trait FrameWorld {
    /// Небо шагает первым. Ответ: снимок игры для этого кадра.
    fn begin(&mut self, stage: &mut Stage, dt: f64) -> FrameView;

    /// Под землёй свой кадр целиком.
    fn draw_underground(&mut self, stage: &mut Stage, post: &mut PostPipeline, dt: f64);

    /// Транспорт ставит камеру по-своему: параплан, салон машины, самолёт.
    fn place_camera(&mut self, _pose: &mut CameraPose, _dt: f64) {}

    /// Последнее слово об углах и месте камеры: отдача, падение, взгляд со стороны.
    fn adjust_camera(&mut self, _camera: &mut Camera) {}

    /// Видимость плиток, деревья, фонари, машина и катер игрока.
    fn update(&mut self, stage: &mut Stage, view: &FrameView, camera: &Camera, dt: f64);

    /// Кладёт в сцену людей. `track` отвечает номером сдвига идущего для сглаживания.
    fn show_figures(&mut self, _stage: &mut Stage, _track: &mut dyn FnMut(&mut WalkerTrack, Vec3) -> usize) {}

    /// Следы на воде, брызги, поле волн.
    fn step_water(&mut self, _stage: &mut Stage, _view: &FrameView, _camera: &Camera, _dt: f64) {}

    fn step_weather(&mut self, _stage: &mut Stage, _eye: Vec3, _dt: f64) {}

    /// Показывает или прячет то, чего в отражении быть не должно.
    fn show_weather(&mut self, _stage: &mut Stage, _is_main: bool) {}

    /// Отражение обновилось: вода забирает картинку себе.
    fn take_mirror(&mut self, _stage: &mut Stage, _picture: TargetKey) {}

    /// Куда смотрит отражение; `NO_MIRROR`: отражать нечего.
    fn set_mirror_matrix(&mut self, _matrix: Mat4) {}

    /// Отражений нет, вода рисует свою круговую картинку берега.
    fn draw_panorama(&mut self, _stage: &mut Stage, _view: &FrameView, _eye: Vec3, _wish: &PanoramaWish) {}

    /// Перед самой сценой: камера уже дрогнула на долю точки.
    fn before_main(&mut self, _stage: &mut Stage) {}

    fn own_vehicle(&self) -> Option<OwnVehicle> {
        None
    }

    /// Ближние фонари с новой карты света; None: с прошлого кадра те же.
    fn take_lamps(&mut self) -> Option<Vec<f32>> {
        None
    }

    /// Перебирает едущие машины и вагоны.
    fn visit_vehicles(&mut self, _visit: &mut dyn FnMut(&mut VehicleTrack, &MovingVehicle)) {}
}

/// Кадр: камера, тени, отражение, сцена и обработка, и всё, что помнят от прошлых кадров.
#[derive(Debug)]
pub struct Frame {
    pub camera: Camera,
    pub mirror_camera: Camera,
    pub fov: FovGlide,
    pub shadows: Shadows,
    pub mirror: MirrorMemory,
    /// кадры с перемещения или смены качества
    pub count: u32,
    ambient: AmbientMap,
    exposure: Exposure,
    exposure_clock: ExposureClock,
    screen: ScreenPass,
}

/// Сила волн и наводнение: время года их усмиряет, дождь и вода из берегов поднимают.
pub(crate) fn sea_waves(view: &FrameView) -> [f64; 2] {
    let flood = clamp((view.water_level + 1.5) / 2.5, 0., 1.);
    let calm = lerp(1., 0.05, view.sky.winter);
    [lerp(calm, 1.3, view.sky.wetness) * (1. + flood * 2.2), flood]
}

fn shade_view(stage: &mut Stage, view: &View, eye: Vec3) {
    let shared = &stage.scene.shared;
    shared.to_screen.set(view.to_screen());
    shared.from_screen.set(view.to_screen().inverse());
    shared.eye.set(eye);
}

impl Frame {
    pub fn new(stage: &mut Stage) -> Self {
        let (size, is_mobile) = (stage.scene.graphics.shadow_map_size(), stage.scene.graphics.device.is_mobile);
        let view = FrameView::default();
        let shadows = Shadows::new(&mut stage.shadow_canvas(&view), size, is_mobile);
        let Scene { store, shared, .. } = &mut stage.scene;
        shared.shadow_texel.set(Shadows::texel(size));
        Self {
            camera: Camera::player(),
            mirror_camera: Camera::player(),
            fov: FovGlide::default(),
            shadows,
            mirror: MirrorMemory::default(),
            count: 0,
            ambient: AmbientMap::new(store, shared.all(), is_mobile),
            exposure: Exposure::new(store),
            exposure_clock: ExposureClock::default(),
            screen: ScreenPass::new(store),
        }
    }

    pub fn screen(&self) -> &ScreenPass {
        &self.screen
    }

    /// Подгоняет картинки под окно и качество. width и height в точках окна.
    pub fn resize(&mut self, stage: &mut Stage, post: &mut PostPipeline, width: f64, height: f64) {
        let size = stage.resize(width, height);
        let Scene { store, shared, graphics, .. } = &mut stage.scene;
        post.resize(store, &graphics.post_size(size), &graphics.post_settings());
        for camera in [&mut self.camera, &mut self.mirror_camera] {
            camera.set_aspect(f64::from(size.0) / f64::from(size.1));
        }
        shared.mirror.set(post.reflection_target().map(|target| store[target].color));
    }

    /// После смены уровня качества: другие карты теней, всё рисуем заново.
    pub fn change_quality(&mut self, stage: &mut Stage, post: &mut PostPipeline, width: f64, height: f64) {
        let (size, is_mobile) = (stage.scene.graphics.shadow_map_size(), stage.scene.graphics.device.is_mobile);
        self.shadows.resize(&mut stage.shadow_canvas(&FrameView::default()), size, is_mobile);
        stage.scene.shared.shadow_texel.set(Shadows::texel(size));
        self.count = 0;
        self.resize(stage, post, width, height);
    }

    /// Рисует кадр. now: часы в миллисекундах, по ним ограничивают загрузку сеток.
    pub fn draw(&mut self, stage: &mut Stage, post: &mut PostPipeline, world: &mut impl FrameWorld, dt: f64, now: impl FnMut() -> f64) {
        let view = world.begin(stage, dt);
        stage.scene.graphics.choose_lean();
        stage.scene.graphics.choose_far_ground(view.sky.wetness, view.sky.autumn);
        if view.mode == PlayerMode::Metro {
            return world.draw_underground(stage, post, dt);
        }
        self.count += 1;
        self.listen_water(stage);
        let waves = sea_waves(&view);
        {
            let Scene { shared, graphics, .. } = &stage.scene;
            shared.time.set(view.clock);
            shared.waves.set(Vec4::new(waves[0], waves[1], graphics.settings[Setting::Waves], 0.));
        }
        let pose = self.aim_camera(stage, world, &view, dt);
        world.update(stage, &view, &self.camera, dt);
        world.show_figures(stage, &mut |track, place| post.track_walker(track, place));
        let is_urgent = view.is_jumping || view.is_veiled;
        stage.send_meshes(is_urgent, now);
        let Scene { meshes, tiles, .. } = &mut stage.scene;
        tiles.settle(|mesh| meshes.get(mesh).map(|mesh| mesh.is_uploaded && (is_urgent || !mesh.is_queued)));
        world.step_water(stage, &view, &self.camera, dt);
        world.step_weather(stage, pose.position, dt);
        {
            let Scene { shared, graphics, .. } = &stage.scene;
            shared.is_fast.set(graphics.level() == 0);
            shared.eye.set(pose.position);
            shared.clip.set(0.);
        }
        stage.renderer.set_clear_color(Color::WHITE, 1.);
        self.draw_shadows(stage, &view);
        self.step_ambient(stage, &view);
        self.step_mirror(stage, post, world, &view, &pose);
        self.draw_main(stage, post, world, &view, &pose, dt);
    }

    /// Забирает у видеокарты ответ, видно ли было воду.
    fn listen_water(&mut self, stage: &mut Stage) {
        let Stage { renderer, scene } = stage;
        let node = scene.water.and_then(|water| scene.meshes.get(water)).map(|mesh| mesh.node);
        let answer = node.and_then(|node| match &scene.store[node].sight {
            Sight::Asked(question) => renderer.is_seen(question),
            _ => None,
        });
        if let (Some(node), Some(_)) = (node, answer) {
            scene.store[node].sight = Sight::Silent;
        }
        self.mirror.step(answer);
    }

    fn aim_camera(&mut self, stage: &Stage, world: &mut impl FrameWorld, view: &FrameView, dt: f64) -> CameraPose {
        let Scene { shared, graphics, size, .. } = &stage.scene;
        let goal = target_fov(view, size.0 < size.1, graphics.settings[Setting::FieldOfView]);
        self.camera.set_fov(self.fov.step(goal, view.mode, dt));
        let mut pose = CameraPose::of_player(view, self.count);
        world.place_camera(&mut pose, dt);
        (self.camera.near, self.camera.far) = (pose.near_plane(view), pose.far_plane());
        shared.headlights.set(headlights(view));
        pose.load(&mut self.camera);
        world.adjust_camera(&mut self.camera);
        pose.take(&self.camera);
        self.camera.update();
        pose
    }

    fn draw_shadows(&mut self, stage: &mut Stage, view: &FrameView) {
        let Scene { shared, graphics, tiles, .. } = &stage.scene;
        let now = ShadowSituation {
            sun: shared.sun.vec3(),
            x: view.x,
            y: view.y,
            yaw: view.yaw,
            eye_height: view.eye_height,
            scene_version: tiles.layout_version(),
            frame: i64::from(self.count),
            frame_divisor: view.frame_divisor,
            has_heavy_job: view.has_heavy_job,
            is_mirror_pending: self.mirror.is_visible() && !self.mirror.was_drawn,
            is_mobile: graphics.device.is_mobile,
            level: graphics.level(),
            is_light_desktop: graphics.is_light_desktop(),
            is_disabled: graphics.economy > 1,
            is_gentle: graphics.care.is_middling && graphics.care.is_playing,
        };
        self.shadows.step(&mut stage.shadow_canvas(view), &now);
    }

    fn step_ambient(&mut self, stage: &mut Stage, view: &FrameView) {
        let Stage { renderer, scene } = stage;
        let (place, city) = (Vec2::new(view.x, view.y), scene.tiles.layout_version() as f64);
        let work = self.ambient.begin(renderer, &mut scene.store, scene.shared.all(), self.count, place, city);
        match work {
            AmbientWork::Nothing => return,
            AmbientWork::Light => {}
            AmbientWork::City(from_above) => stage.draw_pass(Pass::shadow(&from_above, 2), view),
        }
        self.ambient.finish(&mut stage.renderer, &mut stage.scene.store, &self.screen);
    }

    fn step_mirror(
        &mut self,
        stage: &mut Stage,
        post: &mut PostPipeline,
        world: &mut impl FrameWorld,
        view: &FrameView,
        pose: &CameraPose,
    ) {
        let graphics = &stage.scene.graphics;
        let (level, is_light) = (graphics.level(), graphics.is_light_desktop());
        let is_coarse = level == 0 && !graphics.device.is_mobile && is_light;
        let is_wanted = level > 0 && graphics.settings[Setting::Mirrors] > 0.;
        let plan = MirrorPlan::new(view, pose.height, is_wanted, self.mirror.is_visible());
        stage.scene.shared.is_mirror_on.set(plan.is_on);
        self.mirror.max_skipped_frames = if is_light { 3 } else { 1 };
        let is_urgent = plan.is_puddle || self.count < 40 || view.water_level > -0.2;
        let is_due = plan.is_visible && self.mirror.needs_shot(pose, self.camera.fov(), is_urgent);
        self.mirror.was_drawn = is_due;
        if is_due {
            self.draw_mirror(stage, post, world, view, pose, &plan);
        }
        if !plan.is_on || plan.is_puddle {
            let wish = PanoramaWish { is_coarse, is_water_seen: self.mirror.is_visible(), frame: self.count };
            return world.draw_panorama(stage, view, pose.position, &wish);
        }
        let waves = &stage.scene.shared.waves;
        waves.set(Vec4 { w: 1., ..waves.vec4() });
        if is_due {
            if let Some(target) = post.reflection_target() {
                world.take_mirror(stage, target);
            }
            world.set_mirror_matrix(self.mirror_camera.to_screen());
        } else if !plan.is_visible && !self.mirror.is_shot_usable(pose.position) {
            world.set_mirror_matrix(NO_MIRROR);
        }
    }

    /// Рисует отражённый мир под зеркалом воды или лужи.
    fn draw_mirror(
        &mut self,
        stage: &mut Stage,
        post: &mut PostPipeline,
        world: &mut impl FrameWorld,
        view: &FrameView,
        pose: &CameraPose,
        plan: &MirrorPlan,
    ) {
        plan.aim(&mut self.mirror_camera, &self.camera, pose);
        let mut look = self.mirror_camera.view();
        post.jitter_mirror(&stage.scene.store, &mut look);
        shade_view(stage, &look, self.mirror_camera.position);
        let shared = &stage.scene.shared;
        shared.clip.set(9. + plan.cut_height());
        let is_oblique = stage.scene.graphics.device.is_apple_desktop;
        let cut = is_oblique.then(|| cut_by_water(&look.projection, &look.world, &look.world_inverse, plan.cut_height())).flatten();
        if let Some(cut) = cut {
            shared.to_screen.set(cut);
        }
        world.show_weather(stage, false);
        let Scene { landmarks, store, meshes, .. } = &mut stage.scene;
        let has_coarser = |landmark: &Landmark| landmark.shapes.get(1).is_some_and(|shape| *shape != LandmarkShape::Missing);
        let near: Vec<usize> = (0..landmarks.len())
            .filter(|&at| {
                let landmark = &landmarks[at];
                landmark.level == 0 && meshes.get(landmark.mesh).is_some_and(|mesh| mesh.is_on) && has_coarser(landmark)
            })
            .collect();
        for &at in &near {
            landmarks[at].show(store, meshes, 1);
        }
        stage.renderer.set_target(store, post.reflection_target(), 0);
        stage.renderer.clear();
        stage.draw_pass(Pass { has_water_cut: cut.is_some(), ..Pass::mirror(&look, self.mirror_camera.fov(), pose.position) }, view);
        stage.renderer.forget_depth();
        let Scene { landmarks, store, meshes, shared, .. } = &mut stage.scene;
        for &at in &near {
            landmarks[at].show(store, meshes, 0);
        }
        shared.clip.set(0.);
        shared.eye.set(pose.position);
    }

    /// Сцена в буфер, затем обработка.
    fn draw_main(
        &mut self,
        stage: &mut Stage,
        post: &mut PostPipeline,
        world: &mut impl FrameWorld,
        view: &FrameView,
        pose: &CameraPose,
        dt: f64,
    ) {
        let mut look = self.camera.view();
        post.jitter(&mut look);
        shade_view(stage, &look, pose.position);
        world.before_main(stage);
        world.show_weather(stage, true);
        self.ask_water(stage);
        stage.renderer.set_target(&mut stage.scene.store, post.scene_target(), 0);
        stage.renderer.clear();
        stage.draw_pass(Pass::main(&look, self.camera.fov()), view);
        post.restore(&mut look);

        let Stage { renderer, scene } = &mut *stage;
        let Scene { store, graphics, .. } = scene;
        let turn = view.sky.azimuth - view.target_azimuth;
        let step = self.exposure_clock.tick(dt, self.count, turn, graphics.requested > 0);
        if let (Some(step), Some(target)) = (step, post.scene_target()) {
            let picture = store[target].color;
            self.exposure.step(renderer, store, &self.screen, picture, &view.sky, exposure_key(&view.sky, pose.position.y), step);
        }
        if self.count < 2 {
            post.forget_history();
        }
        self.track_vehicles(post, world, pose);
        if let Some(lamps) = world.take_lamps() {
            post.set_lamps(&lamps);
        }

        let Scene { store, shared, graphics, .. } = &mut stage.scene;
        let adapted = self.exposure.texture(store);
        let film = FilmLook::of(graphics.settings[Setting::Film] as usize);
        let grade = Grade::of_sky(&view.sky, shared.sun.vec3().y, film, adapted, graphics.economy > 1);
        let lens = Lens { fov: self.camera.fov(), aspect: self.camera.aspect(), near: self.camera.near, far: self.camera.far };
        let settings = graphics.post_settings();
        post.run(&mut stage.renderer, store, &self.screen, &look, &lens, &settings, &grade);
    }

    /// Просит видеокарту сказать, видно ли воду, если прошлый вопрос уже отвечен.
    fn ask_water(&self, stage: &mut Stage) {
        let Scene { store, meshes, water, .. } = &mut stage.scene;
        if let Some(mesh) = water.and_then(|water| meshes.get(water))
            && !self.mirror.is_forced
            && matches!(store[mesh.node].sight, Sight::Silent)
        {
            store[mesh.node].sight = Sight::Ask;
        }
    }

    /// Говорит сглаживанию, как сдвинулись машины.
    fn track_vehicles(&self, post: &mut PostPipeline, world: &mut impl FrameWorld, pose: &CameraPose) {
        if let Some(OwnVehicle { center, radius, matrix, depth }) = world.own_vehicle() {
            post.track_own(Vec4::new(center.x, center.y, center.z, radius), &matrix, depth);
        }
        if !post.frame().is_temporal || pose.height >= 40. {
            return;
        }
        world.visit_vehicles(&mut |track, vehicle| {
            let (x, y) = (vehicle.place.x - pose.position.x, vehicle.place.y + pose.position.z);
            let squared = x * x + y * y;
            if squared < 6400. {
                post.track_vehicle(track, vehicle.place, vehicle.yaw, vehicle.size, squared);
            }
        });
    }
}
