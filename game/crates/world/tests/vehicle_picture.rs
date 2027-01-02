//! Рисует машины, трамваи и людей в салоне без окна настоящим кадром. Картинки ложатся в папку для проверок.
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;
use std::sync::{Arc, LazyLock};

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
use render::time_of_day::TimeOfDay;
use shared::city::City;
use shared::geometry::MeshBuilder;
use shared::math::{Mat4, Vec3};
use shared::random::SeededRandom;
use shared::traffic::TrafficSignals;
use world::physics::driving::{CabinPose, CarState, Crew, Occupant, WheelSpin};
use world::physics::standing::{StandingCar, StandingCars};
use world::traffic::cars::{CarTraffic, Viewer};
use world::traffic::close_cars::{CloseCarMeshes, CloseCars, CloseView, OwnBody};
use world::traffic::drawing::{ParkedTile, StreetState, VehicleDrawing, VehicleMeshes, VehicleScene, VehicleView, WaterLook};
use world::traffic::models::VehicleKind;
use world::traffic::ships::ShipTraffic;
use world::traffic::street::random_car_model;
use world::traffic::trams::TramRails;

const WIDTH: u32 = 1280;
const HEIGHT: u32 = 720;

static CITY: LazyLock<Arc<City>> = LazyLock::new(|| {
    let read = |name: &str| std::fs::read(format!("{}/../../../client/data/{name}", env!("CARGO_MANIFEST_DIR"))).unwrap();
    Arc::new(City::decode(&read("city.bin"), &read("roads/routes.json")).unwrap())
});

fn save(name: &str, picture: &Snapshot) {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let mut encoder = png::Encoder::new(std::fs::File::create(&path).unwrap(), picture.width, picture.height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.write_header().and_then(|mut writer| writer.write_image_data(&picture.bytes)).unwrap();
    println!("{}", path.display());
}

fn add_ground(scene: &mut Scene) {
    let mut builder = MeshBuilder::new();
    builder.at(0., 0., 0.);
    builder.block(0., -0.5, 0., 400., 0.5, 400., 1., [90., 90., 94.]);
    builder.block(0., 0., -200., 400., 60., 2., 0., [120., 130., 150.]);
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

/// Стоянка всех видов машин и суда позади неё, ближе всех машина игрока с пассажиром.
struct Parking {
    view: FrameView,
    drawing: VehicleDrawing,
    meshes: VehicleMeshes,
    close_cars: CloseCars,
    close_meshes: CloseCarMeshes,
    crew: Crew,
    car: CarState,
    traffic: CarTraffic,
    standing: StandingCars,
    ships: ShipTraffic,
    rails: TramRails,
}

impl Parking {
    fn new(stage: &mut Stage, view: FrameView, has_cars: bool) -> Self {
        add_ground(&mut stage.scene);
        let drawing = VehicleDrawing::new();
        let meshes = VehicleMeshes::new(&mut stage.scene, &drawing);
        let read = |name: &str| std::fs::read(format!("{}/../../../client/models/{name}.glb", env!("CARGO_MANIFEST_DIR"))).unwrap();
        let mut standing = StandingCars::default();
        for (i, &kind) in VehicleKind::ALL.iter().enumerate().filter(|_| has_cars) {
            let (row, column) = ((i / 9) as f64, (i % 9) as f64);
            let color_seed = (i as f64 * 0.37) % 1.0;
            standing.add(StandingCar {
                x: column * 4.5 - 18.0,
                y: 14.0 + row * 14.0,
                yaw: 2.6,
                kind: Some(kind),
                color_seed,
                lit: 1.0,
                ..StandingCar::default()
            });
        }
        let mut car = CarState::new();
        (car.x, car.y, car.ground, car.heading) = (-1.5, 7.0, 0.1, 2.3);
        let crew = Crew {
            me: 1,
            rows: if has_cars {
                vec![Occupant { id: 1, driver: 1, seat: 0, model: 1 }, Occupant { id: 2, driver: 1, seat: 1, model: 1 }]
            } else {
                vec![]
            },
            ..Crew::default()
        };
        Self {
            view,
            drawing,
            meshes,
            close_cars: CloseCars::default(),
            close_meshes: CloseCarMeshes::new(read).unwrap(),
            crew,
            car,
            traffic: CarTraffic::new(Arc::clone(&CITY), &TrafficSignals::new(&CITY), random_car_model),
            standing,
            ships: ShipTraffic::default(),
            rails: TramRails::new(&CITY),
        }
    }
}

impl FrameWorld for Parking {
    fn begin(&mut self, stage: &mut Stage, dt: f64) -> FrameView {
        self.view.clock += dt;
        let light = SkyLight { indirect: 1., shadow: 1., is_city_graphics: true, has_volume_clouds: false };
        light.show(&self.view.sky, WeatherKind::Clear, stage.scene.shared.all());
        self.view
    }

    fn draw_underground(&mut self, _: &mut Stage, _: &mut PostPipeline, _: f64) {}

    fn update(&mut self, stage: &mut Stage, view: &FrameView, _: &Camera, dt: f64) {
        let viewer = Viewer { x: view.x, y: view.y, ground: 0.0, yaw: view.yaw, eye_height: view.eye_height, is_walking: true };
        let look = VehicleView {
            dt,
            viewer,
            quality: 2,
            is_weak: false,
            screen_rows: Some(f64::from(HEIGHT)),
            is_winter: false,
            parked_version: 0.0,
        };
        let hero = self.drawing.draw(
            &look,
            VehicleScene {
                traffic: &self.traffic,
                traffic_lag: 0.0,
                street: StreetState::Open,
                player_car: None,
                standing_cars: &self.standing,
                parked: &mut std::iter::empty::<ParkedTile<'_>>(),
                trams: &mut [],
                ridden_tram: None,
                ships: &mut self.ships,
                water: WaterLook { level: 0.0, wave_height: &|_, _| 0.0 },
                rails: &self.rails,
                random: &mut SeededRandom::new(1),
            },
        );
        self.meshes.show(&mut stage.scene, &self.drawing, &look, hero);
        let spin = WheelSpin::default();
        let own = OwnBody::Driven { car: &self.car, spin, turn_signal: 0, time: view.clock };
        let close = CloseView {
            eye: [view.x, view.y],
            is_inside: false,
            model: 1,
            own: (!self.crew.rows.is_empty()).then_some(own),
            has_proxy: &|_| false,
        };
        self.crew.project(std::iter::empty::<(i32, CabinPose)>());
        let shown = self.close_cars.step(&self.crew, &close);
        self.close_meshes.show(&mut stage.scene, &shown);
    }
}

fn shoot(name: &str, time: TimeOfDay, has_cars: bool, is_mobile: bool) -> Snapshot {
    let sky = time.sky();
    let view = FrameView {
        mode: PlayerMode::Walk,
        x: 0.0,
        y: 0.0,
        yaw: 0.0,
        pitch: -0.12,
        eye_height: 4.0,
        camera_height: 4.0,
        sky,
        target_azimuth: sky.azimuth,
        is_veiled: true,
        ..FrameView::default()
    };
    let shared = SharedUniforms::default();
    let renderer = pollster::block_on(Renderer::headless(WIDTH, HEIGHT, shared.all())).expect("видеокарта есть");
    let home = SettingsHome { is_mobile, has_full_effects: true, pixel_ratio: 1. };
    let device = Device { is_mobile, ..Device::default() };
    let graphics = Graphics::new(device, Care::new(0), GraphicsSettings::new(home, 2), 2);
    let mut stage = Stage::new(renderer, Scene::new(shared, graphics, None));
    let mut post = PostPipeline::new(&mut stage.scene.store, &stage.scene.shared.all().clone());
    let mut world = Parking::new(&mut stage, view, has_cars);
    let mut frame = Frame::new(&mut stage);
    frame.resize(&mut stage, &mut post, f64::from(WIDTH), f64::from(HEIGHT));
    for _ in 0..60 {
        frame.draw(&mut stage, &mut post, &mut world, 1. / 60., || 0.);
        stage.renderer.wait_pipelines();
        stage.renderer.finish();
    }
    assert_eq!(stage.renderer.take_errors(), Vec::<String>::new());
    let picture = stage.renderer.read_frame().expect("рисуем без окна");
    save(name, &picture);
    picture
}

/// Доля точек, которые сильно отличаются, в процентах.
fn changed_share(one: &Snapshot, other: &Snapshot) -> f64 {
    let dots = one.bytes.as_chunks::<4>().0.iter().zip(other.bytes.as_chunks::<4>().0);
    let changed = dots.filter(|(a, b)| (0..3).any(|i| a[i].abs_diff(b[i]) > 24)).count();
    changed as f64 * 100. / (one.bytes.len() / 4) as f64
}

#[test]
fn draw_every_vehicle_by_day_and_night_covers_part_of_picture() {
    for (name, time, is_mobile) in [("day", TimeOfDay::Day, false), ("night", TimeOfDay::Night, false), ("phone", TimeOfDay::Day, true)] {
        // Act
        let empty = shoot(&format!("vehicles-{name}-empty.png"), time, false, is_mobile);
        let full = shoot(&format!("vehicles-{name}.png"), time, true, is_mobile);

        // Assert
        let share = changed_share(&empty, &full);
        assert!(share > 5. && share < 80., "{name}: машины заняли {share}%");
    }
}
