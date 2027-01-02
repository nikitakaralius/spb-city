use shared::js;
use shared::random::Random;

use super::mix::Rolling;
use super::sound::{CarSound, HeardDrive};
use crate::city::CitySound;

/// Машина игрока в этом кадре.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Driving {
    /// Игрок за рулём.
    pub on: bool,
    pub rpm: f64,
    pub throttle: f64,
    pub speed: f64,
    pub side_speed: f64,
    pub braking: bool,
    /// Как скользят оси и буксуют колёса.
    pub slip_front: f64,
    pub slip_rear: f64,
    pub spin: f64,
    /// Мокрая дорога, от 0 до 1.
    pub wet: f64,
    pub honk: bool,
    pub inside: bool,
    /// Переключения передач с прошлого кадра: вверх или вниз.
    pub shifts: Vec<bool>,
}

/// Передаёт состояние машины её звуку. Сам звук создаётся, когда игра впервые включила свой.
#[derive(Default)]
pub struct CarVoice {
    sound: Option<CarSound>,
    handbrake: bool,
}

impl CarVoice {
    pub fn hold_handbrake(&mut self, held: bool, random: &mut dyn Random) {
        if held
            && !self.handbrake
            && let Some(sound) = &self.sound
        {
            sound.handbrake(random);
        }
        self.handbrake = held;
    }

    fn describe(&self, car: &Driving) -> HeardDrive {
        let drift = if self.handbrake { car.slip_rear / 0.6 } else { js::clamp((car.side_speed.abs() - 2.2) / 3.0, 0.0, 1.0) };
        let rolling = Rolling {
            speed: js::hypot(&[car.speed, car.side_speed]),
            slide: js::max(car.slip_front, drift),
            spin: car.spin,
            braking: car.braking,
            wet: car.wet,
        };
        HeardDrive { rolling, rpm: car.rpm, load: car.throttle, honk: car.honk, inside: car.inside }
    }

    pub fn play(&mut self, city: &CitySound, car: &Driving, dt: f64, random: &mut dyn Random) {
        let is_on = city.is_on();
        if let (true, None, Some(context), Some(output), Some(files)) = (is_on, &self.sound, city.context(), city.world(), city.files()) {
            self.sound = Some(CarSound::new(context, output, files));
        }
        let heard = self.describe(car);
        let Some(sound) = &mut self.sound else { return };
        if !car.on {
            sound.stop();
        }
        if dt == 0.0 || !is_on || !car.on {
            return sound.mute();
        }
        sound.start(random);
        for &is_up in &car.shifts {
            sound.shift(is_up, random);
        }
        sound.update(&heard);
    }
}
