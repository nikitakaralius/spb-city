//! Рисует Неву без окна настоящим кадром: небо, погода, вода и трава. Картинки ложатся в папку для проверок.

#![cfg(not(target_arch = "wasm32"))]

use canvas::Studio;
use gpu::draw::{Renderer, Snapshot};
use gpu::scene::{Attribute, Geometry, TargetKey, Uniforms};
use gpu::shaders::engine::page::shaders::surface::{GENERIC_FRAG, GENERIC_VERT};
use render::camera::Camera;
use render::device::Device;
use render::frame::{Frame, FrameWorld, PanoramaWish};
use render::frame_view::{FrameView, PlayerMode};
use render::grass::GrassLand;
use render::materials::MaterialOptions;
use render::outdoors::{Outdoors, WaterSurroundings, WeatherMoment};
use render::patterns::Patterns;
use render::post::PostPipeline;
use render::quality::{Care, Graphics};
use render::scene::Scene;
use render::settings::{GraphicsSettings, SettingsHome};
use render::shared_uniforms::SharedUniforms;
use render::sky::{SkyLight, WeatherKind};
use render::stage::Stage;
use render::time_of_day::TimeOfDay;
use render::water::spray::FloodedCity;
use render::water::{Vessel, VesselPose, WaterBox, WaterBoxes};
use shared::city::{City, Road};
use shared::geometry::MeshBuilder;
use shared::js;
use shared::math::{Mat4, Vec3};
use shared::random::SeededRandom;
use std::path::Path;
use std::sync::LazyLock;

const SIZE: (f64, f64) = (1280., 720.);

static CITY: LazyLock<City> = LazyLock::new(|| {
    let read = |name: &str| std::fs::read(format!("{}/../../../client/data/{name}", env!("CARGO_MANIFEST_DIR"))).unwrap();
    City::decode(&read("city.bin"), &read("roads/routes.json")).unwrap()
});

fn save(name: &str, picture: &Snapshot) {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let mut encoder = png::Encoder::new(std::fs::File::create(&path).unwrap(), picture.width, picture.height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.write_header().unwrap().write_image_data(&picture.bytes).unwrap();
    println!("{}", path.display());
}

/// Берег вместо настоящего: ряд домов на западе, лужайка вокруг и две опоры в воде.
struct Banks {
    piers: Vec<WaterBox>,
    lawn: Vec<u8>,
}

impl WaterBoxes for Banks {
    fn piers(&self) -> &[WaterBox] {
        &self.piers
    }

    fn stairs(&self, _: usize) -> Vec<WaterBox> {
        vec![]
    }
}

impl FloodedCity for Banks {
    fn walls_of(&self, _: usize) -> Vec<[f64; 4]> {
        vec![[560., 1000., 560., 1160.]]
    }

    fn is_inside_building(&self, x: f64, _: f64) -> bool {
        x < 560.
    }

    fn is_navigable(&self, x: f64, _: f64) -> bool {
        x > 562.
    }
}

impl GrassLand for Banks {
    fn has_tile(&self, _: usize) -> bool {
        true
    }

    fn lawns(&self, _: usize) -> Option<&[u8]> {
        Some(&self.lawn)
    }

    fn roads_near(&self, _: f64, _: f64) -> Vec<&Road> {
        vec![]
    }
}

/// Дома поперёк взгляда и, если надо, земля под ногами.
fn add_houses(scene: &mut Scene, view: &FrameView, has_ground: bool) {
    let mut builder = MeshBuilder::new();
    if has_ground {
        builder.at(view.x, view.y, 0.);
        builder.block(0., -0.5, 0., 400., 0.5, 400., 0., [60., 80., 40.]);
    }
    let (sin, cos) = (js::sin(view.yaw), js::cos(view.yaw));
    for step in 0..13 {
        let (ahead, aside) = (130., f64::from(step - 6) * 26.);
        builder.at(view.x + sin * ahead + cos * aside, view.y + cos * ahead - sin * aside, 0.);
        let shade = 150. + f64::from(step * 7 % 5) * 20.;
        builder.block(0., -3., 0., 22., 18. + f64::from(step * 5 % 7) * 3., 16., view.yaw, [shade, shade * 0.8, shade * 0.6]);
    }
    let mesh = builder.mesh;
    let geometry = Geometry::new()
        .with("aP", Attribute::vertices(mesh.positions, 4))
        .with("aN", Attribute::vertices(mesh.normals, 4))
        .with("aK", Attribute::vertices(mesh.colors, 4))
        .with("aT", Attribute::vertices(mesh.uvs, 2))
        .with_index(mesh.indices);
    let geometry = scene.store.add_geometry(geometry);
    let uniforms = Uniforms::new().with("uO", Vec3::ZERO).with("uMat", Mat4::IDENTITY).with("uS", 1);
    scene.add_mesh(geometry, (GENERIC_VERT, GENERIC_FRAG), &uniforms, &MaterialOptions::default());
}

/// Игра вокруг кадра: игрок стоит, мимо идёт катер.
struct Riverside {
    view: FrameView,
    time: TimeOfDay,
    kind: WeatherKind,
    outdoors: Outdoors,
    banks: Banks,
    random: SeededRandom,
    now: f64,
    vessels: Vec<(Vessel, VesselPose)>,
}

impl FrameWorld for Riverside {
    fn begin(&mut self, stage: &mut Stage, dt: f64) -> FrameView {
        self.now += dt;
        self.view.clock = self.now;
        self.view.sky = self.outdoors.weather.goal(self.time);
        let settings = &stage.scene.graphics.settings;
        let has_volume_clouds = settings[render::settings::Setting::Clouds] > 0.;
        let light = SkyLight { indirect: 1., shadow: 1., is_city_graphics: !settings.has_full_effects, has_volume_clouds };
        light.show(&self.view.sky, self.kind, stage.scene.shared.all());
        stage.scene.shared.water_level.set(self.view.water_level);
        self.outdoors.step_sea(&self.view);
        self.view
    }

    fn draw_underground(&mut self, _: &mut Stage, _: &mut PostPipeline, _: f64) {}

    fn update(&mut self, stage: &mut Stage, view: &FrameView, _: &Camera, _: f64) {
        self.outdoors.step_grass(stage, view, &self.banks);
    }

    fn step_water(&mut self, stage: &mut Stage, view: &FrameView, camera: &Camera, dt: f64) {
        for (_, pose) in &mut self.vessels {
            pose.x += js::sin(pose.heading) * pose.speed * dt;
            pose.y += js::cos(pose.heading) * pose.speed * dt;
        }
        let banks = &self.banks;
        let around = WaterSurroundings { city: &CITY, boxes: banks, houses: banks, vessels: &self.vessels, boat_speed: None };
        self.outdoors.step_water(stage, view, camera, dt, &around, &mut self.random);
    }

    fn step_weather(&mut self, stage: &mut Stage, eye: Vec3, dt: f64) {
        let moment = WeatherMoment { now: self.now, is_in_car: false, bakes_left: 0 };
        self.outdoors.step_weather(stage, &self.view, eye, dt, &moment, &mut self.random);
    }

    fn show_weather(&mut self, stage: &mut Stage, is_main: bool) {
        self.outdoors.show_weather(stage, is_main);
    }

    fn take_mirror(&mut self, stage: &mut Stage, picture: TargetKey) {
        self.outdoors.take_mirror(stage, picture);
    }

    fn set_mirror_matrix(&mut self, matrix: Mat4) {
        self.outdoors.set_mirror_matrix(matrix);
    }

    fn draw_panorama(&mut self, stage: &mut Stage, view: &FrameView, eye: Vec3, wish: &PanoramaWish) {
        self.outdoors.draw_panorama(stage, view, eye, wish);
    }
}

/// Что под ногами.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Ground {
    Water,
    Bare,
    Lawn,
}

/// Что снять.
#[derive(Clone, Copy)]
struct Shot {
    name: &'static str,
    time: TimeOfDay,
    kind: WeatherKind,
    level: usize,
    view: FrameView,
    frames: u32,
    ground: Ground,
}

/// С середины Невы на запад, днём солнце за спиной.
fn over_neva(name: &'static str, time: TimeOfDay, yaw: f64) -> Shot {
    let height = 9.;
    let view = FrameView {
        mode: PlayerMode::Fly,
        x: 650.,
        y: 1090.,
        yaw,
        pitch: -0.04,
        eye_height: height,
        camera_height: height,
        is_water_near: true,
        is_veiled: true,
        ..FrameView::default()
    };
    Shot { name, time, kind: WeatherKind::Clear, level: 2, view, frames: 150, ground: Ground::Water }
}

fn shoot(shot: Shot) -> Snapshot {
    let shared = SharedUniforms::default();
    let renderer = pollster::block_on(Renderer::headless(SIZE.0 as u32, SIZE.1 as u32, shared.all())).expect("видеокарта есть");
    let device = Device::recognize(renderer.gpu_name(), false);
    let home = SettingsHome { is_mobile: false, has_full_effects: true, pixel_ratio: 1. };
    let graphics = Graphics::new(device, Care::new(0), GraphicsSettings::new(home, shot.level), shot.level);
    let mut stage = Stage::new(renderer, Scene::new(shared, graphics, None));
    add_houses(&mut stage.scene, &shot.view, shot.ground != Ground::Water);
    let mut outdoors = Outdoors::new(&mut stage, &Studio::with_builtin_fonts(), &CITY);
    outdoors.weather.set(shot.kind);
    let mut patterns = Patterns::new(&mut stage.scene);
    patterns.step(&mut stage);
    while patterns.left() > 0 {
        patterns.step(&mut stage);
    }
    let (x, y) = (shot.view.x, shot.view.y);
    let pier = |ahead: f64, aside: f64| {
        let (sin, cos) = (js::sin(shot.view.yaw), js::cos(shot.view.yaw));
        WaterBox { center: [x + sin * ahead + cos * aside, y + cos * ahead - sin * aside], axis: [1., 0.], half: [2., 9.] }
    };
    let heading = shot.view.yaw + 1.4;
    let boat = VesselPose {
        x: x + js::sin(shot.view.yaw) * 45. - 25.,
        y: y + js::cos(shot.view.yaw) * 45.,
        heading,
        half_width: 1.6,
        length: 12.,
        speed: 7.,
    };
    let mut world = Riverside {
        view: shot.view,
        time: shot.time,
        kind: shot.kind,
        outdoors,
        banks: Banks {
            piers: vec![pier(60., -25.), pier(70., 30.)],
            lawn: vec![if shot.ground == Ground::Lawn { 255 } else { 0 }; 131072],
        },
        random: SeededRandom::new(1),
        now: 20.,
        vessels: vec![(Vessel::Ship(1), boat)],
    };
    let mut frame = Frame::new(&mut stage);
    let mut post = PostPipeline::new(&mut stage.scene.store, stage.scene.shared.all());
    frame.resize(&mut stage, &mut post, SIZE.0, SIZE.1);
    for _ in 0..shot.frames {
        frame.draw(&mut stage, &mut post, &mut world, 1. / 30., || 0.);
        stage.renderer.wait_pipelines();
        stage.renderer.read_frame();
    }
    assert_eq!(stage.renderer.take_errors(), Vec::<String>::new());
    let picture = stage.renderer.read_frame().expect("рисуем без окна");
    save(shot.name, &picture);
    picture
}

/// Средний цвет куска картинки во всю ширину, от 0 до 255. Края в долях её высоты.
fn color(picture: &Snapshot, top: f64, bottom: f64) -> [f64; 3] {
    let row = |share: f64| (share * f64::from(picture.height)) as usize * picture.width as usize;
    let dots = &picture.bytes.as_chunks::<4>().0[row(top)..row(bottom)];
    [0, 1, 2].map(|part| dots.iter().map(|dot| f64::from(dot[part])).sum::<f64>() / dots.len() as f64)
}

fn brightness([red, green, blue]: [f64; 3]) -> f64 {
    (red + green + blue) / 3.
}

/// Доля травяных точек в нижней половине: жёлто-зелёные, синего в них заметно меньше.
fn green_share(picture: &Snapshot) -> f64 {
    let dots = picture.bytes.as_chunks::<4>().0;
    let lower = &dots[dots.len() / 2..];
    let is_green = |dot: &&[u8; 4]| dot[1] > dot[0] && dot[1] > dot[2].saturating_add(30);
    lower.iter().filter(is_green).count() as f64 / lower.len() as f64
}

#[test]
fn draw_neva_noon_sunset_night_changes_sky_and_water() {
    // Arrange
    let shots = [
        over_neva("neva-noon.png", TimeOfDay::Day, -1.5),
        over_neva("neva-sunset.png", TimeOfDay::Dusk, -0.9),
        over_neva("neva-night.png", TimeOfDay::Night, -1.5),
    ];

    // Act
    let pictures = shots.map(shoot);

    // Assert
    let [noon, sunset, night] = pictures.each_ref().map(|picture| color(picture, 0., 0.25));
    assert!(noon[2] > noon[0] && sunset[0] > sunset[2] * 1.2, "днём небо синее, на закате рыжее: {noon:?}, {sunset:?}");
    assert!(brightness(noon) > brightness(night) * 1.5, "ночью темнее: {noon:?}, {night:?}");
    let water = pictures.each_ref().map(|picture| brightness(color(picture, 0.6, 1.)));
    assert!(water[0] > water[2] * 1.3 && water[2] > 1., "вода {water:?}");
}

#[test]
fn draw_neva_light_level_shows_houses_in_panorama() {
    // Arrange
    // первые стороны сняты раньше, чем собрались шейдеры домов; заново их снимают через 420 кадров
    let shot = Shot { level: 0, frames: 500, ..over_neva("neva-light.png", TimeOfDay::Day, -1.5) };

    // Act
    let picture = shoot(shot);

    // Assert
    let [red, _, blue] = color(&picture, 0.57, 0.7);
    assert!(red > blue, "под домами вода рыжая: {red} и {blue}");
}

#[test]
fn draw_storm_covers_sky() {
    // Arrange
    let clear = over_neva("neva-clear.png", TimeOfDay::Day, -1.5);
    let storm = Shot { name: "neva-storm.png", kind: WeatherKind::Storm, ..clear };

    // Act
    let [clear, storm] = [clear, storm].map(|shot| brightness(color(&shoot(shot), 0., 0.25)));

    // Assert
    assert!(storm < clear * 0.7, "небо в грозу {storm}, в ясный день {clear}");
}

#[test]
fn draw_flooded_street_shows_dirty_water() {
    // Arrange
    let neva = over_neva("flood.png", TimeOfDay::Day, -1.2);
    let view = FrameView { mode: PlayerMode::Walk, x: 600., eye_height: 3.2, camera_height: 3.2, water_level: 1., ..neva.view };

    // Act
    let picture = shoot(Shot { view, kind: WeatherKind::Rain, ..neva });

    // Assert
    let [red, _, blue] = color(&picture, 0.6, 1.);
    assert!(red > blue, "вода бурая: {red} и {blue}");
}

#[test]
fn draw_lawn_grows_green_grass() {
    // Arrange
    let neva = over_neva("lawn.png", TimeOfDay::Day, -1.2);
    let view = FrameView { mode: PlayerMode::Walk, y: 2600., eye_height: 1.7, camera_height: 1.7, pitch: -0.3, ..neva.view };
    let lawn = Shot { view, ground: Ground::Lawn, ..neva };
    let bare = Shot { name: "bare-ground.png", ground: Ground::Bare, ..lawn };

    // Act
    let [lawn, bare] = [lawn, bare].map(|shot| green_share(&shoot(shot)));

    // Assert
    assert!(lawn > 0.1 && bare < 0.01, "зелёных точек с травой {lawn}, без неё {bare}");
}
