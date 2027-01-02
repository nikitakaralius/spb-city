//! Удары и визг шин так, как их слышит игрок.

use shared::js;
use shared::random::Random;

use super::crash::{CrashSound, Earshot};
use crate::city::CitySound;

const REPEAT_PAUSE: f64 = 110.0;

/// Где стоит и куда смотрит игрок.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Listener {
    pub x: f64,
    pub y: f64,
    pub yaw: f64,
}

/// Битая машина, которую ещё несёт.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SlidingBody {
    pub x: f64,
    pub y: f64,
    pub yaw: f64,
    pub vx: f64,
    pub vy: f64,
    /// Вращение, радианы в секунду.
    pub turn: f64,
    pub awake: bool,
}

impl Listener {
    pub fn hear(&self, x: f64, y: f64) -> Earshot {
        let (dx, dy) = (x - self.x, y - self.y);
        let distance = js::hypot(&[dx, dy]);
        Earshot {
            nearness: 1.0 / (1.0 + js::pow(js::max(0.0, distance - 4.0) / 16.0, 1.5)),
            side: if distance < 2.0 { 0.0 } else { (dx * js::cos(self.yaw) - dy * js::sin(self.yaw)) / distance },
        }
    }
}

impl SlidingBody {
    fn skid_strength(&self) -> f64 {
        let sideways = (self.vx * js::cos(self.yaw) - self.vy * js::sin(self.yaw)).abs() + self.turn.abs() * 1.2;
        js::clamp((sideways - 1.0) / 7.0, 0.0, 1.0)
    }
}

#[derive(Default)]
pub struct CrashNoise {
    sound: Option<CrashSound>,
    last_time: f64,
    last_power: f64,
}

impl CrashNoise {
    fn speaker(&mut self, city: &CitySound) -> Option<&mut CrashSound> {
        let (true, Some(context), Some(output), Some(files)) = (city.is_on(), city.context(), city.world(), city.files()) else {
            return None;
        };
        Some(self.sound.get_or_insert_with(|| CrashSound::new(context, output, files)))
    }

    /// Удар в этом месте; время в миллисекундах.
    pub fn crunch(&mut self, city: &CitySound, listener: &Listener, (x, y): (f64, f64), strength: f64, now: f64, random: &mut dyn Random) {
        let power = js::clamp((strength - 1.0) / 14.0, 0.04, 1.0);
        if now - self.last_time < REPEAT_PAUSE && power < self.last_power * 1.4 {
            return;
        }
        let place = listener.hear(x, y);
        if place.nearness < 0.03 {
            return;
        }
        (self.last_time, self.last_power) = (now, power);
        if let Some(sound) = self.speaker(city) {
            sound.hit(power, place, random);
        }
    }

    /// Визг шин самой громкой из битых машин; `winter` от 0 до 1.
    pub fn squeal(&mut self, city: &CitySound, listener: &Listener, bodies: &[SlidingBody], winter: f64) {
        let loudest = bodies
            .iter()
            .filter(|body| body.awake)
            .map(|body| body.skid_strength() * listener.hear(body.x, body.y).nearness)
            .fold(0.0, js::max);
        if (loudest != 0.0 || self.sound.is_some())
            && let Some(sound) = self.speaker(city)
        {
            sound.skid(loudest * 0.5 * (1.0 - 0.7 * winter));
        }
    }
}
