//! Рисует без окна настоящие улицы: плитки города, на них деревья и трава, вокруг игрока предметы, птицы и ткань.
//! Картинки ложатся в папку для проверок.
#![cfg(not(target_arch = "wasm32"))]

#[path = "../../city/tests/plan_kit/mod.rs"]
mod plan_kit;

use std::path::Path;
use std::sync::{Arc, LazyLock};

use canvas::Studio;
use city::props::build_foliage_atlas;
use city::tiles::{CityGenerator, CityPlan};
use gpu::draw::{Renderer, Snapshot};
use render::camera::Camera;
use render::device::Device;
use render::frame::{Frame, FrameWorld};
use render::frame_view::{FrameView, PlayerMode};
use render::grass::Grass;
use render::post::PostPipeline;
use render::quality::{Care, Graphics};
use render::scene::Scene;
use render::settings::{GraphicsSettings, SettingsHome};
use render::shared_uniforms::SharedUniforms;
use render::sky::{SkyLight, WeatherKind};
use render::stage::Stage;
use render::tiles::TileLayer;
use render::time_of_day::TimeOfDay;
use render::water::Sea;
use shared::city::{TILE_SIZE, tile_index_at};
use shared::motion;
use shared::random::SeededRandom;
use world::physics::ground::CityGround;
use world::physics::loose::{CityStreet, LooseProps, PlayerBody, PropKind, SpotKind, StreetFrame};
use world::props::greenery::{GreenMoment, Greenery, TownLand};
use world::props::{PropModel, StreetScene};
use world::town::{BuiltTile, Site, TileBuilder, TileJob, Town, TownLawns};
use world::weather::Wind;

const WIDTH: u32 = 1280;
const HEIGHT: u32 = 720;
const LEAF_ATLAS: u32 = 1024;

static PLAN: LazyLock<Arc<CityPlan>> = LazyLock::new(|| Arc::new(plan_kit::open_plan()));

/// Строит плитки тут же, по одной.
struct Mason {
    generator: CityGenerator,
    built: Vec<BuiltTile>,
}

impl TileBuilder for Mason {
    fn idle(&self) -> usize {
        1
    }

    fn start(&mut self, TileJob { layer, tile }: TileJob) {
        self.built.push(match layer {
            TileLayer::City => BuiltTile::City(Box::new(self.generator.building_tile(tile))),
            TileLayer::Detail => BuiltTile::Street(Box::new(self.generator.street_tile(tile))),
        });
    }

    fn take_built(&mut self) -> Vec<BuiltTile> {
        std::mem::take(&mut self.built)
    }

    fn set_size(&mut self, _: usize) {}

    fn size(&self) -> usize {
        1
    }
}

struct Quarter {
    view: FrameView,
    now: f64,
    ground: CityGround,
    town: Town,
    greenery: Greenery,
    grass: Grass,
    props: LooseProps,
    street: StreetScene,
    random: SeededRandom,
}

impl Quarter {
    fn new(scene: &mut Scene, [x, y]: [f64; 2]) -> Self {
        let mut ground = CityGround::new(Arc::new(PLAN.city.clone()));
        let mut greenery = Greenery::new(scene, false);
        greenery.set_leaves(scene, LEAF_ATLAS, build_foliage_atlas(&Studio::with_builtin_fonts(), LEAF_ATLAS));
        let mut mason = Mason { generator: CityGenerator::new(PLAN.clone(), Studio::with_builtin_fonts()), built: Vec::new() };
        for (column, row) in (-1..=1).flat_map(|column| (-1..=1).map(move |row| (f64::from(column), f64::from(row)))) {
            let Some(tile) = tile_index_at(x + column * TILE_SIZE, y + row * TILE_SIZE) else { continue };
            mason.start(TileJob { layer: TileLayer::City, tile });
            mason.start(TileJob { layer: TileLayer::Detail, tile });
        }
        let mut town = Town::new();
        town.collect(&mut mason);
        while town.waiting() > 0 {
            town.assemble_first(&mut Site { scene, ground: &mut ground, guest: &mut greenery });
        }
        let mut random = SeededRandom::new(7);
        let props = LooseProps::new(&PropModel::TourBoat.build(), &mut random);
        let street = StreetScene::new(scene, &props, &Studio::with_builtin_fonts());
        Self { view: FrameView::default(), now: 0.0, ground, town, greenery, grass: Grass::new(scene), props, street, random }
    }

    fn look_at(&mut self, sky: TimeOfDay, [x, y]: [f64; 2], yaw: f64, pitch: f64) {
        let height = self.ground.height(x, y, 30.0).unwrap_or(0.0) + 1.7;
        self.view = FrameView {
            mode: PlayerMode::Walk,
            x,
            y,
            yaw,
            pitch,
            ground: height - 1.7,
            eye_height: height,
            camera_height: height,
            sky: sky.sky(),
            target_azimuth: sky.sky().azimuth,
            is_veiled: true,
            ..FrameView::default()
        };
    }

    fn step_props(&mut self, scene: &mut Scene, dt: f64) {
        let Self { view, now, ground, town, props, street, random, .. } = self;
        let frame = StreetFrame {
            dt,
            time: *now / 1000.0,
            mode: motion::PlayerMode::Walk,
            is_intro_shown: false,
            is_rich: true,
            may_rescan: true,
            water: view.water_level,
            winter: view.sky.winter,
            wetness: view.sky.wetness,
            night: view.sky.night,
            player: PlayerBody { x: view.x, y: view.y, eyes: view.eye_height, yaw: view.yaw, velocity: [0.0; 2], is_swimming: false },
            street: &CityStreet { ground, parapets: town.parapets(), sea: &Sea::default(), wind: &Wind::new(0.0, false, false) },
            tiles: &town.prop_tiles(),
            passersby: &[],
            cars: &[],
            standing_cars: &[],
            trams: &[],
            driven: None,
        };
        props.step(&frame, &mut || street.paint_atlas(), random);
        street.show(scene, props, [view.x, view.y], true);
    }
}

impl FrameWorld for Quarter {
    fn begin(&mut self, stage: &mut Stage, dt: f64) -> FrameView {
        self.view.clock += dt;
        self.now += dt * 1000.0;
        let light = SkyLight { indirect: 1., shadow: 1., is_city_graphics: true, has_volume_clouds: false };
        light.show(&self.view.sky, WeatherKind::Clear, stage.scene.shared.all());
        self.step_props(&mut stage.scene, dt);
        self.view
    }

    fn draw_underground(&mut self, _: &mut Stage, _: &mut PostPipeline, _: f64) {}

    fn update(&mut self, stage: &mut Stage, view: &FrameView, _: &Camera, _: f64) {
        let Self { town, ground, greenery, grass, now, .. } = self;
        town.see(&mut stage.scene, view, *now);
        let land = TownLand { city: &ground.city, town };
        greenery.step(stage, &GreenMoment { view, land: &land, now: *now, is_smooth: false });
        grass.step(&mut stage.scene, view, &TownLawns { town, ground });
    }
}

fn save(name: &str, picture: &Snapshot) {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let mut encoder = png::Encoder::new(std::fs::File::create(&path).unwrap(), picture.width, picture.height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.write_header().and_then(|mut writer| writer.write_image_data(&picture.bytes)).unwrap();
    println!("{}", path.display());
}

struct Studio3d {
    stage: Stage,
    post: PostPipeline,
    frame: Frame,
    quarter: Quarter,
}

impl Studio3d {
    fn open(place: [f64; 2]) -> Self {
        let shared = SharedUniforms::default();
        let renderer = pollster::block_on(Renderer::headless(WIDTH, HEIGHT, shared.all())).expect("видеокарта есть");
        let home = SettingsHome { is_mobile: false, has_full_effects: true, pixel_ratio: 1. };
        let graphics = Graphics::new(Device::default(), Care::new(0), GraphicsSettings::new(home, 2), 2);
        let mut stage = Stage::new(renderer, Scene::new(shared, graphics, None));
        let mut post = PostPipeline::new(&mut stage.scene.store, &stage.scene.shared.all().clone());
        let quarter = Quarter::new(&mut stage.scene, place);
        let mut frame = Frame::new(&mut stage);
        frame.resize(&mut stage, &mut post, f64::from(WIDTH), f64::from(HEIGHT));
        Self { stage, post, frame, quarter }
    }

    fn shoot(&mut self, name: &str, frames: usize) -> Snapshot {
        for _ in 0..frames {
            self.frame.draw(&mut self.stage, &mut self.post, &mut self.quarter, 1. / 60., || 0.);
            self.stage.renderer.wait_pipelines();
            self.stage.renderer.finish();
        }
        assert_eq!(self.stage.renderer.take_errors(), Vec::<String>::new());
        let picture = self.stage.renderer.read_frame().expect("рисуем без окна");
        save(name, &picture);
        picture
    }

    /// Ставит игрока туда, откуда предмет видно с `back` метров: между ними нет домов.
    fn face(&mut self, sky: TimeOfDay, kind: SpotKind, back: f64) {
        let spots = self.quarter.town.prop_tiles().into_iter().flat_map(|tile| &tile.spots).filter(|spot| spot.kind == kind);
        let turns = (0..8).map(|turn| f64::from(turn) * 0.785);
        let views = spots.flat_map(|spot| turns.clone().map(move |turn| (spot.at, spot.yaw + turn)));
        let is_open = |&([x, y], yaw): &([f64; 2], f64)| {
            let along = |step: i32| f64::from(step) * back / 8.0;
            (-2..=8).all(|step| {
                !self.quarter.ground.is_inside_building(x - shared::js::sin(yaw) * along(step), y - shared::js::cos(yaw) * along(step))
            })
        };
        let ([x, y], yaw) = { views }.find(is_open).unwrap_or_else(|| panic!("{kind:?} ниоткуда не видно"));
        println!("{kind:?} {x:.0} {y:.0}");
        self.quarter.look_at(sky, [x - shared::js::sin(yaw) * back, y - shared::js::cos(yaw) * back], yaw, 0.0);
    }
}

/// Сколько точек, у которых красный, зелёный и синий подходят под это условие.
fn count(picture: &Snapshot, is_wanted: impl Fn([u16; 3]) -> bool) -> usize {
    picture.bytes.as_chunks::<4>().0.iter().filter(|[red, green, blue, _]| is_wanted([red, green, blue].map(|&part| part.into()))).count()
}

#[test]
fn draw_real_streets_shows_trees_grass_props_and_cloth() {
    // Arrange
    let mut studio = Studio3d::open([760.0, 150.0]);

    // Act
    studio.face(TimeOfDay::Day, SpotKind::Laundry, 6.0);
    let laundry = studio.shoot("street-laundry.png", 60);
    studio.face(TimeOfDay::Day, SpotKind::Prop(PropKind::Table), 7.0);
    let table = studio.shoot("street-table.png", 60);
    studio.quarter.look_at(TimeOfDay::Day, [1101.7, -448.0], 0.23, 0.25);
    let banner = studio.shoot("street-banner.png", 60);
    studio.quarter.look_at(TimeOfDay::Day, [1010.0, 440.0], 0.3, 0.02);
    let summer = studio.shoot("street-garden.png", 60);
    studio.quarter.look_at(TimeOfDay::Winter, [1010.0, 440.0], 0.3, 0.02);
    let winter = studio.shoot("street-garden-winter.png", 60);

    // Assert
    let towel = count(&laundry, |[red, green, blue]| red > 110 && red * 10 > green * 13 && green * 10 > blue * 17);
    let umbrella = count(&table, |[red, green, blue]| red > 150 && red > green * 3 && red > blue * 3);
    let slogan = count(&banner, |[red, green, blue]| red > 200 && green > 160 && blue < 130);
    let [grass, snow] = [&summer, &winter].map(|picture| count(picture, |[red, green, blue]| green > red && green * 10 > blue * 13));
    println!("полотенце {towel}, зонт {umbrella}, растяжка {slogan}, зелень летом {grass}, зимой {snow}");
    assert!(towel > 2000 && umbrella > 2000 && slogan > 5000);
    assert!(grass > 300_000 && snow < 1000);
}
