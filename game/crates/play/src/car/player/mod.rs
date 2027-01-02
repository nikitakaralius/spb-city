//! Машина игрока в городе: шаг езды, столкновения, дорога под колёсами, место на улице.

mod contact;
mod drawn;
mod edge;
mod fit;
mod placement;
mod spawn;
mod suspension;
mod view;

pub use fit::{Blocked, CarSpot};
pub(crate) use view::DEPTH_SQUASH;
pub use view::DRIVER_EYE;

use render::particles::Puff;
use shared::driving::drive::{DriveInput, PedalKeys, pedals};
use shared::js::{cos, max, min, sign, sin};
use shared::math::{Vec3, clamp, length2, wrap_angle};
use shared::random::Random;
use world::physics::driving::{CAR_TOP_SPEED, CarState};
use world::physics::standing::CarId;
use world::traffic::fleet::OwnCar;

use super::body_motion::RoadGrip;
use super::crash::Crash;
use super::obstacles::CarStreet;
use super::run_over::People;
use super::wheel::Car;
use contact::Motion;

/// Дальше этого голова водителя не поворачивается.
const WIDEST_LOOK: f64 = 2.55;
const DEFAULT_COLOR: f64 = 0.65;
/// Руль повёрнут достаточно, чтобы поворот считался начатым.
const TURNED: f64 = 0.12;

/// Куда смотрит игрок.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DriverLook {
    pub yaw: f64,
    pub pitch: f64,
}

/// Что нажато за рулём.
#[derive(Clone, Copy, Debug, Default)]
pub struct CarControls {
    /// Газ от -1 до 1.
    pub gas: f64,
    /// Руль от -1 до 1.
    pub steering: f64,
    pub keys: PedalKeys,
    /// Пробел или рывок ручника.
    pub handbrake: bool,
    /// Рывок сцепления: один шаг на одно нажатие.
    pub clutch: bool,
}

/// Чего ждёт от езды остальная игра: звук и подсказки.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DriveEvent {
    /// Удар кузовом. `volume` до единицы: `CitySound::bump`, `impact` в метрах в секунду ранит водителя.
    Bump { volume: f64, impact: f64 },
    /// Сигналит тот, в кого въехали: `Hit::Horn` громкостью 0.8.
    Honk,
    /// Колёса прошли рельсы, сила до половины.
    RailThud(f64),
    /// Машина застряла или выбралась.
    StuckChanged(bool),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TurnSignal {
    #[default]
    Off,
    Left,
    Right,
}

/// Последнее место, где машина стояла свободно.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct SafeSpot {
    x: f64,
    y: f64,
    heading: f64,
    ground: f64,
}

/// Память езды между кадрами.
#[derive(Clone, Copy, Debug)]
struct Memory {
    since_look: f64,
    last_yaw: f64,
    stuck_time: f64,
    safe: SafeSpot,
    cap_timer: f64,
    wanted_cap: f64,
    bump_cell: f64,
    has_steered_into_turn: bool,
}

impl Default for Memory {
    fn default() -> Self {
        Self {
            since_look: 9.0,
            last_yaw: 0.0,
            stuck_time: 0.0,
            safe: SafeSpot { ground: 0.15, ..SafeSpot::default() },
            cap_timer: 0.0,
            wanted_cap: 0.0,
            bump_cell: 0.0,
            has_steered_into_turn: false,
        }
    }
}

/// Соседи одного шага.
pub struct Ride<'a> {
    pub crash: &'a mut Crash,
    pub people: Option<&'a mut dyn People>,
    /// Мокрая и заснеженная дорога от 0 до 1.
    pub road: RoadGrip,
    /// Секунды игры.
    pub time: f64,
    pub random: &'a mut dyn Random,
}

/// Что вышло за шаг.
#[derive(Clone, Debug, Default)]
pub struct RideNews {
    pub events: Vec<DriveEvent>,
    /// Сколько раз ударила прохожих: `Hit::Melon` громкостью 0.8 на каждый.
    pub people_hit: usize,
    pub smoke: Vec<Puff>,
}

/// Машина игрока.
pub struct PlayerCar {
    pub state: CarState,
    pub car: Car,
    /// За рулём ли игрок и где его машина, пока он пешком.
    pub own: OwnCar,
    /// Салон собран: можно ехать.
    pub is_ready: bool,
    pub turn_signal: TurnSignal,
    pub is_stuck: bool,
    /// Разрешённая скорость: у края загруженного города она ниже.
    pub cap: f64,
    /// Сколько проехано, метры.
    pub distance: f64,
    pub hits: u32,
    /// Глаза водителя в осях сцены.
    pub eye: Vec3,
    memory: Memory,
    /// Машина, чей кузов спрятан в потоке.
    dressed: Option<CarId>,
}

impl Default for PlayerCar {
    fn default() -> Self {
        Self {
            state: CarState::new(),
            car: Car::default(),
            own: OwnCar { is_driving: false, parked: None, color_seed: DEFAULT_COLOR },
            is_ready: false,
            turn_signal: TurnSignal::Off,
            is_stuck: false,
            cap: CAR_TOP_SPEED,
            distance: 0.0,
            hits: 0,
            eye: Vec3::default(),
            memory: Memory::default(),
            dressed: None,
        }
    }
}

impl PlayerCar {
    /// Оставленная на улице машина.
    pub fn parked(&self) -> Option<CarId> {
        self.own.parked
    }

    /// Снижает разрешённую скорость, пока город впереди не построен.
    fn limit_speed(&mut self, street: &CarStreet<'_>, dt: f64) {
        self.memory.cap_timer -= dt;
        if self.memory.cap_timer < 0.0 {
            self.memory.cap_timer = 0.3;
            let car = &self.state;
            let way = if car.speed == 0.0 { 1.0 } else { sign(car.speed) };
            let (ahead_x, ahead_y, speed) = (sin(car.heading) * way, cos(car.heading) * way, car.speed.abs());
            let is_built = |distance: f64| street.tiles.are_ready(car.x + ahead_x * distance, car.y + ahead_y * distance, 255.0, 0.0);
            self.memory.wanted_cap = if !is_built(90.0 + speed * 2.0) {
                9.0
            } else if !is_built(150.0 + speed * 6.0) {
                max(14.0, min(speed, 22.0))
            } else {
                CAR_TOP_SPEED
            };
        }
        self.cap += clamp(self.memory.wanted_cap - self.cap, -7.0 * dt, 5.0 * dt);
    }

    fn notice_stuck(&mut self, dt: f64, gas: f64, moved: f64, speed: f64, events: &mut Vec<DriveEvent>) {
        if gas.abs() > 0.3 && moved < 0.4 * dt && self.is_ready {
            self.memory.stuck_time += dt;
        } else if speed > 1.5 {
            self.memory.stuck_time = max(0.0, self.memory.stuck_time - dt * 2.0);
        }
        let is_stuck = self.memory.stuck_time > 1.8 || (self.is_stuck && self.memory.stuck_time > 0.2);
        if is_stuck != self.is_stuck {
            self.is_stuck = is_stuck;
            events.push(DriveEvent::StuckChanged(is_stuck));
        }
    }

    /// Включает поворотник или гасит, если он уже горит в эту сторону.
    pub fn toggle_turn_signal(&mut self, signal: TurnSignal) {
        self.turn_signal = if self.turn_signal == signal { TurnSignal::Off } else { signal };
        self.memory.has_steered_into_turn = false;
    }

    /// Гасит поворотник, когда руль вернулся после поворота.
    fn cancel_turn_signal(&mut self) {
        let side = match self.turn_signal {
            TurnSignal::Off => return,
            TurnSignal::Left => -1.0,
            TurnSignal::Right => 1.0,
        };
        let steering = self.state.steer_angle;
        if steering.abs() > TURNED && sign(steering) == side {
            self.memory.has_steered_into_turn = true;
        } else if self.memory.has_steered_into_turn && steering.abs() < 0.015 {
            self.turn_signal = TurnSignal::Off;
            self.memory.has_steered_into_turn = false;
        }
    }

    /// Игрок сам повернул голову: взгляд пока не возвращать.
    pub fn notice_look(&mut self) {
        self.memory.since_look = 0.0;
    }

    fn return_look_ahead(&mut self, look: &mut DriverLook, dt: f64, speed: f64) {
        if (look.yaw - self.memory.last_yaw).abs() > 0.00001 {
            self.memory.since_look = 0.0;
        } else {
            self.memory.since_look += dt;
        }
        let heading = self.state.heading;
        let mut offset = wrap_angle(look.yaw - heading);
        if offset.abs() > WIDEST_LOOK {
            offset = sign(offset) * WIDEST_LOOK;
            look.yaw = heading + offset;
        }
        if self.memory.since_look > 0.9 && speed > 0.8 {
            let blend = min(1.0, dt * 4.5);
            look.yaw += (self.car.heading(&self.state) - offset) * blend;
            look.pitch += (self.car.camera.pitch() - look.pitch) * blend;
        }
        look.pitch = clamp(look.pitch, -1.1, 0.7);
        self.memory.last_yaw = look.yaw;
    }

    /// Один кадр езды: колёса, столкновения, дорога, поворотник и взгляд.
    pub fn step(
        &mut self,
        street: &mut CarStreet<'_>,
        look: &mut DriverLook,
        mut controls: CarControls,
        ride: &mut Ride<'_>,
        dt: f64,
    ) -> RideNews {
        street.own_parked = self.own.parked;
        let mut news = RideNews::default();
        let handbrake = self.is_ready && controls.handbrake;
        self.state.is_handbrake_on = handbrake;
        if !self.is_ready {
            (controls.gas, controls.steering) = (0.0, 0.0);
        }
        self.limit_speed(street, dt);
        let speed_before = self.state.speed;
        let pedals = pedals(&mut self.state.drive, controls.gas, controls.keys, self.is_ready);
        let input = DriveInput {
            throttle: pedals.throttle,
            brake: pedals.brake,
            is_reverse: pedals.is_reverse,
            steering: controls.steering,
            handbrake,
            clutch: controls.clutch && self.is_ready,
            grip: 8.2 * (1.0 - 0.22 * ride.road.wet - 0.42 * ride.road.winter) / 8.2,
            slope: self.state.slope_pitch,
        };
        // заново ссылку на людей берём на один вызов
        let people = ride.people.as_mut().map(|people| &mut **people as &mut dyn People);
        let wheels = self.car.step(&mut self.state, input, self.cap, people, ride.road.wet, ride.time, dt, ride.random);
        (news.people_hit, news.smoke) = (wheels.people_hit, wheels.smoke);
        let turned = wheels.turned * self.car.camera.follow();
        look.yaw += turned;
        self.memory.last_yaw += turned;

        let speed = self.state.speed.abs();
        let mut motion = Motion::new(&self.state);
        self.move_through_obstacles(street, ride.crash, &mut motion, dt);
        self.keep_off_edges(street, &mut motion);
        if pedals.brake != 0.0 && speed_before * self.state.speed < 0.0 {
            self.state.speed = 0.0;
        }
        self.feel_impact(street, ride.crash, &motion, speed_before, &mut news.events);
        self.follow_ground(street);
        self.feel_road_bumps(street, speed, &mut news.events);
        self.swing_body(dt);
        let moved = length2(self.state.x - motion.start[0], self.state.y - motion.start[1]);
        self.distance += moved;
        self.notice_stuck(dt, if pedals.brake != 0.0 { 0.0 } else { controls.gas }, moved, speed, &mut news.events);
        self.cancel_turn_signal();
        self.return_look_ahead(look, dt, speed);
        self.place_eye();
        news
    }
}
