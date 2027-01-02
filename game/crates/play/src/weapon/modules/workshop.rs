//! Стволы, приклады и барабаны.

use super::catalog::{Factors, ModuleOption, ModulePart, Moved, Row, Side, Swap, ViewChange, WeaponChange};
use super::mounts::mount;
use crate::weapon::catalog::{Feeding, v, weapon};
use crate::weapon::names::{Barrel, OptionName, Part, Slot, WeaponName};

use ModulePart::{Detail, Nothing};

/// У короткого цевья рука и рукоять ближе к себе.
const HAND_BACK: f64 = 0.055;

/// Во сколько раз дальше или ближе бьёт ствол другой длины: те же числа в `server/src/weapons.rs`.
const SHORT_REACH: f64 = 0.6;
const LONG_REACH: f64 = 1.9;
const LONG_PELLETS_REACH: f64 = 1.4;

const TO_MUZZLE: Moved = Moved::Slot(Slot::Muzzle);

fn usual_barrel() -> ModuleOption {
    ModuleOption::new(OptionName::Guard, "Штатный", Detail(Part::Guard)).about(&["без минусов"], &[])
}

/// `by`: на сколько метров ближе кончается ствол и всё, что на нём стоит.
fn short_barrel(by: f64, rides: Option<Part>) -> ModuleOption {
    ModuleOption {
        moves: std::iter::once((TO_MUZZLE, by)).chain(rides.map(|part| (Moved::Part(part), by))).collect(),
        weapon: Some(WeaponChange { barrel: Some(Barrel::Short), ..WeaponChange::default() }),
        factors: Factors { aim_time: 0.75, hip: 0.7, pace: 1.04, reach: SHORT_REACH, climb: 1.2, cone: 1.3, ..Factors::PLAIN },
        ..ModuleOption::new(OptionName::Compact, "Короткий", Detail(Part::ShortBarrel))
    }
    .about(&["быстрее вскидывается", "точнее от бедра", "быстрее бег"], &["слабее вдали", "сильнее подбрасывает"])
}

/// `by`: на сколько метров дальше кончается ствол.
fn long_barrel(by: f64, has_pellets: bool, rides: Option<Part>) -> ModuleOption {
    let (reach, cone) = if has_pellets { (LONG_PELLETS_REACH, 0.75) } else { (LONG_REACH, 0.45) };
    ModuleOption {
        moves: std::iter::once((TO_MUZZLE, -by)).chain(rides.map(|part| (Moved::Part(part), -by))).collect(),
        weapon: Some(WeaponChange { barrel: Some(Barrel::Long), ..WeaponChange::default() }),
        factors: Factors { aim_time: 1.25, hip: 1.45, reach, cone, climb: 0.9, pace: 0.96, ..Factors::PLAIN },
        ..ModuleOption::new(OptionName::Marksman, "Длинный", Detail(Part::LongBarrel))
    }
    .about(&["бьёт далеко", "намного точнее"], &["дольше целиться", "хуже от бедра"])
}

fn light_guard(title: &str, part: Part) -> ModuleOption {
    ModuleOption {
        factors: Factors { aim_time: 0.88, climb: 1.12, ..Factors::PLAIN },
        ..ModuleOption::new(OptionName::Light, title, Detail(part))
    }
    .about(&["быстрее вскидывается"], &["сильнее подбрасывает"])
}

/// Какие стволы бывают у оружия.
pub struct Lengths {
    pub short: Option<f64>,
    pub long: f64,
    /// Лёгкое цевьё: название.
    pub light: Option<&'static str>,
    /// Что ещё сидит на конце ствола: деталь едет вместе с ним.
    pub rides: Option<Part>,
    /// Где на оружии место ствола.
    pub at: f64,
}

/// Стволы: штатный, лёгкое цевьё, короткий и длинный.
pub fn barrels(name: WeaponName, Lengths { short, long, light, rides, at }: Lengths) -> Row {
    let options = std::iter::once(usual_barrel())
        .chain(light.map(|title| light_guard(title, Part::Hexagon)))
        .chain(short.map(|by| short_barrel(by, rides)))
        .chain([long_barrel(long, weapon(name).pellets.is_some(), rides)]);
    Row { title: "Ствол", side: Side::Left, at: v(0.0, mount(name).bore.y, at), options: options.collect() }
}

/// У M4 ещё и ствол с глушителем от Honey Badger: у него своё цевьё, рука ближе.
pub fn rifle_barrels() -> Row {
    let grip = weapon(WeaponName::Rifle).grip + v(0.0, 0.0, HAND_BACK);
    let silent = ModuleOption {
        moves: vec![(Moved::Slot(Slot::Grip), HAND_BACK)],
        hides: vec![Slot::Muzzle],
        swaps: vec![Swap {
            from: Part::Irons,
            to: Part::FlipIrons,
            view: ViewChange { sight: Some(v(0.0, 0.062, 0.12)), distance: Some(0.08), zoom: Some(0.2), ..ViewChange::default() },
        }],
        weapon: Some(WeaponChange {
            muzzle: Some(v(0.0, 0.0, -0.31)),
            quiet: true,
            barrel: Some(Barrel::Short),
            feeding: Some(Feeding::swapped(grip, v(-0.004, -0.125, 0.0), Some(v(-0.03, -0.014, 0.065)), 1.0, false)),
            ..WeaponChange::default()
        }),
        factors: Factors { aim_time: 0.82, hip: 0.75, pace: 1.03, reach: SHORT_REACH, flash: 0.1, cone: 1.25, ..Factors::PLAIN },
        ..ModuleOption::new(OptionName::Silent, "С глушителем", Detail(Part::PdwBarrel))
    }
    .about(&["тебя не слышно издалека", "нет вспышки", "быстрее вскидывается"], &["слабее вдали"]);
    Row {
        title: "Ствол",
        side: Side::Left,
        at: v(0.0, 0.0, -0.2),
        options: vec![
            usual_barrel(),
            light_guard("Классика", Part::Classic),
            short_barrel(0.1, None),
            long_barrel(0.144, false, None),
            silent,
        ],
    }
}

fn stock(name: OptionName, part: ModulePart) -> ModuleOption {
    let (title, good, bad, factors): (_, &[_], &[_], _) = match name {
        OptionName::Bare => (
            "Без приклада",
            &["намного быстрее вскидывается", "быстрее бег"],
            &["сильно подбрасывает", "прицел качает"],
            Factors { aim_time: 0.68, hip: 0.85, pace: 1.06, climb: 1.4, kick: 1.35, sway: 1.7, ..Factors::PLAIN },
        ),
        OptionName::Pdw => (
            "Складной",
            &["быстрее вскидывается", "быстрее бег"],
            &["сильнее подбрасывает"],
            Factors { aim_time: 0.84, pace: 1.03, climb: 1.12, kick: 1.1, ..Factors::PLAIN },
        ),
        _ => (
            "Тяжёлый",
            &["прицел почти не качает", "меньше отдача"],
            &["дольше целиться", "медленнее бег"],
            Factors { sway: 0.55, climb: 0.8, kick: 0.8, aim_time: 1.18, pace: 0.96, ..Factors::PLAIN },
        ),
    };
    ModuleOption { factors, ..ModuleOption::new(name, title, part) }.about(good, bad)
}

/// Приклады: штатный и какие ещё подходят. Без приклада деталь есть не у всех: от коробки просто ничего не торчит.
pub fn stocks(name: WeaponName, others: &[(OptionName, ModulePart)]) -> Row {
    let usual = ModuleOption::new(OptionName::Stock, "Штатный", Detail(Part::Stock)).about(&["без минусов"], &[]);
    let options = std::iter::once(usual).chain(others.iter().map(|&(kind, part)| stock(kind, part)));
    Row { title: "Приклад", side: Side::Right, at: v(0.0, mount(name).bore.y, 0.27), options: options.collect() }
}

/// Пистолет находят без приклада, а с ним он почти карабин.
pub fn pistol_stocks() -> Row {
    let folding = ModuleOption {
        factors: Factors { sway: 0.5, climb: 0.55, kick: 0.6, cone: 0.7, aim_time: 1.35, pace: 0.95, ..Factors::PLAIN },
        ..ModuleOption::new(OptionName::Steady, "Складной", Detail(Part::SteadyStock))
    };
    Row {
        title: "Приклад",
        side: Side::Right,
        at: v(0.0, 0.01, 0.12),
        options: vec![
            ModuleOption::new(OptionName::Empty, "Без приклада", Nothing).about(&["без минусов"], &[]),
            folding.about(&["прицел почти не качает", "намного меньше отдача"], &["дольше целиться", "медленнее бег"]),
        ],
    }
}

pub fn drum(count: u32, title: &str) -> ModuleOption {
    ModuleOption {
        is_magazine: true,
        weapon: Some(WeaponChange { capacity: Some(count), ..WeaponChange::default() }),
        factors: Factors { reload: 1.85, aim_time: 1.45, pace: 0.85, climb: 0.85, kick: 0.85, ..Factors::PLAIN },
        ..ModuleOption::new(OptionName::Drum, format!("{title} на {count}"), Detail(Part::DrumMagazine))
    }
    .about(&["стреляешь без остановки", "меньше подбрасывает"], &["намного медленнее бег", "очень долго перезаряжать", "дольше целиться"])
}
