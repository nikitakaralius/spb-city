//! Как ноги игрока влияют на оружие.

use shared::motion::Stance;

use super::catalog::v;
use super::projection::Placing;

/// Ноги игрока; доли от 0 до 1, `lowered`: на сколько метров опустился.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Footing {
    pub stance: Stance,
    pub crouched: f64,
    pub sliding: f64,
    pub lowered: f64,
}

const SLIDING: Placing = Placing::new(v(-0.025, 0.012, 0.02), v(0.03, 0.05, 0.34));
const CROUCHED: Placing = Placing::new(v(-0.02, 0.01, 0.016), v(0.02, 0.04, 0.3));
const STEADY: f64 = 0.3;
const SMOOTH_RIDE: f64 = 0.65;
const ON_WHEELS: f64 = 0.55;

impl Footing {
    /// В приседе и подкате оружие завалено набок и ближе к груди.
    pub fn lean(&self, Placing { shift, turn }: Placing) -> Placing {
        let Self { crouched, sliding, .. } = *self;
        let share = |low: f64, slide: f64| low * crouched * (1.0 - sliding) + slide * sliding;
        let [low_shift, slide_shift] = [CROUCHED.shift, SLIDING.shift];
        let [low_turn, slide_turn] = [CROUCHED.turn, SLIDING.turn];
        Placing {
            shift: shift + v(share(low_shift.x, slide_shift.x), share(low_shift.y, slide_shift.y), share(low_shift.z, slide_shift.z)),
            turn: turn + v(share(low_turn.x, slide_turn.x), share(low_turn.y, slide_turn.y), share(low_turn.z, slide_turn.z)),
        }
    }

    /// Из приседа разброс меньше.
    pub fn steadiness(&self) -> f64 {
        1.0 - STEADY * self.crouched
    }

    /// В подкате и на самокате руки качает слабее, чем на бегу с той же скоростью.
    pub fn shaky_speed(&self, speed: f64) -> f64 {
        speed * if self.stance == Stance::Ride { ON_WHEELS } else { 1.0 - SMOOTH_RIDE * self.sliding }
    }

    /// На самокате стреляют только от бедра.
    pub fn can_aim(&self) -> bool {
        self.stance != Stance::Ride
    }
}
