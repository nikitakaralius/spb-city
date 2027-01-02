use crate::part::{Part, Setup};
use crate::world::World;
use render::camera::Camera;
use render::frame::MovingVehicle;
use render::frame_view::FrameView;
use render::post::VehicleTrack;
use render::stage::Stage;
use shared::motion::PlayerMode;
use shared::traffic::TrafficSignals;
use std::sync::Arc;
use world::physics::loose::StreetCar;
use world::physics::standing::StandingCars;
use world::traffic::cars::{CarTraffic, Viewer};
use world::traffic::drawing::{ParkedTile, StreetState, VehicleDrawing, VehicleMeshes, VehicleScene, VehicleView, WaterLook};
use world::traffic::ships::ShipTraffic;
use world::traffic::street::{NearbyRoads, random_car_model};
use world::traffic::trams::{StreetTram, TramRails};

/// Наводнение началось, и улицы под водой: рисуются одни суда.
const FLOODED: f64 = 0.0;
const UNDER_WATER: f64 = 1.7;

/// Поток машин, трамваи, суда и светофоры.
pub struct Streets {
    pub traffic: CarTraffic,
    /// стоящие и битые машины, среди них машина игрока
    pub standing: StandingCars,
    pub trams: Vec<StreetTram>,
    pub ships: ShipTraffic,
    pub rails: TramRails,
    /// дороги вокруг игрока, где ездят машины
    pub roads: NearbyRoads,
    drawing: VehicleDrawing,
    meshes: VehicleMeshes,
}

impl Streets {
    pub fn new(setup: &mut Setup) -> Self {
        let drawing = VehicleDrawing::new();
        Self {
            traffic: CarTraffic::new(Arc::clone(setup.city), &TrafficSignals::new(setup.city), random_car_model),
            standing: StandingCars::default(),
            trams: vec![],
            ships: ShipTraffic::default(),
            rails: TramRails::new(setup.city),
            roads: NearbyRoads::default(),
            meshes: VehicleMeshes::new(&mut setup.stage.scene, &drawing),
            drawing,
        }
    }

    /// Перебирает едущие машины и вагоны для сглаживания.
    pub fn visit_vehicles(&mut self, _visit: &mut dyn FnMut(&mut VehicleTrack, &MovingVehicle)) {}
}

fn street_state(water: f64) -> StreetState {
    if water > UNDER_WATER {
        StreetState::UnderWater
    } else if water > FLOODED {
        StreetState::Flooded
    } else {
        StreetState::Open
    }
}

impl Part for Streets {
    fn stream(world: &mut World, _: &mut Stage, _: f64) {
        let World { streets, ground, player, city, .. } = world;
        streets.roads.update(city, &ground.roads_near(player.x, player.y, 1));
    }

    fn live(world: &mut World, _: &mut Stage, _: f64) {
        let standing = world.streets.standing.iter().filter(|(_, car)| car.is_shown);
        let touchable = standing.map(|(_, car)| StreetCar {
            x: car.x,
            y: car.y,
            yaw: car.yaw,
            speed: 0.,
            height: car.z,
            is_bus: false,
            has_alarm: car.lit == 0.,
        });
        world.props.passing.standing_cars = touchable.collect();
    }

    fn show(world: &mut World, stage: &mut Stage, view: &FrameView, _: &Camera, dt: f64) {
        let World { streets, car, town, outdoors, random, player, window, .. } = world;
        let water = outdoors.flood.water_level();
        let look = VehicleView {
            dt,
            viewer: Viewer {
                x: view.x,
                y: view.y,
                ground: view.ground,
                yaw: view.yaw,
                eye_height: view.eye_height,
                is_walking: player.mode == PlayerMode::Walk,
            },
            quality: stage.scene.graphics.level(),
            is_weak: stage.scene.graphics.care.is_weak,
            screen_rows: Some(window.height * window.pixel_ratio),
            is_winter: view.sky.winter > 0.5,
            parked_version: town.around.version() as f64 + f64::from(car.crash.version()) / 4096.,
        };
        let sea = &outdoors.drawing.sea;
        let Streets { traffic, standing, trams, ships, rails, drawing, meshes, .. } = streets;
        let (player_car, parked) = car.in_traffic();
        let hero = drawing.draw(
            &look,
            VehicleScene {
                traffic,
                traffic_lag: 0.,
                street: street_state(water),
                player_car,
                standing_cars: standing,
                parked: &mut parked.map(|ParkedTile { origin, cars }| ParkedTile { origin, cars }),
                trams,
                ridden_tram: player.body.tram.tram(),
                ships,
                water: WaterLook { level: water, wave_height: &|x, y| sea.height(x, y) },
                rails,
                random,
            },
        );
        meshes.show(&mut stage.scene, drawing, &look, hero);
    }
}
