//! Живой кузов: качка, поворот колёс, стопы и поворотники.

use shared::js::{atan, clamp, cos, exp, max, min, sin};
use shared::math::wrap_angle;

/// Сколько прокатились колёса: 0..2π.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WheelRoll {
    last: Option<[f64; 2]>,
    angle: f64,
}

#[allow(clippy::approx_constant)]
impl WheelRoll {
    /// Цвет и поворот колёс одним числом, как их ждёт шейдер.
    pub(super) fn pack(&mut self, x: f64, y: f64, yaw: f64, color_seed: f64) -> f64 {
        let rolled = self.last.map_or(0.0, |last| (x - last[0]) * sin(yaw) + (y - last[1]) * cos(yaw));
        self.last = Some([x, y]);
        if rolled.abs() < 5.0 {
            self.angle = (self.angle + rolled / 0.35 + 6.2832) % 6.2832;
        }
        (color_seed * 4095.0).floor() / 4096.0 + f64::from((self.angle * 10.186).floor() as i32 & 63)
    }
}

/// Штанга троллейбуса: вбок, вдоль и вверх от крыши.
pub(super) type TrolleyPole = [f64; 3];

/// Как машина выглядит сейчас. Живёт между кадрами у того, кто рисует машину.
#[derive(Clone, Debug, Default)]
pub struct CarLook {
    /// Клевок, крен и прыжок кузова, у каждого рядом скорость.
    pub sway: [f64; 6],
    pub steer_angle: f64,
    /// Больше 0.08: стопы горят.
    pub brake_light: f64,
    /// 0: выключен, 2 и 4: в какую сторону мигает.
    pub turn_signal: u32,
    /// Через сколько секунд снова решать про поворотник.
    pub turn_signal_timer: f64,
    pub wheels: WheelRoll,
    previous: Option<Previous>,
    smooth_acceleration: f64,
    smooth_yaw_rate: f64,
    road_cell: Option<f64>,
    was_on_tram_track: Option<bool>,
    pub(super) is_trolleybus: Option<bool>,
    pub(super) poles: Option<[TrolleyPole; 2]>,
    pub(super) spark_age: Option<f64>,
    /// Сколько метров до следующей искры.
    pub(super) spark_distance: Option<f64>,
}

#[derive(Clone, Copy, Debug)]
struct Previous {
    speed: f64,
    yaw: f64,
}

/// Движение машины за кадр.
pub(super) struct Motion {
    pub x: f64,
    pub y: f64,
    pub yaw: f64,
    pub speed: f64,
    pub is_bus: bool,
    /// Куда поворачивает, влево больше нуля.
    pub turn_side: f64,
}

impl CarLook {
    /// Стоящая машина: качается от ударов и катит колёса.
    pub(super) fn standing(sway: [f64; 6], wheels: WheelRoll) -> Self {
        Self { sway, wheels, ..Self::default() }
    }

    /// Биты огней едущей машины: габариты, стопы, поворотник и ближний свет.
    pub fn light_flags(&self) -> u32 {
        2 + u32::from(self.brake_light > 0.08) + self.turn_signal + 8
    }

    /// Толчок на стыке клеток дороги: чаще всего на трамвайных рельсах, изредка на ямах.
    fn jolt_on_road(&mut self, motion: &Motion, is_on_rails: &dyn Fn(f64, f64) -> bool) {
        let road_cell = (motion.x / 2.6).floor() * 7919.0 + (motion.y / 2.6).floor();
        if self.road_cell == Some(road_cell) {
            return;
        }
        self.road_cell = Some(road_cell);
        let noise = (sin(road_cell * 12.9898) * 43758.5453).abs() % 1.0;
        let is_on_track = is_on_rails(motion.x, motion.y);
        let crosses_track = self.was_on_tram_track != Some(is_on_track);
        if motion.speed > 1.5 && (crosses_track || noise < 0.05) {
            let jolt = min(1.0, motion.speed / 9.0) * if crosses_track { 0.9 } else { 0.7 };
            self.sway[5] -= 0.42 * jolt;
            self.sway[1] += 0.32 * jolt * (((noise * 20.0) % 1.0) - 0.3);
            self.sway[3] += 0.3 * jolt * (((noise * 40.0) % 1.0) - 0.5);
        }
        self.was_on_tram_track = Some(is_on_track);
    }

    fn step_springs(&mut self, targets: [f64; 3], dt: f64) {
        let step_count = (dt / 0.02).ceil();
        let step = dt / step_count;
        for _ in 0..step_count as usize {
            for (axis, target) in targets.into_iter().enumerate() {
                let (stiffness, damping) = if axis == 2 { (150.0, 9.0) } else { (85.0, 7.5) };
                let velocity = self.sway[axis * 2 + 1];
                self.sway[axis * 2 + 1] += ((target - self.sway[axis * 2]) * stiffness - velocity * damping) * step;
                self.sway[axis * 2] += self.sway[axis * 2 + 1] * step;
            }
        }
    }

    fn update_signals(&mut self, motion: &Motion, acceleration: f64, dt: f64) {
        self.brake_light = if acceleration < -0.9 || motion.speed < 0.25 {
            min(0.35, self.brake_light + dt * 3.0)
        } else {
            max(0.0, self.brake_light - dt)
        };
        self.turn_signal_timer -= dt;
        if self.turn_signal_timer < 0.0 {
            self.turn_signal_timer = 0.2;
            self.turn_signal = match motion.turn_side {
                side if side > 0.45 => 2,
                side if side < -0.45 => 4,
                _ => 0,
            };
        }
    }

    /// Качает кузов от разгона, поворота и неровностей, поворачивает колёса, включает стопы и поворотники.
    pub(super) fn follow(&mut self, motion: &Motion, dt: f64, is_on_rails: &dyn Fn(f64, f64) -> bool) {
        if dt <= 0.0 {
            return;
        }
        let speed = motion.speed;
        let previous_speed = self.previous.map_or(speed, |previous| previous.speed);
        let acceleration = clamp((speed - previous_speed) / dt, -7.0, 5.0);
        let yaw_rate = self.previous.map_or(0.0, |previous| wrap_angle(motion.yaw - previous.yaw) / dt);
        self.previous = Some(Previous { speed, yaw: motion.yaw });
        let blend = 1.0 - exp(-dt * 9.0);
        self.smooth_acceleration += (acceleration - self.smooth_acceleration) * blend;
        self.smooth_yaw_rate += (clamp(yaw_rate, -1.2, 1.2) - self.smooth_yaw_rate) * blend;
        let softness = if motion.is_bus { 0.6 } else { 1.0 };
        let targets = [
            clamp(-self.smooth_acceleration * 0.0115, -0.045, 0.075) * softness,
            clamp(self.smooth_yaw_rate * speed * 0.0135, -0.07, 0.07) * softness,
            0.0,
        ];
        self.jolt_on_road(motion, is_on_rails);
        self.step_springs(targets, dt);
        let steer = if speed > 0.4 { clamp(atan((2.7 * self.smooth_yaw_rate) / max(1.2, speed)), -0.6, 0.6) } else { self.steer_angle };
        self.steer_angle += (steer - self.steer_angle) * min(1.0, dt * 6.0);
        self.update_signals(motion, acceleration, dt);
    }
}
