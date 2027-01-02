//! Насколько движение сбивает руки.

use shared::js;
use shared::motion::approach;

/// Как движется игрок.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Movement {
    /// м/с
    pub speed: f64,
    pub air: bool,
}

const WALK_SPEED: f64 = 4.2;
const FASTEST: f64 = 1.5;
/// Столько секунд после торможения руки ещё не успокаиваются: на разворот в стрейфе уходит меньше.
const SETTLES_AFTER: f64 = 0.3;

fn follow(value: f64, target: f64, [opens, calms]: [f64; 2], dt: f64) -> f64 {
    value + (target - value) * approach(dt, if target > value { opens } else { calms })
}

/// Сбивает сразу, проходит не сразу: на развороте в стрейфе и после прыжка точность не возвращается.
#[derive(Clone, Debug, Default)]
pub struct Unsteady {
    pub moving: f64,
    pub flying: f64,
    slowed: f64,
}

impl Unsteady {
    pub fn step(&mut self, dt: f64, Movement { speed, air }: Movement) {
        let wanted = js::min(FASTEST, speed / WALK_SPEED);
        self.slowed = if wanted < self.moving { self.slowed + dt } else { 0.0 };
        if self.slowed == 0.0 || self.slowed > SETTLES_AFTER {
            self.moving = follow(self.moving, wanted, [14.0, 6.0], dt);
        }
        self.flying = follow(self.flying, if air { 1.0 } else { 0.0 }, [30.0, 4.0], dt);
    }
}
