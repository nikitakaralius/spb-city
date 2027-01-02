use shared::js::{clamp, pow};

/// Сколько секунд бега подряд и сколько отдыха до полных сил. Рывок быстрее бега и тратит силы быстрее.
const RUN_TIME: f64 = 13.0;
const REST_TIME: f64 = 6.0;
const CATCH_BREATH: f64 = 0.7;
/// Выдохся: побежит снова, только когда вернётся эта доля сил.
const ENOUGH: f64 = 0.3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Exertion {
    Jump,
    Slide,
}

/// Силы игрока.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stamina {
    /// Доля от 0 до 1.
    pub left: f64,
    pub is_tired: bool,
    pause: f64,
}

impl Default for Stamina {
    fn default() -> Self {
        Self { left: 1.0, is_tired: false, pause: 0.0 }
    }
}

impl Stamina {
    fn take(&mut self, share: f64) {
        self.left = clamp(self.left - share, 0.0, 1.0);
        self.pause = CATCH_BREATH;
        self.is_tired |= self.left == 0.0;
    }

    pub fn spend(&mut self, exertion: Exertion) {
        self.take(match exertion {
            Exertion::Jump => 0.05,
            Exertion::Slide => 0.08,
        });
    }

    /// `effort`: 0 не бежит, 1 бежит обычным бегом, больше 1 делает рывок.
    pub fn step(&mut self, effort: f64, dt: f64) {
        if effort > 0.0 {
            return self.take(pow(effort, 2.0) * dt / RUN_TIME);
        }
        self.pause -= dt;
        if self.pause > 0.0 {
            return;
        }
        self.left = clamp(self.left + dt / REST_TIME, 0.0, 1.0);
        self.is_tired &= self.left < ENOUGH;
    }
}
