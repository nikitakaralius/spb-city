use shared::random::Random;

use super::score::Tune;

/// Через сколько миллисекунд сыграть первую и какие паузы между остальными.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pauses {
    pub first: (f64, f64),
    pub pause: (f64, f64),
}

pub const CITY_PAUSES: Pauses = Pauses { first: (40_000.0, 90_000.0), pause: (150_000.0, 330_000.0) };
pub const BATTLE_PAUSES: Pauses = Pauses { first: (6000.0, 30_000.0), pause: (90_000.0, 180_000.0) };
pub const LONGEST: f64 = 40_000.0;
/// Запас на загрузку: мелодия кончается сама, её не обрывают по часам.
const SLACK: f64 = 8.0;

const fn lull(pieces: &'static [&'static str; 1], step: f64) -> Tune {
    Tune { name: pieces[0], pieces, step, level: 0.36, fade: 9.0, once: true, ending: None }
}

const LULLS: [Tune; 5] =
    [lull(&["lull-1"], 33.8), lull(&["lull-2"], 35.2), lull(&["lull-3"], 39.1), lull(&["lull-4"], 24.8), lull(&["lull-5"], 31.2)];

/// Короткая музыка, которая время от времени звучит сама, а потом надолго замолкает.
pub struct Radio {
    pauses: Pauses,
    next: Option<f64>,
    last: Option<usize>,
    playing: Option<(Tune, f64)>,
}

impl Radio {
    pub const fn new(pauses: Pauses) -> Self {
        Self { pauses, next: None, last: None, playing: None }
    }

    fn choose(&mut self, random: &mut dyn Random) -> Tune {
        let others: Vec<usize> = (0..LULLS.len()).filter(|&index| Some(index) != self.last).collect();
        let index = others[(random.unit() * others.len() as f64) as usize];
        self.last = Some(index);
        LULLS[index]
    }

    /// `room` говорит, сколько ещё будет спокойно, 0 обрывает музыку.
    pub fn step(&mut self, now: f64, room: f64, random: &mut dyn Random) -> Option<Tune> {
        if self.playing.is_some_and(|(_, until)| room <= 0.0 || now >= until) {
            self.playing = None;
            self.next = Some(now + random.between(self.pauses.pause.0, self.pauses.pause.1));
        }
        if self.playing.is_some() || room <= 0.0 {
            return self.playing.map(|(tune, _)| tune);
        }
        let next = *self.next.get_or_insert_with(|| now + random.between(self.pauses.first.0, self.pauses.first.1));
        if now < next || room < LONGEST {
            return None;
        }
        let tune = self.choose(random);
        self.playing = Some((tune, now + (tune.step + SLACK) * 1000.0));
        Some(tune)
    }
}
