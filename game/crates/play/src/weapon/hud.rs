//! Что об оружии видно на экране. Как это нарисовать, решает ящик окна.

use super::kits::Kits;
use super::magazine::Rounds;
use super::names::WeaponName;

const IDLE_AFTER: f64 = 2500.0;

/// Счётчик патронов.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Counter {
    pub rounds: Rounds,
    pub capacity: u32,
    pub is_reloading: bool,
}

impl Counter {
    pub fn is_low(&self) -> bool {
        f64::from(self.rounds.loaded) <= f64::from(self.capacity) * 0.25
    }

    pub const fn is_out(&self) -> bool {
        self.rounds.reserve == 0
    }
}

/// Список оружия.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArmsList {
    pub slots: Vec<Option<WeaponName>>,
    pub held: Option<WeaponName>,
    /// Давно не меняли: список побледнел.
    pub is_idle: bool,
}

/// Метка ближайшего ящика: где на экране, в точках, и сколько до него метров.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CrateMark {
    pub name: WeaponName,
    pub at: [f64; 2],
    pub distance: f64,
}

/// Строка под прицелом. `is_ready`: находку можно взять, иначе это просто новость.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LootLine {
    pub text: String,
    pub is_ready: bool,
}

/// Перекрестье: видимость и отступ штрихов от середины в точках.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Crosshair {
    pub opacity: f64,
    pub gap: f64,
}

/// Экран оружия целиком.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Hud {
    /// Оружие в руках: видны его холст и перекрестье.
    pub is_armed: bool,
    pub crosshair: Crosshair,
    pub arms: Option<ArmsList>,
    /// Напоминание про модули. `true`: для этого оружия есть новая находка.
    pub fit: Option<bool>,
    /// Только в бою.
    pub kits: Option<Kits>,
    pub counter: Option<Counter>,
    pub mark: Option<CrateMark>,
    pub loot: Option<LootLine>,
    shown: Option<(Vec<Option<WeaponName>>, Option<WeaponName>)>,
    changed_at: f64,
}

impl Hud {
    /// Список, который побледнеет, если его давно не меняли.
    pub(super) fn show_list(&mut self, is_visible: bool, slots: &[Option<WeaponName>], held: Option<WeaponName>, now: f64) {
        let is_same = self.shown.as_ref().is_some_and(|(shown, name)| shown == slots && *name == held);
        if !is_same {
            self.shown = Some((slots.to_vec(), held));
            self.changed_at = now;
        }
        self.arms = is_visible.then(|| ArmsList { slots: slots.to_vec(), held, is_idle: now - self.changed_at > IDLE_AFTER });
    }
}
