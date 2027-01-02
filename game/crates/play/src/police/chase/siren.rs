use shared::js::{cos, hypot, max, sin};
use shared::math::clamp;

const HEARD: f64 = 300.0;
const EVERY: f64 = 0.12;

/// Как слышно сирену ближайшей машины.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SirenSound {
    pub distance: f64,
    /// Слева -1, справа 1.
    pub side: f64,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Siren {
    wait: f64,
}

/// Кто слушает: место и взгляд.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ear {
    pub x: f64,
    pub y: f64,
    pub yaw: f64,
}

/// Места машин и расстояния до них, ближние первые.
pub fn nearest_first(ear: Ear, places: impl Iterator<Item = [f64; 2]>) -> Vec<([f64; 2], f64)> {
    let mut cars: Vec<_> = places.map(|[x, y]| ([x, y], hypot(&[x - ear.x, y - ear.y]))).collect();
    cars.sort_by(|one, two| one.1.total_cmp(&two.1));
    cars
}

/// Откуда светят две ближайшие машины, в осях сцены.
pub fn lights_of(ear: Ear, places: impl Iterator<Item = [f64; 2]>) -> Option<[[f64; 2]; 2]> {
    let nearest = nearest_first(ear, places);
    let one = nearest.first()?;
    let two = nearest.get(1).unwrap_or(one);
    Some([one, two].map(|([x, y], _)| [*x, -y]))
}

impl Siren {
    pub fn step(&mut self, ear: Ear, is_alarmed: bool, places: impl Iterator<Item = [f64; 2]>, dt: f64) -> Option<SirenSound> {
        self.wait -= dt;
        if self.wait > 0.0 {
            return None;
        }
        self.wait = EVERY;
        let (place, away) = *nearest_first(ear, places).first()?;
        if !is_alarmed || away > HEARD {
            return None;
        }
        let (dx, dy) = (place[0] - ear.x, place[1] - ear.y);
        let side = clamp((dx * cos(ear.yaw) - dy * sin(ear.yaw)) / max(4.0, away), -0.8, 0.8);
        Some(SirenSound { distance: 18.0 + away, side })
    }
}
