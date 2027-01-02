//! Мир твёрдых тел: касания, соединения, сон и плавучесть. Города не знает, спрашивает через [`Environment`].

mod body;
mod contact;
mod motion;
mod solve;
mod stage;

use std::sync::Arc;

use shared::math::Vec3;

pub use body::{BodyBox, BodyPose, BodySpec, BodyType, Knock, Parapet, Ring, RigidBody, Sidewalk, Surroundings, TouchPoint, Wall, rotation_of};
pub use solve::Joint;

use contact::Contact;
use stage::Stage;

/// Подшаг, секунды. В шаге их два.
const TIME_STEP: f64 = 0.008333333333333333;
const GRAVITY: f64 = 9.81;

/// Машина или трамвай: толкает предметы, сама не сдвигается.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KinematicVehicle {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub sin: f64,
    pub cos: f64,
    pub half_length: f64,
    pub half_width: f64,
    pub body_height: f64,
    pub cabin_height: f64,
    pub cabin_rear: f64,
    pub cabin_front: f64,
    pub reach_sq: f64,
    /// по x и z
    pub velocity: [f64; 2],
    /// автобус или вагон
    pub is_big: bool,
    /// запищит, если в неё что-то прилетит
    pub has_alarm: bool,
}

/// Игрок или прохожий для физики предметов.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KinematicPerson {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub height: f64,
    pub radius: f64,
    /// по x и z
    pub velocity: [f64; 2],
    pub is_player: bool,
}

/// Удар тела о что-нибудь.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Impact {
    pub body: usize,
    pub other: Option<usize>,
    pub at: Vec3,
    pub normal: Vec3,
    pub speed: f64,
}

/// Что сейчас в мире, кроме самих тел.
#[derive(Clone, Copy, Debug)]
pub struct Now<'a> {
    pub time: f64,
    pub vehicles: &'a [KinematicVehicle],
    pub people: &'a [KinematicPerson],
}

/// Что мир тел спрашивает у города и о чём ему сообщает.
pub trait Environment {
    /// Скользко ли: множитель трения о землю.
    fn friction_scale(&self) -> f64 {
        1.0
    }

    /// Собирает стены и опору вокруг тела. false: город ещё не готов, спросить снова на следующем шаге.
    fn survey(&mut self, body: &mut RigidBody) -> bool;

    fn water_height(&self, x: f64, z: f64) -> f64;

    /// Течение по x и z.
    fn flow(&self, x: f64, z: f64) -> [f64; 2];

    fn is_water(&self, x: f64, z: f64) -> bool;

    fn splash(&mut self, _now: Now, _index: usize, _body: &mut RigidBody, _surface: f64, _speed: f64) {}

    fn hit(&mut self, _now: Now, _body: &mut RigidBody, _impact: Impact) {}

    /// Игрок задел тело.
    fn touch(&mut self, _now: Now, _index: usize, _body: &mut RigidBody, _speed: f64) {}
}

/// Мир тел: шаг в 1/60 секунды двигает всё, что не спит.
#[derive(Clone, Debug, Default)]
pub struct PhysicsWorld {
    pub bodies: Vec<RigidBody>,
    pub joints: Vec<Joint>,
    pub vehicles: Vec<KinematicVehicle>,
    pub people: Vec<KinematicPerson>,
    contacts: Vec<Contact>,
    points: Vec<TouchPoint>,
    awake_count: usize,
    time: f64,
}

impl PhysicsWorld {
    pub fn new() -> Self {
        Self::default()
    }

    /// Номер нового тела. Пока его не поставили, его нет в мире.
    pub fn add(&mut self, kind: Arc<BodyType>) -> usize {
        self.bodies.push(RigidBody::new(kind));
        self.bodies.len() - 1
    }

    pub fn contact_count(&self) -> usize {
        self.contacts.len()
    }

    /// Сколько тел не спало в начале последнего шага.
    pub fn awake_count(&self) -> usize {
        self.awake_count
    }

    /// Секунды от начала мира.
    pub fn time(&self) -> f64 {
        self.time
    }

    /// Когда не спят больше `max_awake` тел, они засыпают охотнее.
    pub fn step(&mut self, max_awake: usize, environment: &mut impl Environment) {
        self.time += 1.0 / 60.0;
        self.awake_count = 0;
        for body in self.bodies.iter_mut().filter(|body| body.is_active()) {
            self.awake_count += 1;
            motion::begin(body, environment);
        }
        if self.awake_count == 0 {
            return;
        }
        let now = Now { time: self.time, vehicles: &self.vehicles, people: &self.people };
        for _ in 0..2 {
            for (index, body) in self.bodies.iter_mut().enumerate().filter(|(_, body)| body.is_active()) {
                motion::apply_forces(index, body, now, environment);
            }
            Stage {
                bodies: &mut self.bodies,
                contacts: &mut self.contacts,
                points: &mut self.points,
                environment: &mut *environment,
                now,
            }
            .find_contacts();
            solve::solve(&mut self.bodies, &mut self.contacts, &mut self.joints);
            for (index, body) in self.bodies.iter_mut().enumerate().filter(|(_, body)| body.is_active()) {
                motion::integrate(index, body, now, environment);
            }
        }
        let is_crowded = self.awake_count > max_awake;
        for body in self.bodies.iter_mut().filter(|body| body.is_active()) {
            motion::settle(body, is_crowded);
        }
    }
}
