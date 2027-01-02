use shared::js::exp;

const LYING: f64 = 0.35;
const TILT: f64 = 1.2;
const SPEED: f64 = 6.0;

/// Взгляд убитого опускается к земле и заваливается набок.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct FallCamera {
    fallen: f64,
}

impl FallCamera {
    pub fn fallen(&self) -> f64 {
        self.fallen
    }

    pub fn step(&mut self, dt: f64, is_dead: bool) {
        self.fallen = if is_dead { self.fallen + (1.0 - self.fallen) * (1.0 - exp(-dt * SPEED)) } else { 0.0 };
    }

    pub fn apply(&self, ground: f64, height: f64, roll: f64) -> (f64, f64) {
        (height + (ground + LYING - height) * self.fallen, roll + self.fallen * TILT)
    }
}
