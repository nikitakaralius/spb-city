//! Рисует без окна поездку по настоящему городу: из салона днём, ночью и в дождь, снаружи на ходу и машину у обочины.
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
use play::car::{
    CarControls, CarSpot, CarStreet, CarTiles, Cockpit, CockpitMotion, CockpitWeather, Crash, DriverLook, MirrorCar, Obstacles, PlayerCar,
    Ride, RoadGrip, TurnSignal, WallClock,
};
use render::camera::Camera;
use render::camera_rig::CameraPose;
use render::device::Device;
use render::frame::{Frame, FrameWorld, OwnVehicle};
use render::frame_view::{FrameView, PlayerMode};
use render::post::PostPipeline;
use render::quality::{Care, Graphics};
use render::scene::Scene;
use render::settings::{GraphicsSettings, SettingsHome};
use render::shared_uniforms::SharedUniforms;
use render::sky::{SkyLight, WeatherKind, sky_under_weather};
use render::stage::Stage;
use render::tiles::TileLayer;
use render::time_of_day::TimeOfDay;
use shared::city::{TILE_SIZE, tile_index_at};
use shared::driving::drive::PedalKeys;
use shared::js::{cos, sin};
use shared::random::SeededRandom;
use shared::traffic::TrafficSignals;
use world::physics::driving::Crew;
use world::physics::ground::CityGround;
use world::physics::standing::{StandingCar, StandingCars};
use world::props::greenery::{GreenMoment, Greenery, TownLand};
use world::town::{BuiltTile, Site, TileBuilder, TileJob, Town};
use world::traffic::cars::{CarTraffic, Viewer};
use world::traffic::close_cars::{CloseCarMeshes, CloseCars, CloseView};
use world::traffic::drawing::{CarLook, ParkedTile, StreetState, VehicleDrawing, VehicleMeshes, VehicleScene, VehicleView, WaterLook};
use world::traffic::ships::ShipTraffic;
use world::traffic::street::{NearbyRoads, random_car_model};
use world::traffic::trams::TramRails;

const WIDTH: u32 = 1280;
const HEIGHT: u32 = 720;
const LEAF_ATLAS: u32 = 1024;
const DT: f64 = 1. / 60.;

static PLAN: LazyLock<Arc<CityPlan>> = LazyLock::new(|| Arc::new(plan_kit::open_plan()));

/// Строит плитки тут же и показывает их машине.
struct Mason {
    generator: CityGenerator,
    built: Vec<BuiltTile>,
    tiles: CarTiles,
}

impl TileBuilder for Mason {
    fn idle(&self) -> usize {
        1
    }

    fn start(&mut self, TileJob { layer, tile }: TileJob) {
        self.built.push(match layer {
            TileLayer::City => {
                let built = self.generator.building_tile(tile);
                self.tiles.add_buildings(&built);
                BuiltTile::City(Box::new(built))
            }
            TileLayer::Detail => {
                let built = self.generator.street_tile(tile);
                self.tiles.add_street(&built);
                BuiltTile::Street(Box::new(built))
            }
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

struct Trip {
    view: FrameView,
    sky: TimeOfDay,
    weather: WeatherKind,
    now: f64,
    ground: CityGround,
    town: Town,
    greenery: Greenery,
    tiles: CarTiles,
    obstacles: Obstacles,
    traffic: CarTraffic,
    standing: StandingCars,
    rails: TramRails,
    roads: NearbyRoads,
    car: PlayerCar,
    look: DriverLook,
    controls: CarControls,
    crash: Crash,
    cockpit: Cockpit,
    cockpit_motion: CockpitMotion,
    drawing: VehicleDrawing,
    meshes: VehicleMeshes,
    own_look: CarLook,
    close_cars: CloseCars,
    close_meshes: CloseCarMeshes,
    ships: ShipTraffic,
    random: SeededRandom,
}

impl Trip {
    fn new(scene: &mut Scene, [x, y]: [f64; 2]) -> Self {
        let city = Arc::new(PLAN.city.clone());
        let mut ground = CityGround::new(Arc::clone(&city));
        let studio = Studio::with_builtin_fonts();
        let mut greenery = Greenery::new(scene, false);
        greenery.set_leaves(scene, LEAF_ATLAS, build_foliage_atlas(&studio, LEAF_ATLAS));
        let generator = CityGenerator::new(PLAN.clone(), Studio::with_builtin_fonts());
        let mut mason = Mason { generator, built: Vec::new(), tiles: CarTiles::default() };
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
        let drawing = VehicleDrawing::new();
        let meshes = VehicleMeshes::new(scene, &drawing);
        let read = |name: &str| std::fs::read(format!("{}/../../../client/models/{name}.glb", env!("CARGO_MANIFEST_DIR"))).unwrap();
        Self {
            view: FrameView::default(),
            sky: TimeOfDay::Day,
            weather: WeatherKind::Clear,
            now: 0.0,
            ground,
            town,
            greenery,
            tiles: mason.tiles,
            obstacles: Obstacles::default(),
            traffic: CarTraffic::new(Arc::clone(&city), &TrafficSignals::new(&city), random_car_model),
            standing: StandingCars::default(),
            rails: TramRails::new(&city),
            roads: NearbyRoads::default(),
            car: PlayerCar::default(),
            look: DriverLook::default(),
            controls: CarControls::default(),
            crash: Crash::default(),
            cockpit: Cockpit::new(scene, &studio, WallClock { hours: 10, minutes: 9 }),
            cockpit_motion: CockpitMotion::default(),
            drawing,
            meshes,
            own_look: CarLook::default(),
            close_cars: CloseCars::default(),
            close_meshes: CloseCarMeshes::new(read).unwrap(),
            ships: ShipTraffic::default(),
            random: SeededRandom::new(7),
        }
    }

    /// Машина, улица вокруг неё и всё остальное по отдельности: машина ходит по улице.
    fn on_street<T>(
        &mut self,
        act: impl FnOnce(&mut PlayerCar, &mut CarStreet<'_>, &mut DriverLook, &mut Crash, &mut SeededRandom) -> T,
    ) -> T {
        let near = self.ground.roads_near(self.view.x, self.view.y, 1);
        self.roads.update(&self.ground.city, &near);
        let mut street = CarStreet {
            ground: &self.ground,
            tiles: &mut self.tiles,
            obstacles: &mut self.obstacles,
            traffic: &mut self.traffic,
            standing: &mut self.standing,
            trams: &[],
            rails: &self.rails,
            roads: &self.roads,
            scenery: None,
            is_winter: false,
            own_parked: None,
            blows: None,
        };
        act(&mut self.car, &mut street, &mut self.look, &mut self.crash, &mut self.random)
    }

    fn sit(&mut self, spot: CarSpot) {
        (self.view.x, self.view.y) = (spot.x, spot.y);
        self.car.take_wheel(&mut self.standing, spot, &mut self.look);
    }

    fn drive(&mut self, dt: f64) {
        let (controls, time) = (self.controls, self.now / 1000.0);
        self.on_street(|car, street, look, crash, random| {
            let mut ride = Ride { crash, people: None, road: RoadGrip { wet: 0.0, winter: 0.0 }, time, random };
            car.step(street, look, controls, &mut ride, dt);
        });
    }

    fn is_inside(&self) -> bool {
        self.car.own.is_driving && self.car.car.camera.is_inside()
    }

    fn draw_vehicles(&mut self, stage: &mut Stage, view: &FrameView, dt: f64) {
        self.car.dress_parked(&mut self.standing);
        let viewer = Viewer { x: view.x, y: view.y, ground: 0.0, yaw: view.yaw, eye_height: view.eye_height, is_walking: false };
        let look = VehicleView {
            dt,
            viewer,
            quality: 2,
            is_weak: false,
            screen_rows: Some(f64::from(HEIGHT)),
            is_winter: false,
            parked_version: self.town.version() as f64 + f64::from(self.crash.version()) / 4096.0,
        };
        let hero = self.drawing.draw(
            &look,
            VehicleScene {
                traffic: &self.traffic,
                traffic_lag: 0.0,
                street: StreetState::Open,
                player_car: self.car.drawing(&mut self.own_look),
                standing_cars: &self.standing,
                parked: &mut self.tiles.drawn_parked().map(|ParkedTile { origin, cars }| ParkedTile { origin, cars }),
                trams: &mut [],
                ridden_tram: None,
                ships: &mut self.ships,
                water: WaterLook { level: 0.0, wave_height: &|_, _| 0.0 },
                rails: &self.rails,
                random: &mut self.random,
            },
        );
        self.meshes.show(&mut stage.scene, &self.drawing, &look, hero);
        let close = CloseView {
            eye: [view.x, view.y],
            is_inside: self.is_inside(),
            model: self.car.car.garage.model(),
            own: self.car.own_body(&self.standing, view.clock),
            has_proxy: &|_| false,
        };
        let shown = self.close_cars.step(&Crew::default(), &close);
        self.close_meshes.show(&mut stage.scene, &shown);
    }

    fn draw_cockpit(&mut self, stage: &mut Stage, view: &FrameView, camera: &Camera, dt: f64) {
        if !self.is_inside() {
            self.cockpit.hide(&mut stage.scene);
            return;
        }
        let pouring = if self.weather.is_rainy() { 1.0 } else { 0.0 };
        let weather = CockpitWeather { pouring, snowfall: 0.0, night: view.sky.night, time: view.clock };
        let behind = self.standing.iter().map(|(_, car)| MirrorCar { x: car.x, y: car.y, color_seed: car.color_seed, is_bus: false });
        let body = self.car.body_matrix();
        let (pose, _) = self.cockpit_motion.step((&self.car.state, self.car.turn_signal), (&body, camera.position), &weather, behind, dt);
        self.cockpit.show(&mut stage.scene, &pose);
    }
}

impl FrameWorld for Trip {
    fn begin(&mut self, stage: &mut Stage, dt: f64) -> FrameView {
        self.now += dt * 1000.0;
        let sky = sky_under_weather(self.sky.sky(), self.weather, false);
        if self.car.own.is_driving {
            self.drive(dt);
            let state = &self.car.state;
            self.view = FrameView {
                mode: PlayerMode::Car,
                x: state.x,
                y: state.y,
                yaw: self.look.yaw,
                pitch: self.look.pitch,
                ground: state.ground,
                eye_height: self.car.eye.y,
                camera_height: self.car.eye.y,
                car: [state.x, state.y],
                car_speed: state.speed,
                car_turn: state.heading,
                ..self.view
            };
        }
        self.view = FrameView { sky, target_azimuth: sky.azimuth, is_veiled: true, clock: self.view.clock + dt, ..self.view };
        let light = SkyLight { indirect: 1., shadow: 1., is_city_graphics: true, has_volume_clouds: false };
        light.show(&self.view.sky, self.weather, stage.scene.shared.all());
        self.view
    }

    fn draw_underground(&mut self, _: &mut Stage, _: &mut PostPipeline, _: f64) {}

    fn place_camera(&mut self, pose: &mut CameraPose, dt: f64) {
        if !self.car.own.is_driving {
            return;
        }
        let Self { car, look, ground, .. } = self;
        let (place, [pitch, roll]) = car.aim_camera(*look, dt, |x, y| ground.is_inside_building(x, y));
        pose.position = place;
        pose.pitch += pitch;
        pose.roll += roll;
        pose.near = Some(0.12);
    }

    fn update(&mut self, stage: &mut Stage, view: &FrameView, camera: &Camera, dt: f64) {
        self.town.see(&mut stage.scene, view, self.now);
        let land = TownLand { city: &self.ground.city, town: &self.town };
        self.greenery.step(stage, &GreenMoment { view, land: &land, now: self.now, is_smooth: false });
        self.draw_vehicles(stage, view, dt);
        self.draw_cockpit(stage, view, camera, dt);
    }

    fn before_main(&mut self, stage: &mut Stage) {
        self.cockpit.aim(&stage.scene);
    }

    fn own_vehicle(&self) -> Option<OwnVehicle> {
        self.car.own.is_driving.then(|| self.car.own_motion())
    }
}

fn save(name: &str, picture: &Snapshot) {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let mut encoder = png::Encoder::new(std::fs::File::create(&path).unwrap(), picture.width, picture.height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.write_header().and_then(|mut writer| writer.write_image_data(&picture.bytes)).unwrap();
    println!("{}", path.display());
}

struct Cinema {
    stage: Stage,
    post: PostPipeline,
    frame: Frame,
    trip: Trip,
}

impl Cinema {
    fn open(place: [f64; 2]) -> Self {
        let shared = SharedUniforms::default();
        let renderer = pollster::block_on(Renderer::headless(WIDTH, HEIGHT, shared.all())).expect("видеокарта есть");
        let home = SettingsHome { is_mobile: false, has_full_effects: true, pixel_ratio: 1. };
        let graphics = Graphics::new(Device::default(), Care::new(0), GraphicsSettings::new(home, 2), 2);
        let mut stage = Stage::new(renderer, Scene::new(shared, graphics, None));
        let mut post = PostPipeline::new(&mut stage.scene.store, &stage.scene.shared.all().clone());
        let trip = Trip::new(&mut stage.scene, place);
        let mut frame = Frame::new(&mut stage);
        frame.resize(&mut stage, &mut post, f64::from(WIDTH), f64::from(HEIGHT));
        Self { stage, post, frame, trip }
    }

    fn shoot(&mut self, name: &str, frames: usize) -> Snapshot {
        for _ in 0..frames {
            self.frame.draw(&mut self.stage, &mut self.post, &mut self.trip, DT, || 0.);
            self.stage.renderer.wait_pipelines();
            self.stage.renderer.finish();
        }
        assert_eq!(self.stage.renderer.take_errors(), Vec::<String>::new());
        let picture = self.stage.renderer.read_frame().expect("рисуем без окна");
        save(name, &picture);
        picture
    }
}

/// Доля точек нижней половины кадра, которые у картинок заметно разные.
fn changed_below(one: &Snapshot, other: &Snapshot) -> f64 {
    let half = one.bytes.len() / 2;
    let (one, other) = (one.bytes[half..].as_chunks::<4>().0, other.bytes[half..].as_chunks::<4>().0);
    let is_changed = |(a, b): &(&[u8; 4], &[u8; 4])| (0..3).any(|channel| a[channel].abs_diff(b[channel]) > 24);
    one.iter().zip(other).filter(is_changed).count() as f64 / one.len() as f64
}

#[test]
fn draw_ride_through_real_city_shows_cockpit_and_car_body() {
    // Arrange
    let (x, y, heading) = (201.375, -311.5, -1.773_840_785_854_106_5);
    let mut cinema = Cinema::open([x, y]);
    let spot = CarSpot { x, y, heading, ground: 0.15 };
    let behind =
        StandingCar { x: x - sin(heading) * 16.0, y: y - cos(heading) * 16.0, yaw: heading, color_seed: 0.2, ..StandingCar::default() };
    cinema.trip.standing.add(behind);

    cinema.trip.car.is_ready = true;

    // Act
    cinema.trip.sit(spot);
    cinema.trip.controls = CarControls { gas: 0.0, handbrake: true, ..CarControls::default() };
    let day = cinema.shoot("car-cockpit-day.png", 60);
    cinema.trip.look.pitch = 0.9;
    let roof = cinema.shoot("car-cockpit-roof.png", 30);
    cinema.trip.look.pitch = -0.09;
    (cinema.trip.sky, cinema.trip.car.turn_signal) = (TimeOfDay::Night, TurnSignal::Left);
    let night = cinema.shoot("car-cockpit-night.png", 60);
    (cinema.trip.sky, cinema.trip.weather) = (TimeOfDay::Day, WeatherKind::Rain);
    cinema.shoot("car-cockpit-rain.png", 90);
    cinema.trip.weather = WeatherKind::Clear;
    cinema.trip.car.car.camera.next_view();
    cinema.trip.controls = CarControls { gas: 1.0, steering: 0.0, keys: PedalKeys::default(), handbrake: false, clutch: false };
    let before = cinema.trip.car.distance;
    let outside = cinema.shoot("car-outside.png", 150);
    let driven = cinema.trip.car.distance - before;
    cinema.trip.controls = CarControls { gas: 0.0, handbrake: true, ..CarControls::default() };
    let crew = Crew::default();
    let [exit_x, exit_y, ground] = cinema.trip.on_street(|car, street, _, _, _| {
        let place = car.exit_spot(street, &crew, None);
        car.leave(street.standing);
        place
    });
    let parked = *cinema.trip.standing.get(cinema.trip.car.own.parked.unwrap()).unwrap();
    let yaw = shared::js::atan2(parked.x - exit_x, parked.y - exit_y);
    let (back_x, back_y) = (exit_x - sin(yaw) * 3.0, exit_y - cos(yaw) * 3.0);
    cinema.trip.view = FrameView {
        mode: PlayerMode::Walk,
        x: back_x,
        y: back_y,
        yaw,
        pitch: -0.1,
        ground,
        eye_height: ground + 1.72,
        camera_height: ground + 1.72,
        ..cinema.trip.view
    };
    let parked = cinema.shoot("car-parked.png", 60);

    // Assert
    let changes = [&roof, &night, &outside, &parked].map(|picture| changed_below(&day, picture));
    println!("проехали {driven:.1} м, отличия {changes:.2?}");
    assert!(driven > 8.0);
    assert!(changes.iter().all(|&share| share > 0.2));
}
