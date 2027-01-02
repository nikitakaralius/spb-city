//! Машина, которую ведут по дороге.

use shared::js::{atan2, cos, exp, hypot, max, min, sign, sin};
use shared::math::{clamp, wrap_angle};

use super::nearby::RoadSpot;
use super::path::{corner_speed, walk_path};
use super::route::PathPoint;

const POWER: f64 = 7.5;
const BRAKES: f64 = 11.0;
const GRIP: f64 = 11.0;
const RADIUS: f64 = 4.4;
const HOLD: f64 = 7.0;
const AXLES: [f64; 2] = [1.4, -1.4];

/// Куда целиться и с какой скоростью ехать.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Order {
    pub aim: [f64; 2],
    pub speed: f64,
    pub is_back: bool,
    /// Каким курсом встать.
    pub yaw: Option<f64>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Driven {
    pub x: f64,
    pub y: f64,
    pub yaw: f64,
    pub vx: f64,
    pub vy: f64,
    /// Скорость поворота.
    pub w: f64,
}

/// Новая скорость машины после кадра за рулём.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Steering {
    pub vx: f64,
    pub vy: f64,
    pub w: f64,
    /// Как машину качнуло вперёд и вбок.
    pub push: f64,
    pub lean: f64,
}

/// Ось, которая съехала с дороги, и куда её тянуть.
struct StrayAxle {
    offset: f64,
    outside: f64,
    inward: [f64; 2],
}

impl Driven {
    /// Скорость вдоль машины и поперёк неё.
    pub fn speeds(&self) -> (f64, f64) {
        let (s, c) = (sin(self.yaw), cos(self.yaw));
        (self.vx * s + self.vy * c, self.vx * c - self.vy * s)
    }

    /// Куда целиться и как быстро ехать, чтобы держаться пути со смещением `offset`.
    pub fn follow(&self, points: &[PathPoint], offset: f64, ceiling: f64) -> Order {
        let (along, _) = self.speeds();
        let reach = clamp(4.5 + along.abs() * 0.45, 6.0, 22.0);
        let (place, way) = walk_path(points, reach);
        let aim = [place[0] + way[1] * offset, place[1] - way[0] * offset];
        Order { aim, speed: min(ceiling, corner_speed(points)), ..Order::default() }
    }

    pub fn drive(&self, &Order { aim, speed, is_back, yaw }: &Order, dt: f64) -> Steering {
        let (along, across) = self.speeds();
        let (dx, dy) = (aim[0] - self.x, aim[1] - self.y);
        let turn = wrap_angle(yaw.unwrap_or_else(|| atan2(dx, dy)) - self.yaw);
        let wanted = if is_back {
            -4.5
        } else if turn.abs() > 1.3 {
            min(speed, 5.5)
        } else {
            speed
        };
        let is_braking = wanted * along < 0.0 || wanted.abs() < along.abs();
        let limit = if is_braking { BRAKES } else { POWER * clamp(1.25 - along.abs() / 60.0, 0.4, 1.0) };
        let next = along + clamp(wanted - along, -limit * dt, limit * dt);
        let reach = max(5.0, hypot(&[dx, dy]));
        let is_sharp = turn.abs() > 1.4 || is_back || yaw.is_some();
        let bend = if is_sharp { sign(turn) / RADIUS } else { (2.0 * sin(turn)) / reach };
        let rate = min(next.abs() / RADIUS, GRIP / max(3.0, next.abs()));
        let spin = clamp(next.abs() * clamp(bend, -1.0 / RADIUS, 1.0 / RADIUS), -rate, rate);
        let w = self.w + (spin - self.w) * (1.0 - exp(-dt * HOLD));
        let slide = across * exp(-dt * 4.5);
        let heading = self.yaw + w * dt * 0.5;
        let (s, c) = (sin(heading), cos(heading));
        Steering { vx: s * next + c * slide, vy: c * next - s * slide, w, push: (next - along) / max(dt, 0.004), lean: spin * next }
    }

    fn axle_off_road(&self, nearest: impl Fn(f64, f64) -> Option<RoadSpot>, dt: f64) -> Option<StrayAxle> {
        let stray = |offset: f64| {
            let (x, y) = (self.x + sin(self.yaw) * offset + self.vx * dt, self.y + cos(self.yaw) * offset + self.vy * dt);
            let found = nearest(x, y).filter(|found| found.outside > 0.0)?;
            let inward = [(found.place[0] - x) / found.away, (found.place[1] - y) / found.away];
            Some(StrayAxle { offset, outside: found.outside, inward })
        };
        AXLES.into_iter().filter_map(stray).reduce(|worst, axle| if axle.outside > worst.outside { axle } else { worst })
    }

    /// Возвращает на дорогу ту ось, которая съехала дальше.
    pub fn keep_on_road(&mut self, nearest: impl Fn(f64, f64) -> Option<RoadSpot>, dt: f64) {
        let Some(StrayAxle { offset, outside, inward }) = self.axle_off_road(nearest, dt) else { return };
        let moving = self.vx * inward[0] + self.vy * inward[1];
        let pull = max(0.0, min(5.0, outside * 6.0) - moving);
        let right = [cos(self.yaw), -sin(self.yaw)];
        self.vx += inward[0] * pull;
        self.vy += inward[1] * pull;
        let side = (inward[0] * right[0] + inward[1] * right[1]) * sign(offset);
        self.w += clamp(side * min(1.0, outside + 0.3) * 6.0 * dt, -0.3, 0.3);
    }
}
