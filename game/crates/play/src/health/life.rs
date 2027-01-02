use shared::js::{max, min};

const FULL: f64 = 100.0;
const REST: f64 = 5.0;
const HEALING: f64 = 22.0;
const LINGER: f64 = 1.2;
const DEATH_TIME: f64 = 3.0;
const SHIELD: f64 = 3.0;
const LOW: f64 = 0.35;

/// Скорости удара: до первой не больно, со второй насмерть.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Blow {
    pub safe: f64,
    pub deadly: f64,
}

pub const FALL: Blow = Blow { safe: 10.5, deadly: 20.0 };
pub const CRASH: Blow = Blow { safe: 9.0, deadly: 32.0 };
pub const RUN_OVER: Blow = Blow { safe: 2.0, deadly: 16.0 };

pub fn damage(speed: f64, Blow { safe, deadly }: Blow) -> f64 {
    max(0.0, speed - safe) / (deadly - safe) * FULL
}

/// Запас здоровья: урон, смерть, оживление с короткой защитой и восстановление после отдыха.
#[derive(Clone, Debug, PartialEq)]
pub struct Life {
    pub value: f64,
    /// Секунд с последней раны.
    calm: f64,
    /// Секунд до конца смерти, 0 у живого.
    dead: f64,
    /// Секунд защиты после оживления.
    shield: f64,
    pub cause: String,
    /// Выбыл насовсем.
    is_out: bool,
    /// Своя рана (падение, авария) пока не действует.
    pub is_safe: bool,
    /// Само не растёт, а смерть одна.
    pub is_mortal: bool,
}

/// Полоса здоровья.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LifeBar {
    /// Доля от 0 до 1.
    pub part: f64,
    pub is_low: bool,
    pub is_shown: bool,
}

impl Life {
    pub fn new(is_mortal: bool) -> Self {
        Self { value: FULL, calm: f64::INFINITY, dead: 0.0, shield: 0.0, cause: String::new(), is_out: false, is_safe: false, is_mortal }
    }

    pub fn is_dead(&self) -> bool {
        self.dead > 0.0
    }

    /// Сколько секунд осталось лежать, ноль у живого.
    pub fn dead_time(&self) -> f64 {
        self.dead
    }

    pub fn is_out(&self) -> bool {
        self.is_out
    }

    /// Живой и в игре.
    pub fn has_control(&self) -> bool {
        !self.is_dead() && !self.is_out
    }

    pub fn hurt(&mut self, amount: f64, cause: &str) -> bool {
        if amount <= 0.0 || !self.has_control() || self.is_safe || self.shield > 0.0 {
            return false;
        }
        self.wound(max(0.0, self.value - amount), cause);
        true
    }

    /// Сколько осталось, решил сервер: своя защита уже ни при чём. Отвечает, сколько пропало.
    pub fn drop_to(&mut self, left: f64, cause: &str) -> f64 {
        if !self.has_control() {
            return 0.0;
        }
        let lost = max(0.0, self.value - left);
        self.shield = 0.0;
        self.wound(left, cause);
        lost
    }

    fn wound(&mut self, left: f64, cause: &str) {
        (self.value, self.calm) = (left, 0.0);
        cause.clone_into(&mut self.cause);
        if left == 0.0 {
            self.dead = DEATH_TIME;
        }
    }

    /// После аптечки. Сколько стало, решил сервер.
    pub fn heal(&mut self, left: f64) {
        if self.has_control() {
            self.value = min(FULL, left);
        }
    }

    /// Начало боя: здоровье полное, прошлая смерть забыта.
    pub fn reset(&mut self) {
        *self = Self { is_safe: self.is_safe, ..Self::new(self.is_mortal) };
    }

    /// Отвечает `true` в тот шаг, когда игрок ожил.
    pub fn step(&mut self, dt: f64) -> bool {
        self.calm += dt;
        self.shield = max(0.0, self.shield - dt);
        if self.is_dead() {
            return self.die(dt);
        }
        if !self.is_mortal && self.calm > REST {
            self.value = min(FULL, self.value + HEALING * dt);
        }
        false
    }

    fn die(&mut self, dt: f64) -> bool {
        self.dead = max(0.0, self.dead - dt);
        if self.is_dead() {
            return false;
        }
        self.is_out = self.is_mortal;
        if !self.is_mortal {
            (self.value, self.calm, self.shield) = (FULL, f64::INFINITY, SHIELD);
        }
        !self.is_mortal
    }

    pub fn bar(&self) -> LifeBar {
        let part = self.value / FULL;
        let is_shown = if self.is_mortal { !self.is_out } else { self.value < FULL || self.calm < LINGER };
        LifeBar { part, is_low: part <= LOW, is_shown }
    }
}
