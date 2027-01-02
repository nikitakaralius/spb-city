use crate::camera::Camera;
use crate::far_ground::{WaterMask, add_far_ground};
use crate::frame::{PanoramaWish, sea_waves};
use crate::frame_view::FrameView;
use crate::gpu_workshop::{GpuWorkshop, WorkshopMemory};
use crate::grass::{Grass, GrassLand};
use crate::meshes::MeshKey;
use crate::pass::Pass;
use crate::screen_pass::ScreenPass;
use crate::settings::Setting;
use crate::sky::add_sky;
use crate::stage::Stage;
use crate::water::spray::{FloodedCity, Moment, WaterSpray};
use crate::water::{PanoramaFrame, Sea, Vessel, VesselPose, WaterBoxes, WaterFrame, WaterStage, WaterSurface, WaterViewer};
use crate::weather::{Weather, WeatherFrame, WeatherNews, WeatherStage, WeatherViewer};
use canvas::Studio;
use gpu::scene::TargetKey;
use shared::city::City;
use shared::math::{Color, Mat4, Vec3};
use shared::random::Random;

/// Что вода знает о городе в этом кадре.
#[derive(Clone, Copy)]
pub struct WaterSurroundings<'a> {
    pub city: &'a City,
    pub boxes: &'a dyn WaterBoxes,
    pub houses: &'a dyn FloodedCity,
    /// катер игрока, корабли и прочие, за кем остаётся след
    pub vessels: &'a [(Vessel, VesselPose)],
    /// скорость катера игрока, в воздухе меньше; None: он не на катере
    pub boat_speed: Option<f64>,
}

/// Что погода знает об игре в этом кадре.
#[derive(Clone, Copy, Debug)]
pub struct WeatherMoment {
    /// секунды с запуска
    pub now: f64,
    pub is_in_car: bool,
    /// сколько узоров ещё не испечено
    pub bakes_left: usize,
}

/// Небо, погода, вода и трава на сцене. Методы зовут из одноимённых мест `FrameWorld`.
#[derive(Debug)]
pub struct Outdoors {
    pub weather: Weather,
    pub sea: Sea,
    pub surface: WaterSurface,
    pub spray: WaterSpray,
    pub grass: Grass,
    /// где на карте вода
    pub water_mask: WaterMask,
    water: MeshKey,
    screen: ScreenPass,
    memory: WorkshopMemory,
}

fn water_viewer(view: &FrameView) -> WaterViewer {
    WaterViewer { x: view.x, y: view.y, yaw: view.yaw, eye_height: view.eye_height, boat_yaw: view.boat_yaw }
}

impl Outdoors {
    pub fn new(stage: &mut Stage, studio: &Studio, city: &City) -> Self {
        let scene = &mut stage.scene;
        let (device, shared) = (scene.graphics.device, scene.shared.clone());
        let mut sea = Sea::default();
        let water_mask = add_far_ground(scene, &mut sea, studio, city);
        add_sky(scene);
        let surface = WaterSurface::new(&mut scene.store, &shared, device.is_mobile, device.is_mobile || device.is_apple_desktop);
        Self {
            water: surface.add_mesh(scene),
            surface,
            spray: WaterSpray::new(scene),
            weather: Weather::new(shared.all()),
            sea,
            grass: Grass::new(scene),
            water_mask,
            screen: ScreenPass::new(&mut scene.store),
            memory: WorkshopMemory::default(),
        }
    }

    /// Волны этого кадра. Зовут первым: по ним качаются катер и корабли.
    pub fn step_sea(&mut self, view: &FrameView) {
        self.memory.next_frame();
        self.sea.set_time(view.clock);
        [self.sea.wave_strength, self.sea.flood] = sea_waves(view);
    }

    pub fn step_grass(&mut self, stage: &mut Stage, view: &FrameView, land: &dyn GrassLand) {
        self.grass.step(&mut stage.scene, view, land);
    }

    /// Рисует карту берегов, пока экран закрыт. false: шейдеры ещё не собрались.
    pub fn prepare_shore(&mut self, stage: &mut Stage, view: &FrameView, around: &WaterSurroundings) -> bool {
        let Stage { renderer, scene } = stage;
        let workshop = &mut GpuWorkshop { renderer, materials: &mut scene.materials, screen: &self.screen, memory: &mut self.memory };
        let stage = &mut WaterStage { workshop, store: &mut scene.store, sea: &self.sea, city: around.city, boxes: around.boxes };
        self.surface.prepare_shore(stage, &water_viewer(view))
    }

    pub fn step_water(
        &mut self,
        stage: &mut Stage,
        view: &FrameView,
        camera: &Camera,
        dt: f64,
        around: &WaterSurroundings,
        random: &mut dyn Random,
    ) {
        let viewer = water_viewer(view);
        for (vessel, pose) in around.vessels {
            self.surface.wakes.track(*vessel, pose, &viewer, self.sea.time());
        }
        let now = Moment { dt, level: view.water_level, sea: &self.sea, viewer: &viewer, city: around.houses };
        let (wakes, piers) = self.surface.split();
        self.spray.step(&mut stage.scene, &now, around.boat_speed, wakes, piers, random);

        let Stage { renderer, scene } = stage;
        let is_light = scene.graphics.is_light_desktop();
        let detail = if is_light { 0 } else { scene.graphics.settings[Setting::Waves] as usize };
        let frame = WaterFrame { viewer, detail, fov: camera.fov(), picture_height: scene.size.1.into() };
        let node = scene.meshes[self.water].node;
        let workshop = &mut GpuWorkshop { renderer, materials: &mut scene.materials, screen: &self.screen, memory: &mut self.memory };
        let stage = &mut WaterStage { workshop, store: &mut scene.store, sea: &self.sea, city: around.city, boxes: around.boxes };
        self.surface.step(stage, node, &frame);
    }

    pub fn step_weather(
        &mut self,
        stage: &mut Stage,
        view: &FrameView,
        eye: Vec3,
        dt: f64,
        moment: &WeatherMoment,
        random: &mut dyn Random,
    ) -> WeatherNews {
        let Stage { renderer, scene } = stage;
        let graphics = &scene.graphics;
        let viewer =
            WeatherViewer { x: view.x, y: view.y, yaw: view.yaw, pitch: view.pitch, ground: view.ground, eye_height: view.eye_height };
        let frame = WeatherFrame {
            dt,
            now: moment.now,
            eye,
            viewer,
            water_level: view.water_level,
            quality: graphics.requested as u8,
            has_volume_clouds: graphics.settings[Setting::Clouds] > 0.,
            lens: graphics.settings[Setting::Lens],
            is_in_car: moment.is_in_car,
            is_lite: graphics.is_weak_and_low(),
            is_city_graphics: !graphics.settings.has_full_effects,
            bakes_left: moment.bakes_left,
            aspect: f64::from(scene.size.0) / f64::from(scene.size.1),
        };
        let workshop = &mut GpuWorkshop { renderer, materials: &mut scene.materials, screen: &self.screen, memory: &mut self.memory };
        let shared = scene.shared.all();
        let news = self.weather.step(&mut WeatherStage { workshop, store: &mut scene.store, scene: scene.extras, shared, random }, &frame);
        self.weather.light_by_flash(shared);
        news
    }

    /// Дождь, капли и брызги видны только в проходе игрока, не в отражении.
    pub fn show_weather(&mut self, stage: &mut Stage, is_main: bool) {
        self.weather.show(&mut stage.scene.store, is_main);
        self.spray.show(&mut stage.scene.store, is_main);
    }

    /// Забирает свежее отражение.
    pub fn take_mirror(&mut self, stage: &mut Stage, picture: TargetKey) {
        let Stage { renderer, scene } = stage;
        let workshop = &mut GpuWorkshop { renderer, materials: &mut scene.materials, screen: &self.screen, memory: &mut self.memory };
        self.surface.take_mirror(workshop, &mut scene.store, picture);
    }

    pub fn set_mirror_matrix(&mut self, matrix: Mat4) {
        self.surface.uniforms.mirror_matrix.set(matrix);
    }

    /// Отражений нет: вода показывает круговую картинку берега, за кадр в ней обновляется не больше одной стороны.
    pub fn draw_panorama(&mut self, stage: &mut Stage, view: &FrameView, eye: Vec3, wish: &PanoramaWish) {
        if !self.surface.is_ready() {
            return;
        }
        let frame = PanoramaFrame {
            eye,
            viewer: water_viewer(view),
            water_level: view.water_level,
            now: wish.frame.into(),
            picture_height: stage.scene.size.1.into(),
            sky: &view.sky,
            interval: match wish.is_water_seen {
                true if stage.scene.graphics.is_light_desktop() => 14.,
                true => 9.,
                false => 40.,
            },
        };
        let scene = &mut stage.scene;
        let is_water = |x, y| self.water_mask.is_water(x, y);
        let aimed = self.surface.aim_panorama(&mut scene.store, &scene.shared, &frame, &self.sea, &is_water);
        if let Some((shot, target)) = aimed {
            stage.renderer.set_target(&mut stage.scene.store, Some(target), 0);
            stage.renderer.set_clear_color(Color::WHITE, 1.);
            stage.renderer.clear();
            let pass = Pass { has_water_cut: shot.has_water_cut, ..Pass::mirror(&shot.view, shot.fov, eye) };
            if wish.is_coarse {
                stage.draw_panorama(pass, view);
            } else {
                stage.draw_pass(pass, view);
            }
            let Stage { renderer, scene } = &mut *stage;
            let workshop = &mut GpuWorkshop { renderer, materials: &mut scene.materials, screen: &self.screen, memory: &mut self.memory };
            self.surface.finish_panorama(workshop, &mut scene.store, &scene.shared, &shot, eye);
        }
        self.surface.show_panorama(&stage.scene.store, &frame);
    }
}
