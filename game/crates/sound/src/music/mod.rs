//! Музыка: в бою по кругу и этапу, в спокойное время короткие случайные мелодии.

mod player;
mod radio;
mod score;

use shared::random::Random;

pub use self::player::{MusicOut, Player};
pub use self::radio::{BATTLE_PAUSES, CITY_PAUSES, LONGEST, Pauses, Radio};
pub use self::score::{BattleFacts, BattlePhase, Choice, Circle, Ending, Tune, choose_for_battle, pieces_ahead};
use crate::city::CitySound;

/// Связь моргнула: сколько миллисекунд музыка этого не замечает.
const PATIENCE: f64 = 6000.0;

pub struct Music {
    player: Player,
    radio: Radio,
    heard_at: f64,
}

impl Music {
    pub fn new(is_battle: bool) -> Self {
        Self { player: Player::default(), radio: Radio::new(if is_battle { BATTLE_PAUSES } else { CITY_PAUSES }), heard_at: 0.0 }
    }

    /// Кадр спокойного города; время в миллисекундах.
    /// Меняет паузы города на паузы боя или обратно. Что играло, доиграет и стихнет само.
    pub fn retune(&mut self, is_battle: bool) {
        self.radio = Radio::new(if is_battle { BATTLE_PAUSES } else { CITY_PAUSES });
    }

    pub fn step_city(&mut self, city: &CitySound, now: f64, is_wanted: bool, random: &mut dyn Random) {
        if let Some(out) = out_of(city) {
            let tune = self.radio.step(now, if is_wanted { 0.0 } else { f64::INFINITY }, random);
            self.player.step(&out, tune, &[], false);
        }
    }

    /// Кадр боя: `facts` есть, пока есть связь с сервером, `place` это место игрока, когда бой для него кончился.
    pub fn step_battle(&mut self, city: &CitySound, now: f64, facts: Option<&BattleFacts>, place: Option<u32>, random: &mut dyn Random) {
        let Some(out) = out_of(city) else { return };
        let Some(facts) = facts else {
            if now - self.heard_at > PATIENCE {
                self.player.step(&out, None, &[], false);
            }
            return;
        };
        self.heard_at = now;
        let Choice { play, room } = choose_for_battle(facts);
        let calm = self.radio.step(now, room, random);
        self.player.step(&out, play.or(calm), &pieces_ahead(facts), room > 0.0 || place == Some(1));
    }
}

fn out_of(city: &CitySound) -> Option<MusicOut<'_>> {
    Some(MusicOut { context: city.context()?, output: &city.buses()?.music, files: city.files()? })
}
