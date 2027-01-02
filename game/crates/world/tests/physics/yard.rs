//! Двор из `client/tests/support/physics-yard.ts`: пол с поребриком, две стены, парапет и, если нужно, вода.

use serde_json::{Value, json};
use shared::js;
use shared::math::Vec3;
use world::physics::loose::{MANNEQUIN_PLACES, Thing, body_type};
use world::physics::rigid::{
    Environment, Impact, Joint, KinematicPerson, KinematicVehicle, Now, Parapet, PhysicsWorld, RigidBody, Sidewalk, Surroundings,
};

use crate::golden::matches_golden;

struct City {
    water: Option<f64>,
    events: Vec<Value>,
}

impl Environment for City {
    fn survey(&mut self, body: &mut RigidBody) -> bool {
        let is_dry = self.water.is_none();
        body.around = Surroundings {
            walls: vec![[-6.0, -5.0, 6.0, -5.0], [6.0, -5.0, 6.0, 5.0]],
            parapets: vec![Parapet { from: [-6.0, 4.0], to: [6.0, 4.0], thickness: 0.4, top: 0.9 }],
            ground: if is_dry { 0.0 } else { -9.0 },
            sidewalk: is_dry.then_some(Sidewalk { normal: [1.0, 0.0], offset: 2.0, height: 0.15 }),
            is_over_water: !is_dry,
        };
        true
    }

    fn water_height(&self, x: f64, z: f64) -> f64 {
        self.water.unwrap() + js::sin(x * 0.7 + z * 0.4) * 0.1
    }

    fn flow(&self, x: f64, z: f64) -> [f64; 2] {
        [0.5 + z * 0.02, -0.3 + x * 0.02]
    }

    fn is_water(&self, x: f64, _z: f64) -> bool {
        x < 3.0
    }

    fn splash(&mut self, _now: Now, index: usize, _body: &mut RigidBody, surface: f64, speed: f64) {
        self.events.push(json!(["splash", index, surface, speed]));
    }

    fn hit(&mut self, _now: Now, _body: &mut RigidBody, impact: Impact) {
        let Impact { body, other, at, normal, speed } = impact;
        let other = other.map_or(-1, |other| other as i64);
        self.events.push(json!(["hit", body, other, at.x, at.y, at.z, normal.x, normal.y, normal.z, speed]));
    }

    fn touch(&mut self, _now: Now, index: usize, _body: &mut RigidBody, speed: f64) {
        self.events.push(json!(["touch", index, speed]));
    }
}

fn state_of(body: &RigidBody) -> Value {
    let RigidBody { place, velocity, spin, previous, .. } = body;
    let mut state = vec![json!(body.is_present), json!(body.is_awake)];
    let numbers = [&place.to_array()[..], &body.turn, &velocity.to_array(), &spin.to_array(), &[body.still_time, body.age]].concat();
    state.extend(numbers.into_iter().chain(previous.place.to_array()).map(Value::from));
    state.into()
}

struct Yard {
    world: PhysicsWorld,
    city: City,
}

impl Yard {
    fn new(water: Option<f64>) -> Self {
        Self { world: PhysicsWorld::new(), city: City { water, events: Vec::new() } }
    }

    fn put(&mut self, thing: Thing, [x, y, z]: [f64; 3], [heading, pitch, roll]: [f64; 3]) -> usize {
        let index = self.world.add(body_type(thing));
        let body = &mut self.world.bodies[index];
        body.face(heading, pitch, roll).put(x, y, z);
        body.is_present = true;
        body.wake();
        index
    }

    /// Бросает во двор по одному предмету каждого вида, стопку коробок и шары.
    fn scatter(&mut self) {
        use Thing::*;
        for (index, thing) in [Urn, Scooter, Cone, Chair, Table, Bottle, Pin, Litter, Clod, Bag].into_iter().enumerate() {
            let i = index as f64;
            let place = [-4.0 + i * 0.9, 1.2 + (index % 3) as f64 * 0.7, -4.2 + (index % 4) as f64 * 2.4];
            let body = self.put(thing, place, [i * 0.7, i * 0.4, i * 0.3]);
            let body = &mut self.world.bodies[body];
            body.velocity.x = 5.0 - i * 1.1;
            body.velocity.z = if index % 2 == 1 { 6.0 } else { -6.0 };
            body.spin.y = i;
        }
        for i in [0.0, 1.0, 2.0, 3.0] {
            self.put(Cardboard, [0.02 * i, 0.25 + i * 0.45, 0.01 * i], [i * 0.1, 0.0, 0.0]);
        }
        for (thing, place, speed) in [
            (Ball, [-3.0, 0.6, 1.0], 9.0),
            (Ball, [3.0, 0.6, 1.05], -9.0),
            (BowlingBall, [-5.0, 0.4, 0.0], 11.0),
            (SnowmanHead, [1.0, 3.0, 3.9], 0.0),
        ] {
            let body = self.put(thing, place, [0.0; 3]);
            self.world.bodies[body].velocity.x = speed;
        }
    }

    fn run(&mut self, steps: usize, max_awake: usize, every: usize, mut before: impl FnMut(&mut PhysicsWorld)) -> Value {
        let mut samples = Vec::new();
        for step in 1..=steps {
            before(&mut self.world);
            self.world.step(max_awake, &mut self.city);
            if step % every == 0 {
                let bodies: Vec<Value> = self.world.bodies.iter().map(state_of).collect();
                let (contacts, awake) = (self.world.contact_count(), self.world.awake_count());
                samples.push(json!({ "step": step, "contacts": contacts, "awake": awake, "bodies": bodies }));
            }
        }
        let joints: Vec<bool> = self.world.joints.iter().map(|joint| joint.is_on).collect();
        json!({ "time": self.world.time(), "samples": samples, "joints": joints, "events": self.city.events })
    }
}

#[test]
fn step_bodies_thrown_into_yard_match_golden() {
    // Arrange
    let mut yard = Yard::new(None);
    yard.scatter();

    // Act
    let flight = yard.run(480, 120, 40, |_| {});

    // Assert
    matches_golden("engine/physics-tumble", &flight);
}

#[test]
fn step_more_awake_than_allowed_match_golden() {
    // Arrange
    let mut yard = Yard::new(None);
    yard.scatter();

    // Act
    let flight = yard.run(300, 3, 60, |_| {});

    // Assert
    matches_golden("engine/physics-crowded", &flight);
}

#[test]
fn step_car_and_people_move_through_bodies_match_golden() {
    // Arrange
    let mut yard = Yard::new(None);
    yard.scatter();
    let car = KinematicVehicle {
        x: -9.0,
        y: 0.0,
        z: 1.0,
        sin: 1.0,
        cos: 0.0,
        half_length: 2.2,
        half_width: 0.92,
        body_height: 0.86,
        cabin_height: 1.44,
        cabin_rear: -1.6,
        cabin_front: 0.7,
        reach_sq: 13.56,
        velocity: [3.0, 0.0],
        is_big: false,
        has_alarm: false,
    };
    let bus = KinematicVehicle {
        x: 0.0,
        z: 12.0,
        sin: 0.0,
        cos: 1.0,
        half_length: 5.9,
        half_width: 1.28,
        body_height: 3.0,
        cabin_height: 3.0,
        reach_sq: 52.4,
        velocity: [0.0, -2.0],
        is_big: true,
        ..car
    };
    yard.world.vehicles = vec![car, bus];
    yard.world.people = vec![
        KinematicPerson { x: 4.0, y: 0.0, z: 3.0, height: 1.75, radius: 0.34, velocity: [-2.0, -0.5], is_player: true },
        KinematicPerson { x: -2.0, y: 0.1, z: -4.0, height: 1.7, radius: 0.22, velocity: [0.2, 1.4], is_player: false },
    ];

    // Act
    let flight = yard.run(300, 120, 40, |world| {
        for vehicle in &mut world.vehicles {
            vehicle.x += vehicle.velocity[0] / 60.0;
            vehicle.z += vehicle.velocity[1] / 60.0;
        }
        for person in &mut world.people {
            person.x += person.velocity[0] / 60.0;
            person.z += person.velocity[1] / 60.0;
        }
        world.bodies.iter_mut().for_each(RigidBody::wake);
    });

    // Assert
    matches_golden("engine/physics-traffic", &flight);
}

#[test]
fn step_bodies_fall_into_water_match_golden() {
    // Arrange
    let mut yard = Yard::new(Some(0.0));
    yard.scatter();

    // Act
    let flight = yard.run(360, 120, 40, |_| {});

    // Assert
    matches_golden("engine/physics-water", &flight);
}

#[test]
fn step_mannequin_falls_and_rope_breaks_match_golden() {
    // Arrange
    let mut yard = Yard::new(None);
    let shown = [0, 1, 2, 3, 7, 8];
    for part in shown {
        let [x, y, z] = MANNEQUIN_PLACES[part];
        let body = yard.put(Thing::Mannequin(part), [x, y + 0.4, z], [0.0; 3]);
        yard.world.bodies[body].collision_group = 1;
    }
    for (a, b, place, limit) in [
        (1, 0, [0.0, 1.05, 0.0], 0.45),
        (2, 1, [0.0, 1.56, 0.0], 0.55),
        (3, 1, [0.2, 1.46, 0.0], -0.9),
        (7, 0, [0.09, 0.89, 0.0], -0.25),
        (8, 7, [0.09, 0.465, 0.0], -0.55),
    ] {
        let body_of = |part| shown.iter().position(|&shown| shown == part).unwrap();
        let anchor = |part: usize| Vec3::from_slice(&place) - Vec3::from_slice(&MANNEQUIN_PLACES[part]);
        yard.world.joints.push(Joint {
            a: body_of(a),
            b: body_of(b),
            anchor_a: anchor(a),
            anchor_b: anchor(b),
            min_alignment: Some(limit),
            break_distance: None,
            is_on: true,
        });
    }
    yard.world.bodies[1].velocity = Vec3::new(4.0, 0.0, -3.0);
    let ends = [yard.put(Thing::Ball, [-3.0, 2.0, -2.0], [0.0; 3]), yard.put(Thing::Cardboard, [-3.0, 1.6, -2.0], [0.0; 3])];
    yard.world.joints.push(Joint {
        a: ends[0],
        b: ends[1],
        anchor_a: Vec3::ZERO,
        anchor_b: Vec3::ZERO,
        min_alignment: None,
        break_distance: Some(0.3),
        is_on: true,
    });
    yard.world.bodies[ends[0]].velocity.x = -14.0;
    yard.world.bodies[ends[1]].velocity.x = 14.0;

    // Act
    let flight = yard.run(360, 120, 40, |_| {});

    // Assert
    assert!(!yard.world.joints.last().unwrap().is_on);
    matches_golden("engine/physics-joints", &flight);
}
