//! Рисует Летний сад без окна: деревья, изгороди и клумбы на голой земле. Картинки ложатся в папку для проверок.
#![cfg(not(target_arch = "wasm32"))]

#[path = "../../city/tests/plan_kit/mod.rs"]
mod plan_kit;

use std::path::Path;
use std::sync::{Arc, LazyLock};

use canvas::Studio;
use city::props::build_foliage_atlas;
use city::tiles::{BuildingTile, CityGenerator, CityPlan, StreetTile};
use gpu::draw::{Renderer, Snapshot};
use gpu::scene::{Attribute, Geometry, Uniforms};
use gpu::shaders::engine::page::shaders::surface::{GENERIC_FRAG, GENERIC_VERT};
use render::camera::Camera;
use render::device::Device;
use render::frame::{Frame, FrameWorld};
use render::frame_view::{FrameView, PlayerMode};
use render::materials::MaterialOptions;
use render::post::PostPipeline;
use render::quality::{Care, Graphics};
use render::scene::Scene;
use render::settings::{GraphicsSettings, SettingsHome};
use render::shared_uniforms::SharedUniforms;
use render::sky::{SkyLight, WeatherKind};
use render::stage::Stage;
use render::tiles::DrawnTile;
use render::time_of_day::TimeOfDay;
use shared::city::{Buildings, tile_index_at};
use shared::geometry::MeshBuilder;
use shared::math::{Mat4, Vec3};
use world::props::greenery::{GreenLand, GreenMoment, Greenery};

const WIDTH: u32 = 1280;
const HEIGHT: u32 = 720;
const LEAF_ATLAS: u32 = 1024;

static PLAN: LazyLock<Arc<CityPlan>> = LazyLock::new(|| Arc::new(plan_kit::open_plan()));
static TILES: LazyLock<Vec<(BuildingTile, StreetTile)>> = LazyLock::new(|| {
    let mut generator = CityGenerator::new(PLAN.clone(), Studio::fingerprint());
    let places = (0..3).flat_map(|column| (0..3).map(move |row| [f64::from(column) * 500.0 + 500.0, f64::from(row) * 500.0]));
    let tiles = places.filter_map(|[x, y]| tile_index_at(x, y));
    tiles.map(|tile| (generator.building_tile(tile), generator.street_tile(tile))).collect()
});

fn save(name: &str, picture: &Snapshot) {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let mut encoder = png::Encoder::new(std::fs::File::create(&path).unwrap(), picture.width, picture.height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.write_header().and_then(|mut writer| writer.write_image_data(&picture.bytes)).unwrap();
    println!("{}", path.display());
}

fn add_ground(scene: &mut Scene, [x, y]: [f64; 2]) {
    let mut builder = MeshBuilder::new();
    builder.at(x, y, 0.);
    builder.block(0., -0.5, 0., 1600., 0.5, 1600., 1., [96., 112., 70.]);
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

/// Земля, где газон всюду.
struct Land;

impl GreenLand for Land {
    fn buildings(&self) -> &Buildings {
        &PLAN.city.buildings
    }

    fn vases(&self, tile: usize) -> Option<&[[f64; 5]]> {
        TILES.iter().find(|tiles| tiles.1.tile == tile).map(|tiles| tiles.1.vases.as_slice())
    }

    fn is_lawn(&self, _: f64, _: f64) -> bool {
        true
    }
}

struct Garden {
    view: FrameView,
    greenery: Greenery,
    now: f64,
}

impl FrameWorld for Garden {
    fn begin(&mut self, stage: &mut Stage, dt: f64) -> FrameView {
        self.view.clock += dt;
        self.now += dt * 1000.0;
        let light = SkyLight { indirect: 1., shadow: 1., is_city_graphics: true, has_volume_clouds: false };
        light.show(&self.view.sky, WeatherKind::Clear, stage.scene.shared.all());
        self.view
    }

    fn draw_underground(&mut self, _: &mut Stage, _: &mut PostPipeline, _: f64) {}

    fn update(&mut self, stage: &mut Stage, view: &FrameView, _: &Camera, _: f64) {
        self.greenery.step(stage, &GreenMoment { view, land: &Land, now: self.now, is_smooth: false });
    }
}

fn shoot(name: &str, time: TimeOfDay, [x, y, height]: [f64; 3], pitch: f64, level: usize) -> Snapshot {
    let sky = time.sky();
    let view = FrameView {
        mode: PlayerMode::Walk,
        x,
        y,
        yaw: 0.3,
        pitch,
        eye_height: height,
        camera_height: height,
        sky,
        target_azimuth: sky.azimuth,
        is_veiled: true,
        ..FrameView::default()
    };
    let shared = SharedUniforms::default();
    let renderer = pollster::block_on(Renderer::headless(WIDTH, HEIGHT, shared.all())).expect("видеокарта есть");
    let home = SettingsHome { is_mobile: false, has_full_effects: true, pixel_ratio: 1. };
    let graphics = Graphics::new(Device::default(), Care::new(0), GraphicsSettings::new(home, level), level);
    let mut stage = Stage::new(renderer, Scene::new(shared, graphics, None));
    let mut post = PostPipeline::new(&mut stage.scene.store, &stage.scene.shared.all().clone());
    add_ground(&mut stage.scene, [x, y]);
    let mut greenery = Greenery::new(&mut stage.scene, false);
    greenery.set_leaves(&mut stage.scene, LEAF_ATLAS, build_foliage_atlas(&Studio::with_builtin_fonts(), LEAF_ATLAS));
    for (city, _) in TILES.iter() {
        greenery.add_tile(&mut stage.scene, city.tile, city.origin, &city.plants);
        stage.scene.tiles.city.insert(city.tile as i32, DrawnTile { is_ready: true, ..DrawnTile::default() });
    }
    let mut world = Garden { view, greenery, now: 0.0 };
    let mut frame = Frame::new(&mut stage);
    frame.resize(&mut stage, &mut post, f64::from(WIDTH), f64::from(HEIGHT));
    for _ in 0..40 {
        frame.draw(&mut stage, &mut post, &mut world, 1. / 60., || 0.);
        stage.renderer.wait_pipelines();
        stage.renderer.finish();
    }
    assert_eq!(stage.renderer.take_errors(), Vec::<String>::new());
    if let Some(atlas) = world.greenery.atlas_target() {
        save(&format!("atlas-{name}"), &stage.renderer.read_target(&mut stage.scene.store, atlas, 0));
    }
    let picture = stage.renderer.read_frame().expect("рисуем без окна");
    save(name, &picture);
    picture
}

/// Доля точек, где зелёного больше, чем красного и синего, в процентах; только верхняя половина, без земли.
fn green_share(picture: &Snapshot) -> f64 {
    let dots = &picture.bytes.as_chunks::<4>().0[..(WIDTH * HEIGHT / 2) as usize];
    dots.iter().filter(|dot| dot[1] > dot[0] && dot[1] > dot[2]).count() as f64 * 100.0 / dots.len() as f64
}

#[test]
fn draw_summer_garden_from_ground_and_air_shows_trees_and_hedges() {
    // Act
    let ground = shoot("garden-day.png", TimeOfDay::Day, [1010.0, 480.0, 1.7], 0.05, 2);
    let air = shoot("garden-air.png", TimeOfDay::Day, [1010.0, 300.0, 60.0], -0.25, 2);
    let autumn = shoot("garden-autumn.png", TimeOfDay::Autumn, [1010.0, 480.0, 1.7], 0.05, 1);
    let winter = shoot("garden-winter.png", TimeOfDay::Winter, [1010.0, 480.0, 1.7], 0.05, 0);

    // Assert
    let [ground, air, autumn, winter] = [ground, air, autumn, winter].map(|picture| green_share(&picture));
    assert!(ground > 12.0 && air > 5.0, "с земли {ground}%, с воздуха {air}%");
    assert!(autumn < ground && winter < ground, "осенью {autumn}%, зимой {winter}%, летом {ground}%");
}
