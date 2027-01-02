//! Двери и салон трамвая, чайки: мелочь вокруг транспорта.

use super::TOO_HIGH;
use crate::world::World;
use render::instances::DynamicInstances;
use render::scene::Scene;
use render::stage::Stage;
use shared::js::{cos, sin};
use shared::math::{Vec3, Vec4};
use shared::motion::PlayerMode;
use std::f64::consts::PI;
use world::people::tram_passengers::{PassengerTram, tram_door_leaf, tram_door_leaves};
use world::physics::surroundings::Gulls;
use world::traffic::drawing::{COPY_SIZE, VehicleCopies};
use world::traffic::models::{build_gull, build_tram_salon};
use world::traffic::trams::StreetTram;

const DOOR_LEAVES: usize = 64;
const GULLS: usize = 12;

pub struct Extras {
    doors: VehicleCopies,
    salon: DynamicInstances,
    gulls: Gulls,
    gull_copies: DynamicInstances,
}

impl Extras {
    pub fn new(scene: &mut Scene) -> Self {
        let salon = DynamicInstances::of_prop(scene, &build_tram_salon(), 1);
        salon.set_count(scene, 1);
        scene.meshes[salon.mesh].is_on = false;
        Self {
            doors: VehicleCopies::new(scene, &tram_door_leaf(), DOOR_LEAVES),
            salon,
            gulls: Gulls::default(),
            gull_copies: DynamicInstances::of_prop(scene, &build_gull(), GULLS),
        }
    }
}

/// Трамвай глазами дверей.
pub fn with_doors(tram: &StreetTram) -> Option<PassengerTram> {
    let place = tram.place?;
    Some(PassengerTram {
        number: tram.id.into(),
        x: place.x,
        y: place.y,
        z: tram.height.unwrap_or(0.),
        speed: tram.speed,
        wait: tram.wait,
        distance: place.distance,
        sections: Some(place.sections.map(|section| [section.x, section.y, section.yaw])),
        path_distance: tram.path_distance,
        stop_distance: tram.stop_distance,
        stop_side_distance: tram.stop_side_distance.unwrap_or(0.),
        color_seed: tram.color_seed,
        door_openness: tram.door_openness,
        ..PassengerTram::default()
    })
}

fn show_doors(world: &World, scene: &mut Scene) {
    let (streets, origin) = (&world.streets, [world.player.x, world.player.y]);
    let trams: Vec<_> = streets.trams.trams.iter().filter_map(with_doors).collect();
    let mut copies = Vec::with_capacity(DOOR_LEAVES * COPY_SIZE);
    for leaf in tram_door_leaves(&trams).into_iter().take(DOOR_LEAVES) {
        let [x, y, height] = leaf.place;
        let place = [x - origin[0], height, -(y - origin[1]), PI - leaf.yaw];
        copies.extend(place.into_iter().chain([1., 1., 1., leaf.color_seed, 0., 0., 0., 1.]).map(|number| number as f32));
    }
    streets.extras.doors.show(scene, origin, &copies, 0);
}

fn show_salon(world: &World, scene: &mut Scene) {
    let salon = &world.streets.extras.salon;
    let seen = world.player.body.tram.salon().filter(|_| world.player.mode == PlayerMode::Tram);
    scene.meshes[salon.mesh].is_on = seen.is_some();
    let Some(seat) = seen else {
        scene.shared.cabin.set(Vec4::ZERO);
        return;
    };
    salon.places.write(0, &[0., (seat.height + 0.06) as f32, 0., (PI - seat.yaw) as f32]);
    salon.params.write(0, &[1f32, 1., 1., 0.5]);
    salon.origin.set(Vec3::new(seat.x, 0., -seat.y));
    scene.shared.cabin.set(Vec4::new(seat.x, -seat.y, sin(seat.yaw), -cos(seat.yaw)));
}

fn show_gulls(world: &World, scene: &mut Scene) {
    let Extras { gulls, gull_copies, .. } = &world.streets.extras;
    let origin = [world.player.x, world.player.y];
    let birds = gulls.instances(origin, world.moment.now);
    for (index, bird) in birds.iter().enumerate() {
        let (place, param) = bird.split_at(4);
        gull_copies.places.write(index * 4, place);
        gull_copies.params.write(index * 4, param);
    }
    gull_copies.set_count(scene, birds.len());
    gull_copies.origin.set(Vec3::new(origin[0], 0., -origin[1]));
}

/// Кружит чаек над водой вокруг игрока. water: сколько её слышно, от 0 до 1.
pub fn step_gulls(world: &mut World, dt: f64, water: f64) {
    let World { streets, player, outdoors, random, .. } = world;
    streets.extras.gulls.step(dt, [player.x, player.y], water, outdoors.day.sky().winter > 0.5, random);
}

pub fn show(world: &World, stage: &mut Stage) {
    let Extras { doors, gull_copies, .. } = &world.streets.extras;
    let is_near = world.player.eye_height < TOO_HIGH && world.player.mode != PlayerMode::Intro;
    show_salon(world, &mut stage.scene);
    if is_near {
        show_doors(world, &mut stage.scene);
        show_gulls(world, &mut stage.scene);
    } else {
        stage.scene.meshes[doors.mesh].is_on = false;
    }
    stage.scene.meshes[gull_copies.mesh].is_on = is_near;
}
