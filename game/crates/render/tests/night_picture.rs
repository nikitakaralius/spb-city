//! Рисует ночной город без окна настоящим кадром: огни, гирлянды и вся обработка. Картинки ложатся в папку для проверок.

#![cfg(not(target_arch = "wasm32"))]

use gpu::draw::{Renderer, Snapshot};
use gpu::scene::{Attribute, Geometry, Uniforms};
use gpu::shaders::engine::page::shaders::surface::{GENERIC_FRAG, GENERIC_VERT};
use render::camera::Camera;
use render::device::Device;
use render::frame::{Frame, FrameWorld};
use render::frame_view::{FrameView, PlayerMode};
use render::materials::MaterialOptions;
use render::new_year::{DecorationsBuilder, NewYearLights, Surroundings};
use render::night::{CityLightsBuilder, LampSources, LampTile, NightLights, NightView, StreetLight, TowerLandmarks};
use render::post::PostPipeline;
use render::quality::{Care, Graphics};
use render::scene::Scene;
use render::settings::{GraphicsSettings, SettingsHome};
use render::shared_uniforms::SharedUniforms;
use render::sky::{SkyLight, WeatherKind};
use render::stage::Stage;
use render::time_of_day::TimeOfDay;
use shared::city::City;
use shared::geometry::{Mesh, MeshBuilder};
use shared::js;
use shared::math::{Mat4, Vec2, Vec3};
use std::path::Path;
use std::sync::{Arc, LazyLock};

const WIDTH: u32 = 1280;
const HEIGHT: u32 = 720;

static CITY: LazyLock<Arc<City>> = LazyLock::new(|| {
    let read = |name: &str| std::fs::read(format!("{}/../../../client/data/{name}", env!("CARGO_MANIFEST_DIR"))).unwrap();
    Arc::new(City::decode(&read("city.bin"), &read("roads/routes.json")).unwrap())
});

fn save(name: &str, picture: &Snapshot) {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let file = std::fs::File::create(&path).expect("папка для проверок есть");
    let mut encoder = png::Encoder::new(file, picture.width, picture.height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.write_header().and_then(|mut writer| writer.write_image_data(&picture.bytes)).expect("картинка записалась");
    println!("{}", path.display());
}

/// Ось Невского.
fn nevsky(x: f64) -> f64 {
    -416. - 0.2509 * (x - 581.)
}

/// Дома вдоль Невского вместо настоящих: бруски с мостовой под ними.
fn street_of_blocks(has_horizon: bool) -> Mesh {
    let mut builder = MeshBuilder::new();
    for step in 0..12 {
        let x = 1500. + f64::from(step) * 50.;
        for side in [1., -1.] {
            let shade = 150. + f64::from(step * 7 % 5) * 15.;
            builder.at(x, nevsky(x), -14.1);
            builder.block(0., 0., side * 29., 44., 16. + f64::from(step % 3) * 3., 18., 0., [shade, shade * 0.85, shade * 0.65]);
        }
    }
    builder.at(1800., nevsky(1800.), 0.);
    builder.block(0., -0.5, 0., 3000., 0.5, 3000., 1., [70., 70., 74.]);
    // ночью вместо неба далёкие стены: без них там белый фон
    let walls = [(-1500., 0., 2., 3000.), (1500., 0., 2., 3000.), (0., -1500., 3000., 2.), (0., 1500., 3000., 2.)];
    for (x, z, width, depth) in walls.into_iter().filter(|_| has_horizon) {
        builder.block(x, 0., z, width, 1400., depth, 0., [90., 90., 100.]);
    }
    builder.mesh
}

fn add_street(scene: &mut Scene, has_horizon: bool) {
    let mesh = street_of_blocks(has_horizon);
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

/// Игра вокруг кадра: стоит на месте и держит огни включёнными.
struct Evening {
    view: FrameView,
    lights: NightLights,
    street: StreetLight,
    new_year: NewYearLights,
    /// фонари рядом, как их отдала бы плитка
    lamps: Vec<f32>,
    frames: u32,
}

impl Evening {
    fn new(stage: &mut Stage, view: FrameView) -> Self {
        let scene = &mut stage.scene;
        add_street(scene, view.sky.night > 0.5);
        let is_near_water = |x: f64, y: f64| x < 0. && y > 300.;
        let mut lights = NightLights::new(scene);
        lights.build(scene, &CITY, &is_near_water, || true);
        let landmarks = TowerLandmarks { lakhta: [-7000.5, 6400.25, 10.], ..TowerLandmarks::default() };
        lights.add_towers(scene, &landmarks, &[]);
        let around = Surroundings { is_blocked: &|x, y| (y - nevsky(x)).abs() > 19., free_spot: &|x, y, _| Some([x, y]) };
        let mut builder = DecorationsBuilder::default();
        let decorations = std::iter::repeat_with(|| builder.step(&CITY, &around)).flatten().next().unwrap();
        let new_year = NewYearLights::new(scene, decorations, [&[]; 5]);
        let (shared, is_mobile) = (scene.shared.all().clone(), false);
        let street = StreetLight::new(&mut scene.store, &shared, is_mobile);
        let mut places = CityLightsBuilder::default();
        let city = std::iter::repeat_with(|| places.step(&CITY, &is_near_water)).flatten().next().unwrap();
        let lamps = city.lamp_places.as_chunks::<2>().0.iter().map(|&[x, z]| [x, z]);
        let lamps = lamps.filter(|[x, z]| (f64::from(*x) - view.x).hypot(f64::from(*z) + view.y) < 700.);
        let lamps = lamps.flat_map(|[x, z]| [x, 0., z, 0., 0.]).collect();
        Self { view, lights, street, new_year, lamps, frames: 0 }
    }
}

impl FrameWorld for Evening {
    fn begin(&mut self, stage: &mut Stage, dt: f64) -> FrameView {
        self.view.clock += dt;
        self.view.x -= 1.4 * dt;
        self.frames += 1;
        // первые тени сняты раньше, чем собрались шейдеры: как будто приехала новая плитка
        if self.frames == 10 {
            stage.scene.tiles.version += 1;
        }
        let light = SkyLight { indirect: 1., shadow: 1., is_city_graphics: true, has_volume_clouds: false };
        light.show(&self.view.sky, WeatherKind::Clear, stage.scene.shared.all());
        self.view
    }

    fn draw_underground(&mut self, _: &mut Stage, _: &mut PostPipeline, _: f64) {}

    fn update(&mut self, stage: &mut Stage, view: &FrameView, _: &Camera, _: f64) {
        let eye = Vec2::new(view.x, view.y);
        let Stage { renderer, scene } = stage;
        if self.street.is_due(eye, view.sky.night, view.sky.winter) {
            let sources =
                LampSources { tiles: vec![LampTile { origin: [view.x - 250., view.y - 250.], lamps: &[] }], ..Default::default() };
            let lamps = shifted(&self.lamps, view);
            let sources = LampSources { tiles: vec![LampTile { lamps: &lamps, ..sources.tiles[0] }], ..sources };
            let points = self.street.draw(renderer, &mut scene.store, &sources, eye, view.sky.winter);
            self.lights.set_near(&mut scene.store, &points.lamps, eye, 500.);
        }
        let night = NightView { place: eye, height: view.eye_height, night: view.sky.night, lights: 1, crowd: 1., is_weak: false };
        self.lights.step(renderer, &mut scene.store, &night);
        self.new_year.show(scene, view.sky.winter > 0.4, view.sky.night);
    }
}

/// Фонари в метрах от угла плитки.
fn shifted(lamps: &[f32], view: &FrameView) -> Vec<f32> {
    let (x, y) = ((view.x - 250.) as f32, (view.y - 250.) as f32);
    lamps.as_chunks::<5>().0.iter().flat_map(|lamp| [lamp[0] - x, lamp[1], lamp[2] + y, lamp[3], lamp[4]]).collect()
}

fn shoot(name: &str, view: FrameView, level: usize, has_full_effects: bool) -> Snapshot {
    let shared = SharedUniforms::default();
    let renderer = pollster::block_on(Renderer::headless(WIDTH, HEIGHT, shared.all())).expect("видеокарта есть");
    let home = SettingsHome { is_mobile: false, has_full_effects, pixel_ratio: 1. };
    let graphics = Graphics::new(Device::default(), Care::new(0), GraphicsSettings::new(home, level), level);
    let mut stage = Stage::new(renderer, Scene::new(shared, graphics, None));
    let mut post = PostPipeline::new(&mut stage.scene.store, &stage.scene.shared.all().clone());
    let mut world = Evening::new(&mut stage, view);
    let mut frame = Frame::new(&mut stage);
    frame.resize(&mut stage, &mut post, f64::from(WIDTH), f64::from(HEIGHT));
    for _ in 0..90 {
        frame.draw(&mut stage, &mut post, &mut world, 1. / 60., || 0.);
        stage.renderer.wait_pipelines();
        stage.renderer.finish();
    }
    assert_eq!(stage.renderer.take_errors(), Vec::<String>::new());
    let picture = stage.renderer.read_frame().expect("рисуем без окна");
    save(name, &picture);
    picture
}

fn evening(time: TimeOfDay, x: f64, height: f64, pitch: f64) -> FrameView {
    let sky = time.sky();
    FrameView {
        mode: if height > 20. { PlayerMode::Fly } else { PlayerMode::Walk },
        x,
        y: nevsky(x),
        // вдоль Невского на запад
        yaw: js::atan2(-1., 0.2509),
        pitch,
        eye_height: height,
        camera_height: height,
        sky,
        target_azimuth: sky.azimuth,
        is_veiled: true,
        ..FrameView::default()
    }
}

/// Доля точек ярче порога, в процентах.
fn bright_share(picture: &Snapshot, limit: u32) -> f64 {
    let dots = picture.bytes.as_chunks::<4>().0;
    let bright = dots.iter().filter(|dot| dot[..3].iter().map(|&part| u32::from(part)).sum::<u32>() > limit * 3).count();
    bright as f64 * 100. / dots.len() as f64
}

#[test]
fn draw_winter_nevsky_garlands_and_lamps_glow() {
    // Arrange
    let view = evening(TimeOfDay::Winter, 1900., 1.7, 0.18);

    // Act
    let picture = shoot("winter-nevsky.png", view, 2, true);

    // Assert
    let share = bright_share(&picture, 180);
    assert!(share > 0.5 && share < 30., "ярких точек {share}%");
}

#[test]
fn draw_night_city_from_above_shows_rows_of_lights() {
    // Arrange
    let view = evening(TimeOfDay::Night, 1900., 400., -0.35);

    // Act
    let picture = shoot("night-above.png", view, 2, false);

    // Assert
    let share = bright_share(&picture, 120);
    assert!(share > 0.2 && share < 30., "ярких точек {share}%");
}

#[test]
fn draw_day_street_every_level_keeps_exposure() {
    // Arrange
    let view = evening(TimeOfDay::Day, 1900., 1.7, 0.05);

    // Act
    let shares = [0, 1, 2, 3].map(|level| bright_share(&shoot(&format!("day-{level}.png"), view, level, true), 90));

    // Assert
    assert!(shares.iter().all(|share| (20. ..=99.9).contains(share)), "светлых точек {shares:?}");
}
