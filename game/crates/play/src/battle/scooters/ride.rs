use shared::js::{atan2, clamp, cos, hypot, max, min, or, sin};
use shared::math::{lerp, wrap_angle};
use shared::motion::approach;

use crate::health::feet::Running;

/// Скорости в метрах в секунду. Бег в бою 7, рывок 8,5.
pub const FASTEST: f64 = 12.0;
const BACKWARDS: f64 = 3.0;
const SPEED_UP: f64 = 10.0;
const BRAKE: f64 = 18.0;
const ROLL_ON: f64 = 3.5;
/// Поворот в радианах в секунду: на скорости шире.
const SLOW_TURN: f64 = 9.0;
const FAST_TURN: f64 = 3.6;
/// Круче этого угла самокат сначала тормозит.
const SHARP: f64 = 2.0;
const CRAWL: f64 = 1.5;
const MOST_LEAN: f64 = 0.2;
const LEAN_SHARE: f64 = 0.008;
const LEAN_RATE: f64 = 9.0;

fn slower(speed: f64, by: f64) -> f64 {
    max(0.0, speed - by)
}

/// Самокат едет, куда просят относительно взгляда: разгоняется, поворачивает дугой, катится без газа.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ride {
    /// Куда смотрит руль.
    pub heading: f64,
    /// Наклон в повороте, вправо больше нуля.
    pub lean: f64,
}

impl Ride {
    pub const fn new(heading: f64) -> Self {
        Self { heading, lean: 0.0 }
    }

    /// Поворачивает руль и отвечает, с какой скоростью.
    fn steer(&mut self, wanted: f64, speed: f64, dt: f64) -> f64 {
        let most = lerp(SLOW_TURN, FAST_TURN, clamp(speed / FASTEST, 0.0, 1.0)) * dt;
        let turn = clamp(wrap_angle(wanted - self.heading), -most, most);
        self.heading = wrap_angle(self.heading + turn);
        turn / or(dt, 1.0)
    }

    /// Новая скорость и скорость поворота.
    fn roll(&mut self, body: &Running, yaw: f64, speed: f64, dt: f64) -> (f64, f64) {
        let push = min(1.0, hypot(&[body.side, body.forward]));
        if push < 0.05 {
            return (slower(speed, ROLL_ON * dt), 0.0);
        }
        let wanted = yaw + atan2(body.side, body.forward);
        if wrap_angle(wanted - self.heading).abs() > SHARP {
            if speed > CRAWL {
                return (slower(speed, BRAKE * dt), 0.0);
            }
            self.heading = wrap_angle(wanted);
        }
        let top = if body.forward < 0.0 { BACKWARDS } else { FASTEST } * push;
        let turning = self.steer(wanted, speed, dt);
        let speed = if speed > top { max(top, slower(speed, BRAKE * dt)) } else { min(top, speed + SPEED_UP * dt) };
        (speed, turning)
    }

    /// Скорость через `dt`.
    pub fn go(&mut self, body: &Running, yaw: f64, dt: f64) -> [f64; 2] {
        let [vx, vy] = body.velocity;
        let speed = hypot(&[vx, vy]);
        if speed > CRAWL {
            self.heading = atan2(vx, vy);
        }
        if body.is_in_air {
            return [vx, vy];
        }
        let (speed, turning) = self.roll(body, yaw, speed, dt);
        let lean = clamp(turning * speed * LEAN_SHARE, -MOST_LEAN, MOST_LEAN);
        self.lean = lerp(self.lean, lean, approach(dt, LEAN_RATE));
        [sin(self.heading) * speed, cos(self.heading) * speed]
    }
}
