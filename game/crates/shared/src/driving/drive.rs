//! Расчёт езды: четыре пятна контакта, подвеска, коробка передач, руль и помощь водителю. Шаг сто раз в секунду.
//!
//! Переделано из Randomation Vehicle Physics (Justin Couch, MIT), <https://github.com/JustInvoke/Randomation-Vehicle-Physics>,
//! лицензия в `licenses/randomation-vehicle-physics.txt`. Сцепление из DriftGang (MIT), `licenses/drift-gang.txt`.

use std::f64::consts::PI;

use super::tyre::{ALPHA_PEAK, KAPPA_PEAK, combined_slip_forces};
use super::vehicles::{DriverHelp, Drivetrain, FULL_HELP, VehicleProfile};
use crate::js::{self, atan, atan2, clamp, cos, exp, max, min, sign, sin};

pub const REDLINE: f64 = 6800.0;
pub const IDLE: f64 = 900.0;
pub const WHEEL_RADIUS: f64 = 0.298;

const STEP: f64 = 0.01;
const GRAVITY: f64 = 9.81;
const TRAVEL: f64 = 0.35;
const SPRING_FORCE: f64 = 5.6;
const SPRING_DAMPING: f64 = 0.24;
const SPRING_BUMP: f64 = 25.0;
const YAW_INERTIA: f64 = 1.563;
const PITCH_INERTIA: f64 = 1.475;
const ROLL_INERTIA: f64 = 0.354;
const LINEAR_DAMPING: f64 = 0.02;
const ANGULAR_DAMPING: f64 = 0.35;
const DOWNFORCE: f64 = 2.0;

/// Главная передача вместе с размером колеса.
const RPM_PER_SPEED: f64 = 100.0 / 0.66;
const MASS: f64 = 1300.0;
const FRICTION_SMOOTHNESS: f64 = 0.5;

const STEER_LIMIT: f64 = (36.0 * PI) / 180.0;
const ACKERMANN: f64 = 0.1;
const STOP_SPEED: f64 = 0.12;
const BRAKE_SLIP: f64 = 0.09;

const UPSHIFT: f64 = 5600.0;
const DOWNSHIFT: f64 = UPSHIFT * 0.68;
const SHIFT_STEPS: u32 = 28;
/// Сколько шагов держится ручник после короткого нажатия.
const HAND_TAP: u32 = 10;
const RATIOS: [f64; 5] = [2.6, 1.9, 1.5, 1.22, 1.0];

/// Удар сцеплением, шаги от нажатия: разомкнуто, наибольший удар, конец, можно повторить.
const KICK_OPEN: u32 = 6;
const KICK_PEAK: u32 = 10;
const KICK_END: u32 = 30;
const KICK_REPEAT: u32 = 50;

const REST: f64 = TRAVEL * (1.0 - GRAVITY / (4.0 * SPRING_FORCE));

/// Движение машины: расчёт это читает и меняет.
#[derive(Clone, Debug, Default)]
pub struct DrivenCar {
    /// Курс.
    pub heading: f64,
    /// Скорость вдоль кузова и поперёк.
    pub speed: f64,
    pub side_speed: f64,
    /// Скорость поворота.
    pub yaw_rate: f64,
    pub steer_angle: f64,
    pub rpm: f64,
    /// Передача с первой, -1: задняя.
    pub gear: i8,
    /// Сколько секунд ещё идёт переключение.
    pub shift_time: f64,
    pub throttle: f64,
    pub is_braking: bool,
    pub is_handbrake_on: bool,
    pub forward_acceleration: f64,
    pub side_acceleration: f64,
    /// Без паспорта едет машина с размерами «Классики» и полной помощью.
    pub vehicle: Option<&'static VehicleProfile>,
    /// Тормоз удерживается до смены направления.
    pub is_brake_held: bool,
}

/// Что нажал водитель и какая под ним дорога.
#[derive(Clone, Copy, Debug)]
pub struct DriveInput {
    pub throttle: f64,
    pub brake: f64,
    pub is_reverse: bool,
    /// От -1 до 1.
    pub steering: f64,
    pub handbrake: bool,
    pub clutch: bool,
    pub grip: f64,
    pub slope: f64,
}

impl Default for DriveInput {
    fn default() -> Self {
        Self { throttle: 0.0, brake: 0.0, is_reverse: false, steering: 0.0, handbrake: false, clutch: false, grip: 1.0, slope: 0.0 }
    }
}

/// Нажатые клавиши, которые важны педалям.
#[derive(Clone, Copy, Debug, Default)]
pub struct PedalKeys {
    /// Назад или тормоз.
    pub is_back: bool,
    /// Shift: газ вполсилы.
    pub is_partial: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pedals {
    pub throttle: f64,
    pub brake: f64,
    pub is_reverse: bool,
}

/// Переводит ось газа в педали. Нажатие, которое началось как торможение, держит машину на месте, пока клавишу не отпустят.
pub fn pedals(car: &mut DrivenCar, axis: f64, keys: PedalKeys, is_ready: bool) -> Pedals {
    // пока грузится плитка, ось ненадолго обнуляется при нажатом тормозе
    let is_overlap = (is_ready || car.is_brake_held) && axis == 0.0 && keys.is_back;
    let is_moving = car.speed != 0.0 || car.side_speed != 0.0;
    let is_reverse = axis < 0.0;
    // боком на скорости заднюю не включить
    let must_stop = is_moving && (car.gear > 0 || car.speed > 0.0);
    car.is_brake_held = is_overlap || (is_reverse && (car.is_brake_held || must_stop));
    if car.is_brake_held || (axis > 0.0 && is_moving && car.speed < 0.0) {
        return Pedals { throttle: 0.0, brake: if is_overlap { 1.0 } else { axis.abs() }, is_reverse: false };
    }
    let share = if !is_reverse && keys.is_partial { 0.68 } else { 1.0 };
    Pedals { throttle: axis.abs() * share, brake: 0.0, is_reverse }
}

struct Gear {
    ratio: f64,
    low: f64,
    high: f64,
}

fn gear_of(number: i8) -> Gear {
    if number < 0 {
        return Gear { ratio: -2.8, low: -9000.0, high: 0.0 };
    }
    let index = (number.max(1) - 1) as usize;
    let ratio = RATIOS[index];
    Gear { ratio, high: UPSHIFT / ratio, low: if index > 0 { DOWNSHIFT / RATIOS[index - 1] } else { -1.0 } }
}

fn mix(from: f64, to: f64, amount: f64) -> f64 {
    from + (to - from) * clamp(amount, 0.0, 1.0)
}

fn approach(rate: f64) -> f64 {
    1.0 - exp(-STEP * rate)
}

fn ramp(value: f64, low: f64, high: f64) -> f64 {
    let t = clamp((value - low) / (high - low), 0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn hypot(x: f64, y: f64) -> f64 {
    js::hypot(&[x, y])
}

/// Кривая по точкам: место, значение, наклон.
fn curve(keys: &[[f64; 3]], x: f64) -> f64 {
    let at = clamp(x, keys[0][0], keys[keys.len() - 1][0]);
    let i = keys.iter().position(|key| key[0] >= at).unwrap_or(0).max(1);
    let ([x0, y0, s0], [x1, y1, s1]) = (keys[i - 1], keys[i]);
    let width = x1 - x0;
    let t = (at - x0) / width;
    let (t2, t3) = (t * t, t * t * t);
    (2.0 * t3 - 3.0 * t2 + 1.0) * y0 + (t3 - 2.0 * t2 + t) * s0 * width + (3.0 * t2 - 2.0 * t3) * y1 + (t3 - t2) * s1 * width
}

fn torque_at(rpm: f64) -> f64 {
    curve(&[[0.0, 0.95, 0.0], [3.6, 1.0, 0.0], [5.6, 0.95, -0.0625], [6.8, 0.0, 0.0]], rpm * 0.001)
}

fn downforce_at(speed: f64) -> f64 {
    curve(&[[0.0, 0.0, 0.0], [30.0, 1.0, 0.0]], speed)
}

#[derive(Clone, Debug)]
struct Wheel {
    x: f64,
    z: f64,
    grip: f64,
    brake: f64,
    is_rear: bool,
    distance: f64,
    extension: f64,
    is_grounded: bool,
    /// Обороты двигателя, с которыми крутилось бы это колесо.
    rpm: f64,
    long: f64,
    side: f64,
    slide: f64,
    spin: f64,
    /// Доля помощи в заносе, считается вместе со сцеплением.
    assist: f64,
}

/// Передняя ось: сначала правое колесо, потом левое.
fn axle(is_rear: bool, z: f64, track: f64) -> [Wheel; 2] {
    let (grip, brake) = if is_rear { (1.12, 0.84) } else { (1.16, 1.0) };
    [track / 2.0, -track / 2.0].map(|x| Wheel {
        x,
        z,
        grip,
        brake,
        is_rear,
        distance: REST,
        extension: REST / TRAVEL,
        is_grounded: true,
        rpm: 0.0,
        long: 0.0,
        side: 0.0,
        slide: 0.0,
        spin: 0.0,
        assist: 0.0,
    })
}

/// Память расчёта между шагами: подвеска, руль, занос.
#[derive(Clone, Debug)]
struct Body {
    vehicle: Option<&'static VehicleProfile>,
    wheels: [Wheel; 4],
    help: DriverHelp,
    radius: f64,
    height: f64,
    road_slip: f64,
    lift: f64,
    pitch: f64,
    pitch_rate: f64,
    roll: f64,
    roll_rate: f64,
    shift: u32,
    is_clutch_held: bool,
    is_kick_pending: bool,
    kick_step: u32,
    kick: f64,
    free_speed: f64,
    steer: f64,
    brake: f64,
    is_hand_held: bool,
    hand_steps: u32,
    /// Машина выходит из разворота ручником: это не начало нового заноса.
    is_leaving_spin: bool,
    catch_grip: f64,
    breakaway: f64,
    drift_grip: f64,
    corner_grip: f64,
    turn_power: f64,
    turn_grip: f64,
    arc_grip: f64,
    drift_pace: f64,
    drift_turn: f64,
    /// Сколько секунд руль отпущен.
    centered: f64,
    rack: f64,
    slide: f64,
    drift_lock: f64,
    /// Время, которое ещё не просчитано шагами.
    rest: f64,
}

impl Body {
    fn new(vehicle: Option<&'static VehicleProfile>) -> Self {
        let size = |own: fn(&VehicleProfile) -> f64, stock: f64| vehicle.map_or(stock, own);
        let front = axle(false, size(|car| car.front, 1.22), size(|car| car.front_track, 1.41));
        let rear = axle(true, size(|car| car.rear, -1.2), size(|car| car.rear_track, 1.41));
        let [front_right, front_left] = front;
        let [rear_right, rear_left] = rear;
        let radius = size(|car| car.wheel_radius, WHEEL_RADIUS);
        let road_slip = match vehicle {
            Some(car) if car.pull != 0.0 => car.pull,
            Some(car) if car.drivetrain == Drivetrain::Front => 0.08,
            _ => 0.039,
        };
        Self {
            vehicle,
            wheels: [front_right, front_left, rear_right, rear_left],
            help: vehicle.map_or(FULL_HELP, |car| car.help),
            radius,
            height: REST + radius,
            road_slip,
            lift: 0.0,
            pitch: 0.0,
            pitch_rate: 0.0,
            roll: 0.0,
            roll_rate: 0.0,
            shift: 0,
            is_clutch_held: false,
            is_kick_pending: false,
            kick_step: KICK_REPEAT,
            kick: 0.0,
            free_speed: 0.0,
            steer: 0.0,
            brake: 0.0,
            is_hand_held: false,
            hand_steps: 0,
            is_leaving_spin: false,
            catch_grip: 0.0,
            breakaway: 0.0,
            drift_grip: 0.0,
            corner_grip: 0.0,
            turn_power: 0.0,
            turn_grip: 0.0,
            arc_grip: 0.0,
            drift_pace: 0.0,
            drift_turn: 0.0,
            centered: 0.0,
            rack: 0.0,
            slide: 0.0,
            drift_lock: 0.0,
            rest: 0.0,
        }
    }

    fn is_front_driven(&self) -> bool {
        self.vehicle.is_some_and(|car| car.drivetrain == Drivetrain::Front)
    }
}

/// Переключение передачи, по нему играет звук.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShiftEvent {
    pub is_up: bool,
    pub from: i8,
    pub to: i8,
    pub rpm: f64,
    pub throttle: f64,
}

/// Что видно и слышно снаружи.
#[derive(Clone, Debug, Default)]
pub struct DriveState {
    pub slip_rear: f64,
    pub slip_front: f64,
    pub spin: f64,
    /// Угол заноса.
    pub angle: f64,
    pub pitch: f64,
    pub roll: f64,
    pub kick: f64,
    /// Забирает тот, кто играет звук.
    pub events: Vec<ShiftEvent>,
}

#[derive(Clone, Copy, Default)]
struct Forces {
    long: f64,
    side: f64,
    up: f64,
    yaw: f64,
    pitch: f64,
    roll: f64,
}

/// Расчёт одной машины.
#[derive(Clone, Debug)]
pub struct Drive {
    pub state: DriveState,
    body: Body,
}

impl Default for Drive {
    fn default() -> Self {
        Self::new()
    }
}

impl Drive {
    pub fn new() -> Self {
        Self { state: DriveState::default(), body: Body::new(None) }
    }

    pub fn reset(&mut self) {
        *self = Self::new();
    }

    /// Передача выбирается по скорости дороги, а не колёс: буксующие колёса не переключат её посреди заноса. Отвечает тягой.
    fn turn_gearbox(&mut self, car: &mut DrivenCar, input: &DriveInput) -> f64 {
        let body = &mut self.body;
        body.shift = body.shift.saturating_sub(1);
        let rpm = car.speed.abs() * RPM_PER_SPEED;
        let road_rpm = mix(rpm, hypot(car.speed, car.side_speed) * RPM_PER_SPEED, body.drift_turn);
        let gear = gear_of(car.gear);
        if car.speed.abs() < 0.6 && input.throttle != 0.0 && input.is_reverse != (car.gear < 0) {
            car.gear = if input.is_reverse { -1 } else { 1 };
            body.shift = 0;
        } else if body.shift == 0 && body.kick_step >= KICK_END && car.gear > 0 {
            let next = if rpm >= gear.high && usize::from(car.gear as u8) < RATIOS.len() {
                car.gear + 1
            } else if road_rpm <= gear.low && car.gear > 1 {
                car.gear - 1
            } else {
                car.gear
            };
            if next != car.gear {
                let event = ShiftEvent { is_up: next > car.gear, from: car.gear, to: next, rpm: car.rpm, throttle: car.throttle };
                self.state.events.push(event);
                car.gear = next;
                body.shift = SHIFT_STEPS;
            }
        }
        let ratio = gear_of(car.gear).ratio;
        body.free_speed = mix(IDLE, UPSHIFT, car.throttle) / (RPM_PER_SPEED * ratio.abs());
        let torque = torque_at(rpm * ratio.abs()) * car.throttle;
        if body.shift > 0 || input.brake != 0.0 || body.kick_step < KICK_OPEN || (car.gear < 0 && !input.is_reverse) {
            return 0.0;
        }
        torque * ratio / RATIOS[0]
    }

    /// Нажатие размыкает сцепление на 60 мс, потом разница оборотов бьёт в ведущие колёса.
    fn update_clutch(&mut self, car: &DrivenCar, input: &DriveInput) {
        let body = &mut self.body;
        let is_active =
            car.speed > 2.0 && car.gear > 0 && !input.is_reverse && input.brake == 0.0 && !input.handbrake && input.throttle > 0.0;
        body.kick_step = KICK_REPEAT.min(body.kick_step + 1);
        if body.is_kick_pending && is_active && body.kick_step == KICK_REPEAT {
            body.kick_step = 0;
            body.shift = 0;
        }
        body.is_kick_pending = false;
        if !is_active {
            body.kick_step = body.kick_step.max(KICK_END);
        }
        body.kick = 0.0;
        if !(KICK_OPEN..KICK_END).contains(&body.kick_step) {
            return;
        }
        let shaft = car.speed * RPM_PER_SPEED * gear_of(car.gear).ratio;
        let slip = js::tanh(max(0.0, car.rpm - shaft) / 850.0);
        let step = f64::from(body.kick_step);
        let (open, peak, end) = (f64::from(KICK_OPEN), f64::from(KICK_PEAK), f64::from(KICK_END));
        let pulse = ramp(step, open, peak) * (1.0 - ramp(step, peak, end));
        body.kick = slip * car.throttle * pulse;
    }

    fn steer(&mut self, car: &mut DrivenCar, input: &DriveInput, speed: f64, angle: f64) {
        let body = &mut self.body;
        let fwd = body.is_front_driven();
        let crossing = body.slide > 0.25 && angle * input.steering > 0.0;
        let hand = input.handbrake;
        let high = ramp(speed, 13.5, 20.0);
        let powered = ramp(car.throttle, 0.1, 0.55);
        // отпущенный газ не отключает руль на дороге, помощь уходит только вместе с заносом
        let street = 1.0 - ramp(body.slide, 0.01, 0.16);
        let authority = ramp(car.speed, 6.0, 12.0) * max(powered, street);
        // на парковочной скорости руль быстрее и поворачивается чуть дальше
        let parking = if hand || input.brake != 0.0 || body.is_leaving_spin {
            0.0
        } else {
            street * ramp(car.speed, 0.6, 1.4) * (1.0 - ramp(speed, 5.5, 7.0))
        };
        let DriverHelp { bite, settle, hands, .. } = body.help;
        let street_rate =
            hands * if input.steering != 0.0 { 5.8 + high * 0.9 + 4.0 * parking } else { 5.8 + (4.2 + 2.0 * high * street) * settle };
        // скорость входа в занос запоминается: шины гасят её раньше середины поворота
        let sliding = !hand && !body.is_leaving_spin && (body.kick != 0.0 || body.slide > 0.25);
        let pace = ramp(speed, 14.5, 17.0);
        body.drift_pace = if fwd || !sliding { 0.0 } else { max(pace, body.drift_pace * exp(-STEP * 0.18)) };
        body.drift_turn = body.drift_pace * ramp(car.throttle, 0.3, 0.65) * ramp(body.slide, 0.22, 0.72);
        // короткая пауза между нажатиями раскрывает дугу, но не гасит занос
        body.centered = if input.steering != 0.0 { 0.0 } else { body.centered + STEP };
        let grace =
            if input.throttle != 0.0 && input.steering == 0.0 { body.drift_turn * (1.0 - ramp(body.centered, 0.27, 0.47)) } else { 0.0 };
        let drift_rate = mix(7.0, 0.7, grace);
        let rate = if crossing {
            4.5 + 2.5 * authority
        } else if hand {
            11.0
        } else if body.slide > 0.25 {
            drift_rate
        } else {
            street_rate
        };
        body.steer = mix(body.steer, input.steering, approach(rate));
        let lock = body.steer.abs();
        // второй, быстрый фильтр: передние колёса отвечают раньше, чем занос сменит сторону
        body.rack = mix(body.rack, input.steering, approach(21.0));
        body.drift_grip = if fwd { 0.0 } else { max(high, ramp(speed, 8.0, 13.0) * ramp(body.breakaway, 0.0, 0.16)) * powered };

        if !fwd && hand && speed > 1.2 && angle.abs() > 0.75 {
            body.is_leaving_spin = true;
        }
        if !hand && car.speed > 11.0 {
            body.is_leaving_spin = false;
        }
        let exiting = body.is_leaving_spin && !hand;
        let launch = if exiting { ramp(speed, 9.0, 11.0) } else { 1.0 };
        let tight = ramp(lock, 0.8, 0.96) * (1.0 - ramp(speed, 3.0, 5.0));
        let initiate = ramp(car.throttle, 0.78, 0.98) * tight;
        let resume = ramp(body.breakaway, 0.04, 0.1) * ramp(angle.abs(), 0.1, 0.22);
        let sustain = max(resume, ramp(body.slide, 0.25, 0.65)) * ramp(car.throttle, 0.18, 0.55) * ramp(lock, 0.12, 0.45);
        let kick = min(1.0, body.kick * 2.5) * ramp(lock, 0.05, 0.3);
        // заблокированные ручником колёса возвращают боковую силу не сразу, а пока раскручиваются
        let turning = ramp(lock, 0.02, 0.18);
        let rolling = if car.speed > 0.0 && !input.is_reverse { ramp(speed, 1.2, 2.8) } else { 0.0 };
        body.catch_grip = if exiting { ramp(angle.abs(), 0.85, 1.3) * ramp(input.steering.abs(), 0.1, 0.5) } else { 0.0 };
        let recovery = if fwd { 4.0 - 2.0 * high * powered * turning } else { 4.0 + 30.0 * body.catch_grip };
        body.breakaway = mix(body.breakaway, if hand { turning * rolling } else { 0.0 }, approach(if hand { 25.0 } else { recovery }));
        let power_slide = if fwd { 0.0 } else { max(max(initiate, sustain) * launch, kick) };
        let release = if hand { turning } else { max(body.breakaway, power_slide) };
        let target = release * rolling;
        body.slide = mix(body.slide, target, approach(if target > body.slide { 8.0 } else { 3.5 }));
        let partial_lock = 0.52 + 0.20 * body.drift_turn;
        body.drift_lock = body.steer * if hand { 1.0 } else { mix(partial_lock, 1.0, max(body.breakaway, ramp(car.throttle, 0.5, 1.0))) };

        // обычный поворот ограничен боковым ускорением, полный угол остаётся парковке и заносу
        let front = body.wheels[0].z;
        let wheelbase = front - body.wheels[2].z;
        let demand = ramp(car.speed, 6.0, 14.0) * ramp(lock, 0.31, 0.8) * street;
        body.corner_grip = ramp(speed, 6.0, 16.0) * demand * bite;
        let limit =
            min(mix(0.35, STEER_LIMIT, launch), atan(wheelbase * (7.6 + 4.5 * demand * bite) / max(1.0, speed * speed))) + 0.06 * parking;
        let steering = body.steer * (0.5 + 0.5 * lock) * limit;
        let correction = ramp(-angle * body.steer, 0.055, 0.19) * ramp(car.speed, 0.0, 3.0);
        let mut normal = steering + clamp(angle, -STEER_LIMIT, STEER_LIMIT) * correction;
        let alignment = atan2(car.side_speed + car.yaw_rate * front, max(2.0, car.speed));
        normal += sign(body.steer) * 0.065 * body.corner_grip * (1.0 - ramp(angle.abs(), 0.012, 0.06));
        let centering = ramp(car.speed, 8.0, 18.0) * street * (1.0 - ramp(lock, 0.1, 0.6));
        normal += alignment * centering * 0.7 * settle;

        // долгий поворот держит передние шины около их наибольшей боковой силы
        let direction = sign(body.steer);
        let sustained = ramp(lock, 0.49, 0.56) * ramp(car.speed, 6.0, 12.0);
        let on_road = if hand || input.brake != 0.0 { 0.0 } else { street };
        body.turn_power = sustained * on_road * ramp(body.rack * direction, 0.3, 0.9);
        body.turn_grip = body.turn_power * (1.0 + 0.8 * high) * bite;
        let hold = ramp(lock, 0.4, 0.65) * ramp(car.speed, 4.5, 12.0);
        let pedal = ramp(car.throttle / body.vehicle.map_or(1.0, |car| car.power), 0.12, 1.0);
        let entry = if fwd { 1.2 } else { 0.58 * body.breakaway * (1.0 - body.drift_turn) + 0.4 * ramp(speed, 21.0, 28.0) };
        body.arc_grip = hold * body.slide * pedal * entry;
        let reference = min(1.18, (16.0 + 7.0 * high) / max(1.0, speed));
        let response = clamp((reference - car.yaw_rate * direction) * 0.1, -0.07, 0.05);
        normal = mix(normal, alignment + direction * (ALPHA_PEAK + response), body.turn_power);

        // отпущенный руль сразу гасит поворот передними колёсами
        let unwind = ramp(car.yaw_rate.abs(), 0.21, 0.65)
            * on_road
            * ramp(car.speed, 5.0, 10.0)
            * (1.0 - ramp(body.rack.abs(), 0.12, 0.83))
            * settle;
        normal = mix(normal, alignment - 0.095 * car.yaw_rate, unwind);

        let opposite = authority * ramp(angle * body.rack, 0.006, 0.04);
        normal = mix(normal, alignment + body.rack * 0.13, opposite);
        let lead = (body.rack - body.steer) * authority * 0.14 * (1.0 - grace);
        let counter = alignment + body.drift_lock * (1.0 - 0.38 * grace) * (0.115 + 0.045 * body.drift_grip) + lead;
        let blend = max(body.slide, opposite * ramp(body.slide, 0.3, 0.65));
        let travel = STEER_LIMIT + 0.06 * parking + 0.26 * blend * opposite;
        car.steer_angle = clamp(mix(normal, counter, blend), -travel, travel);
    }

    /// Силы в пятне контакта: вдоль колеса и поперёк, в единицах ускорения.
    fn rub(&mut self, index: usize, along: f64, across: f64, up: f64, drive: f64, input: &DriveInput) -> (f64, f64) {
        let fwd = self.body.is_front_driven();
        let Self { body, .. } = self;
        let wheel = &body.wheels[index];
        let is_rear = wheel.is_rear;
        if !wheel.is_grounded {
            let wheel = &mut body.wheels[index];
            wheel.slide = 0.0;
            wheel.spin = 0.0;
            return (0.0, 0.0);
        }
        // у самой остановки проскальзывание считается от трёх метров в секунду, иначе шаг расходится
        let reference = max(3.0, along.abs());
        let is_driven = is_rear != fwd;
        let hand = is_rear && input.handbrake;
        let brake = body.brake * wheel.brake;
        let spin_demand = if fwd { 0.0 } else { body.slide };
        let available = max(0.0, (body.free_speed - along.abs()) / reference);
        let request = drive * mix(body.road_slip, 0.87, spin_demand);
        let torque_slip = mix(request, min(request, available), spin_demand);
        let power = if is_driven { min(1.0, torque_slip + body.kick * 0.65) } else { 0.0 };
        let slip_ratio = if hand { -along / reference } else { power - clamp(along, -1.0, 1.0) * brake * BRAKE_SLIP };
        let slip_angle = atan2(across, reference);
        let rpm = (along + slip_ratio * reference) * RPM_PER_SPEED;

        let load = mix(GRAVITY / 4.0, max(0.0, up), 0.65) * MASS;
        let arc = body.drift_grip * body.slide * body.help.drift;
        let holding = ramp(mix(body.steer, body.rack, body.drift_turn).abs(), 0.2, 0.9);
        let by_axle = |rear: f64, front: f64| if is_rear { rear } else { front };
        let support = 1.0
            + body.corner_grip * by_axle(0.34, 0.24)
            + body.turn_grip * by_axle(0.81, 0.61)
            + body.arc_grip * by_axle(1.0, 0.9) * body.help.drift;
        let reserve = by_axle(0.08 + 0.28 * body.drift_turn, (0.26 + 0.54 * body.drift_turn) * holding);
        let grip = if hand { 1.0 - 0.4 * body.breakaway } else { support + arc * reserve };
        let assist = if hand { 0.0 } else { 0.5 * body.drift_turn * arc * reserve / grip };
        let friction = input.grip * wheel.grip * body.help.tyres * by_axle(body.help.rear, 1.0) * grip;
        let drift_bias = if hand { 0.75 } else { mix(0.4, 0.02, ramp(along.abs(), 1.65, 4.2)) + body.kick * 0.42 };
        let forces = combined_slip_forces(slip_angle, slip_ratio, friction, load, is_rear, drift_bias);
        let spin = ramp(slip_ratio.abs(), KAPPA_PEAK, 0.5);
        let lateral = if is_rear && !hand { 1.0 - 0.95 * body.breakaway } else { 1.0 };

        // прибавка сцепления в повороте не должна разгонять машину на прямой
        let trim = if is_driven && is_rear && forces.along > 0.0 { arc * mix(0.5, 0.16, holding) } else { 0.0 };
        let traction = if hand { 1.0 } else { (1.0 - trim) / support };
        let wheel = &mut body.wheels[index];
        wheel.rpm = rpm;
        wheel.assist = assist;
        wheel.spin = if is_driven && !hand && drive != 0.0 { spin } else { 0.0 };
        wheel.slide = max(ramp(slip_angle.abs(), ALPHA_PEAK, 0.48), spin);
        (forces.along * traction / MASS, forces.across * lateral / MASS)
    }

    /// Помощь в заносе: только поворачивает кузов к нужному углу, саму машину не толкает.
    fn drift_assist(&self, car: &DrivenCar, speed: f64, angle: f64, total: &Forces, grounded: f64, grip: f64) -> f64 {
        let body = &self.body;
        if body.slide == 0.0 || speed < 1.0 || car.speed <= 0.0 {
            return 0.0;
        }
        let turn_rate = (car.speed * total.side - car.side_speed * total.long) / (speed * speed);
        let desired = body.drift_lock * mix(1.0, 0.56 + 0.04 * body.drift_turn, ramp(speed, 9.0, 20.0));
        let max_angle = mix(1.0, 0.71, ramp(speed, 7.0, 12.0));
        let target = clamp(desired, -max_angle, max_angle);
        let limit = 2.35 * grip.sqrt();
        let gain = 2.8 - 0.5 * body.drift_turn;
        let yaw = clamp(turn_rate + gain * (target + angle), -limit, limit);
        let recovery = (1.0 - body.breakaway) * body.catch_grip;
        let neutral = (1.0 - body.catch_grip) * ramp(car.throttle, 0.7, 0.95) * (1.0 - ramp(body.rack.abs(), 0.05, 0.55));
        clamp(7.0 * (yaw - car.yaw_rate), -6.0, 6.0)
            * (1.0 + recovery)
            * body.slide
            * (1.0 - neutral * (1.0 - body.drift_turn))
            * (grounded / 4.0)
    }

    /// Один шаг длиной `STEP`.
    fn advance(&mut self, car: &mut DrivenCar, input: &DriveInput) {
        let speed = hypot(car.speed, car.side_speed);
        let angle = atan2(car.side_speed, max(car.speed, 0.1));
        car.throttle = mix(car.throttle, input.throttle, approach(if input.throttle > car.throttle { 5.5 } else { 9.0 }));
        self.body.brake = mix(self.body.brake, input.brake, approach(40.0));
        let fwd = self.body.is_front_driven();
        self.update_clutch(car, input);
        let drive = self.turn_gearbox(car, input);
        self.steer(car, input, speed, angle);

        let mut total = Forces::default();
        let grounded = self.body.wheels.iter().filter(|wheel| wheel.is_grounded).count() as f64;
        for index in 0..4 {
            let body = &mut self.body;
            let wheel = &mut body.wheels[index];
            let travel = body.lift + body.pitch_rate * wheel.z - body.roll_rate * wheel.x;
            wheel.extension = clamp(wheel.distance / TRAVEL, 0.0, 1.0);
            let up = wheel.spring(travel);
            let (x, z, is_rear, is_grounded) = (wheel.x, wheel.z, wheel.is_rear, wheel.is_grounded);

            let reach = wheel.distance + body.radius;
            let forward = car.speed - car.yaw_rate * x + body.pitch_rate * reach;
            let across = car.side_speed + car.yaw_rate * z - body.roll_rate * reach;
            let turn = if is_rear {
                0.0
            } else {
                car.steer_angle * if sign(car.steer_angle) == sign(x) { 1.0 + ACKERMANN } else { 1.0 - ACKERMANN }
            };
            let (s, c) = (sin(turn), cos(turn));
            let along = forward * c + across * s;
            let slipping = across * c - forward * s;
            let (push, hold) = self.rub(index, along, slipping, up, drive, input);
            let body = &mut self.body;
            let wheel = &mut body.wheels[index];
            // добавленная помощью боковая сила не должна тормозить машину под газом
            let scrub = if along > 3.0 && drive > 0.0 && is_grounded { min(0.0, hold * slipping / along) * wheel.assist } else { 0.0 };
            wheel.long = mix(wheel.long, (push - scrub) * c - hold * s, 1.0 - FRICTION_SMOOTHNESS);
            wheel.side = mix(wheel.side, (push - scrub) * s + hold * c, 1.0 - FRICTION_SMOOTHNESS);
            let (long, side) = if is_grounded { (wheel.long, wheel.side) } else { (0.0, 0.0) };

            total.long += long;
            total.side += side;
            total.up += up;
            total.yaw += side * z - long * x;
            total.pitch += up * z + long * reach;
            let steadied = 1.0 + 0.45 * (body.turn_grip + body.arc_grip + body.drift_turn * 0.65);
            total.roll -= up * x + body.help.sway * side * reach / steadied;
        }

        let assist = self.drift_assist(car, speed, angle, &total, grounded, input.grip);
        let body = &mut self.body;
        let hill = GRAVITY * 0.55 * sin(input.slope);
        let before = car.speed;
        let calm = 1.0 - LINEAR_DAMPING * STEP;
        let still = 1.0 - ANGULAR_DAMPING * STEP;
        let drag = clamp(car.speed * 2.0, -1.0, 1.0) * (0.25 + 0.55 * (1.0 - car.throttle));
        let forward = (car.speed + (total.long - hill - drag) * STEP) * calm;
        let across = (car.side_speed + total.side * STEP) * calm;
        car.yaw_rate = (car.yaw_rate + (total.yaw / (YAW_INERTIA * body.help.heft) + assist) * STEP) * still;
        let turn = car.yaw_rate * STEP;
        car.heading += turn;
        car.speed = forward * cos(turn) + across * sin(turn);
        car.side_speed = across * cos(turn) - forward * sin(turn);
        let is_held = input.brake != 0.0 || input.handbrake || input.slope.abs() < 0.14;
        if input.throttle == 0.0 && is_held && hypot(car.speed, car.side_speed) < STOP_SPEED {
            car.speed = 0.0;
            car.side_speed = 0.0;
            car.yaw_rate = 0.0;
        }
        body.lift = (body.lift + (total.up - GRAVITY - DOWNFORCE * downforce_at(car.speed.abs())) * STEP) * calm;
        body.pitch_rate = (body.pitch_rate + (total.pitch / PITCH_INERTIA) * STEP) * still;
        body.roll_rate = (body.roll_rate + (total.roll / ROLL_INERTIA) * STEP) * still;
        body.height += body.lift * STEP;
        body.pitch = clamp(body.pitch + body.pitch_rate * STEP, -0.4, 0.4);
        body.roll = clamp(body.roll + body.roll_rate * STEP, -0.4, 0.4);
        for wheel in &mut body.wheels {
            wheel.distance = body.height + body.pitch * wheel.z - body.roll * wheel.x - body.radius;
            wheel.is_grounded = wheel.distance < TRAVEL;
        }
        car.side_acceleration += (total.side - car.side_acceleration) * approach(9.0);
        car.forward_acceleration = mix(car.forward_acceleration, (car.speed - before) / STEP, approach(8.0));
        let driven = if fwd { 0 } else { 2 };
        let rpm = (body.wheels[driven].rpm + body.wheels[driven + 1].rpm) * gear_of(car.gear).ratio / 2.0;
        let idle = IDLE * (1.0 + if body.shift > 0 { 0.0 } else { car.throttle });
        let is_free = body.kick_step < KICK_OPEN;
        let target = if is_free { REDLINE } else { clamp(rpm.abs(), idle, REDLINE) };
        car.rpm = mix(car.rpm, target, approach(if is_free { 24.0 } else { 10.0 }));
    }

    /// Проводит машину на `dt` секунд вперёд. Мощность и предел скорости уже учтены в `input`.
    pub fn step(&mut self, car: &mut DrivenCar, dt: f64, input: &DriveInput) {
        if dt.is_nan() || dt <= 0.0 {
            return;
        }
        let is_same = match (self.body.vehicle, car.vehicle) {
            (Some(a), Some(b)) => std::ptr::eq(a, b),
            (None, None) => true,
            _ => false,
        };
        if !is_same {
            self.body = Body::new(car.vehicle);
        }
        let body = &mut self.body;
        if input.clutch && !body.is_clutch_held {
            body.is_kick_pending = true;
        }
        body.is_clutch_held = input.clutch;
        // нажатие короче шага всё равно дожидается своего шага
        if input.handbrake && !body.is_hand_held {
            body.hand_steps = HAND_TAP;
            if hypot(car.speed, car.side_speed) < STOP_SPEED {
                body.is_leaving_spin = false;
            }
        }
        body.is_hand_held = input.handbrake;
        let pulse = DriveInput { handbrake: input.handbrake || body.hand_steps > 0, ..*input };
        body.rest += min(dt, 0.25);
        while self.body.rest >= STEP - 1e-10 {
            let is_pulse = self.body.hand_steps > 0;
            self.advance(car, if is_pulse { &pulse } else { input });
            self.body.hand_steps = self.body.hand_steps.saturating_sub(1);
            self.body.rest -= STEP;
        }
        let body = &self.body;
        car.is_handbrake_on = input.handbrake || body.hand_steps > 0;
        car.is_braking = input.brake > 0.08 || car.is_handbrake_on;
        car.shift_time = f64::from(body.shift) * STEP;
        let [right, left, rear_right, rear_left] = &body.wheels;
        let state = &mut self.state;
        state.slip_front = max(right.slide, left.slide);
        state.slip_rear = max(rear_right.slide, rear_left.slide);
        state.spin = max(max(right.spin, left.spin), max(rear_right.spin, rear_left.spin));
        state.kick = body.kick;
        let is_sliding = car.speed > 0.0 && hypot(car.speed, car.side_speed) > 0.5;
        state.angle = if is_sliding { atan2(car.side_speed, car.speed) } else { 0.0 };
        state.pitch = body.pitch;
        state.roll = -body.roll;
    }
}

impl Wheel {
    fn spring(&self, travel: f64) -> f64 {
        if !self.is_grounded {
            return 0.0;
        }
        let push = SPRING_FORCE * (1.0 - self.extension - SPRING_DAMPING * clamp(travel, -1.0, 1.0));
        let stop = if self.extension == 0.0 { -(clamp(travel, -2.0, 0.0) + min(0.0, self.distance)) * SPRING_BUMP } else { 0.0 };
        push + stop
    }
}
