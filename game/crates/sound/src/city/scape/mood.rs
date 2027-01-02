use shared::js;

use crate::city::space::{OPEN, Space};

const SILENT_HEIGHT: f64 = 250.0;
/// Даже вдали от дорог слышно, что вокруг город, а на площади кто-то гуляет.
const FAR_CITY: f64 = 0.22;
const STROLLERS: f64 = 0.4;

/// Что вокруг игрока.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SoundPlace {
    /// Сколько вокруг воды, деревьев и дороги, от 0 до 1.
    pub water: f64,
    pub green: f64,
    pub road: f64,
    pub rain: f64,
    pub winter: bool,
    pub night: bool,
    pub height: f64,
    /// Своя скорость в полёте и на катере, м/с.
    pub speed: f64,
    pub space: Space,
}

impl Default for SoundPlace {
    fn default() -> Self {
        Self { water: 0.0, green: 0.0, road: 0.0, rain: 0.0, winter: false, night: false, height: 0.0, speed: 0.0, space: OPEN }
    }
}

/// Фоновая запись.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bed {
    Avenue,
    People,
    Yard,
    Quay,
    Park,
    Night,
    Rain,
    Wind,
}

/// Какой фон слышен в этом месте, громкость каждой записи от 0 до 1.
pub fn bed_levels(place: &SoundPlace) -> [(Bed, f64); 8] {
    let &SoundPlace { water, green, road, rain, winter, night, height, speed, space } = place;
    let clamp01 = |value: f64| js::clamp(value, 0.0, 1.0);
    let is_hall = space.hall != 0.0;
    let low = 1.0 - clamp01(height / SILENT_HEIGHT);
    let enclosed = space.yard;
    let busy = road * (1.0 - 0.85 * enclosed) * if night { 0.35 } else { 1.0 };
    let asleep = winter || night || rain > 0.4;
    let unless = |silent: bool, level: f64| if silent { 0.0 } else { level };
    let breeze = if winter { 0.3 * space.open } else { 0.12 * water };
    [
        (Bed::Avenue, low * js::max(busy, FAR_CITY * (1.0 - enclosed)) * if winter { 0.75 } else { 1.0 }),
        (
            Bed::People,
            unless(
                asleep,
                low * (1.0 - water * 0.7) * js::max(busy * (0.35 + 0.65 * space.street), STROLLERS * (1.0 - enclosed) * (1.0 - green)),
            ),
        ),
        (Bed::Yard, unless(night || rain > 0.4, low * enclosed * if winter { 0.4 } else { 1.0 })),
        (Bed::Quay, unless(winter, low * clamp01(water * 1.4 - 0.2))),
        (Bed::Park, unless(asleep, low * clamp01(green * 1.5 - 0.3) * (1.0 - 0.6 * road))),
        (Bed::Night, unless(!night, low * (1.0 - 0.6 * busy) * if winter { 0.6 } else { 1.0 })),
        (Bed::Rain, unless(is_hall, rain * (0.35 + 0.65 * low))),
        (Bed::Wind, unless(is_hall, clamp01([rain * 0.35, breeze, speed / 45.0].into_iter().fold(height / 90.0, js::max)))),
    ]
}
