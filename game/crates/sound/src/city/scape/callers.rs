use shared::js;
use shared::random::Random;

use super::mood::SoundPlace;

/// Одиночный голос города.
#[derive(Clone, Copy, Debug)]
pub struct Caller {
    pub files: &'static [&'static str],
    pub level: f64,
    /// Пауза в секундах, самая короткая и самая длинная.
    pub every: (f64, f64),
    /// Откуда слышно, метры.
    pub distance: (f64, f64),
    /// Насколько здесь ему место, от 0 до 1.
    pub chance: fn(&SoundPlace) -> f64,
}

pub const CALLERS: [Caller; 7] = [
    Caller {
        files: &["gull-1", "gull-2", "gull-3", "gull-4"],
        level: 0.5,
        every: (4.0, 16.0),
        distance: (15.0, 90.0),
        chance: |place| if place.winter || place.night { 0.0 } else { place.water },
    },
    Caller {
        files: &["crow-1", "crow-2", "crow-3"],
        level: 0.4,
        every: (14.0, 50.0),
        distance: (20.0, 80.0),
        chance: |place| if place.night { 0.0 } else { js::max(place.green, place.space.yard * 0.6) },
    },
    Caller {
        files: &["sparrow-1", "sparrow-2", "sparrow-3"],
        level: 0.3,
        every: (5.0, 18.0),
        distance: (6.0, 30.0),
        chance: |place| if place.night || place.winter || place.rain > 0.3 { 0.0 } else { js::max(place.green, place.space.yard * 0.8) },
    },
    Caller {
        files: &["dog-1", "dog-2"],
        level: 0.4,
        every: (18.0, 70.0),
        distance: (40.0, 160.0),
        chance: |place| {
            if place.rain > 0.4 {
                0.0
            } else if place.night {
                1.0
            } else {
                place.space.yard * 0.3
            }
        },
    },
    Caller {
        files: &["siren"],
        level: 0.5,
        every: (90.0, 300.0),
        distance: (250.0, 500.0),
        chance: |place| if place.night { 1.0 } else { 0.3 + 0.5 * place.road },
    },
    Caller {
        files: &["ship"],
        level: 0.7,
        every: (60.0, 200.0),
        distance: (200.0, 600.0),
        chance: |place| if place.winter { 0.0 } else { place.water },
    },
    Caller {
        files: &["door-1", "door-2", "door-3"],
        level: 0.45,
        every: (14.0, 60.0),
        distance: (10.0, 35.0),
        chance: |place| place.space.yard,
    },
];

const TOO_HIGH: f64 = 80.0;

/// Считает паузы: чем меньше голосу тут места, тем реже он кричит.
pub struct Roll<'callers> {
    callers: &'callers [Caller],
    left: Vec<f64>,
}

impl<'callers> Roll<'callers> {
    pub fn new(callers: &'callers [Caller], random: &mut dyn Random) -> Self {
        Self { callers, left: callers.iter().map(|caller| random.between(caller.every.0, caller.every.1)).collect() }
    }

    /// Кто подал голос в этот раз.
    pub fn step(&mut self, dt: f64, place: &SoundPlace, random: &mut dyn Random) -> Vec<&'callers Caller> {
        if place.height > TOO_HIGH {
            return Vec::new();
        }
        let mut heard = Vec::new();
        for (caller, left) in self.callers.iter().zip(&mut self.left) {
            *left -= dt * (caller.chance)(place);
            if *left <= 0.0 {
                *left = random.between(caller.every.0, caller.every.1);
                heard.push(caller);
            }
        }
        heard
    }
}
