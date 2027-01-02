//! Ряды модулей каждого оружия. Первый в каждом ряду стоит с самого начала: оружие находят голым.

use std::ops::MulAssign;
use std::sync::LazyLock;

use indexmap::IndexMap;
use shared::math::Vec3;

use super::options::{IronsPlace, OwnMuzzle, bipods, grips, lasers, magazines, muzzles, sights, tube_shells};
use super::rounds::foreign_rounds;
use super::sights::SightKind;
use super::workshop::{Lengths, barrels, drum, pistol_stocks, rifle_barrels, stocks};
use crate::weapon::aim::{AimView, Lens, Reticle};
use crate::weapon::catalog::{BoltCycle, Feeding, Smoke, Weapon, v};
use crate::weapon::names::{Barrel, Caliber, OptionName, Part, Slot, WeaponName};

/// Во сколько раз модуль меняет оружие.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Factors {
    /// Увод взгляда.
    pub climb: f64,
    /// Толчок оружия.
    pub kick: f64,
    /// Разброс в прицеле.
    pub cone: f64,
    /// Разброс от бедра.
    pub hip: f64,
    /// Качание прицела.
    pub sway: f64,
    pub flash: f64,
    pub aim_time: f64,
    pub reload: f64,
    /// Скорость бега.
    pub pace: f64,
    /// Дальность полного урона.
    pub reach: f64,
}

impl Factors {
    pub const PLAIN: Self =
        Self { climb: 1.0, kick: 1.0, cone: 1.0, hip: 1.0, sway: 1.0, flash: 1.0, aim_time: 1.0, reload: 1.0, pace: 1.0, reach: 1.0 };
}

impl Default for Factors {
    fn default() -> Self {
        Self::PLAIN
    }
}

impl MulAssign for Factors {
    fn mul_assign(&mut self, other: Self) {
        self.climb *= other.climb;
        self.kick *= other.kick;
        self.cone *= other.cone;
        self.hip *= other.hip;
        self.sway *= other.sway;
        self.flash *= other.flash;
        self.aim_time *= other.aim_time;
        self.reload *= other.reload;
        self.pace *= other.pace;
        self.reach *= other.reach;
    }
}

/// Что модуль меняет в прицеливании. Пустое остаётся прежним.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ViewChange {
    pub sight: Option<Vec3>,
    pub window: Option<[f64; 2]>,
    pub distance: Option<f64>,
    pub zoom: Option<f64>,
    pub kick: Option<f64>,
    pub reticle: Option<Option<Reticle>>,
    pub lens: Option<Option<Lens>>,
}

impl ViewChange {
    pub fn apply(&self, view: &mut AimView) {
        let Self { sight, window, distance, zoom, kick, reticle, lens } = *self;
        *view = AimView {
            sight: sight.unwrap_or(view.sight),
            window: window.unwrap_or(view.window),
            distance: distance.unwrap_or(view.distance),
            time: view.time,
            zoom: zoom.unwrap_or(view.zoom),
            kick: kick.unwrap_or(view.kick),
            reticle: reticle.unwrap_or(view.reticle),
            lens: lens.unwrap_or(view.lens),
        };
    }
}

/// Что модуль меняет в самом оружии. Пустое остаётся прежним.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WeaponChange {
    pub automatic: Option<bool>,
    pub interval: Option<f64>,
    pub damage: Option<f64>,
    pub range: Option<f64>,
    pub falloff: Option<[f64; 3]>,
    pub capacity: Option<u32>,
    /// Вместо дроби одна пуля.
    pub single: bool,
    pub cycle: Option<BoltCycle>,
    pub muzzle: Option<Vec3>,
    pub toss: Option<f64>,
    pub smoke: Option<Smoke>,
    pub punch: Option<f64>,
    pub force: Option<f64>,
    pub feeding: Option<Feeding>,
    pub quiet: bool,
    pub voice: Option<WeaponName>,
    pub caliber: Option<Caliber>,
    pub barrel: Option<Barrel>,
}

impl WeaponChange {
    pub fn apply(&self, weapon: &mut Weapon) {
        let base = *weapon;
        let Feeding { grip, grab, reload } = self.feeding.unwrap_or(Feeding { grip: base.grip, grab: base.grab, reload: base.reload });
        *weapon = Weapon {
            automatic: self.automatic.unwrap_or(base.automatic),
            interval: self.interval.unwrap_or(base.interval),
            damage: self.damage.unwrap_or(base.damage),
            range: self.range.or(base.range),
            falloff: self.falloff.unwrap_or(base.falloff),
            capacity: self.capacity.unwrap_or(base.capacity),
            pellets: base.pellets.filter(|_| !self.single),
            cycle: self.cycle.or(base.cycle),
            muzzle: self.muzzle.unwrap_or(base.muzzle),
            toss: self.toss.unwrap_or(base.toss),
            smoke: self.smoke.unwrap_or(base.smoke),
            punch: self.punch.unwrap_or(base.punch),
            force: self.force.unwrap_or(base.force),
            grip,
            grab,
            reload,
            quiet: self.quiet || base.quiet,
            voice: self.voice.or(base.voice),
            caliber: self.caliber.or(base.caliber),
            barrel: self.barrel.or(base.barrel),
            ..base
        };
    }
}

/// Чем модуль нарисован.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ModulePart {
    /// Он часть самого оружия.
    #[default]
    BuiltIn,
    /// Модуля нет.
    Nothing,
    Detail(Part),
}

impl ModulePart {
    pub const fn detail(self) -> Option<Part> {
        match self {
            Self::Detail(part) => Some(part),
            Self::BuiltIn | Self::Nothing => None,
        }
    }
}

/// Деталь самого оружия для значка: только то, что выше `above`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Icon {
    pub part: Part,
    pub above: f64,
}

/// Что едет вместе с концом ствола: модуль ряда или отдельная деталь.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Moved {
    Slot(Slot),
    Part(Part),
}

/// Какую деталь рисовать вместо другой и как тогда целиться.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Swap {
    pub from: Part,
    pub to: Part,
    pub view: ViewChange,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ModuleOption {
    pub name: OptionName,
    pub title: String,
    pub part: ModulePart,
    /// Какой деталью нарисована левая рука.
    pub hand: Option<Part>,
    /// На значке только то, что впереди этой точки.
    pub tip: Option<f64>,
    /// Значок сзади, а не сбоку.
    pub behind: bool,
    /// Стоит не там, где остальные.
    pub at: Option<Vec3>,
    pub icon: Option<Icon>,
    /// Встаёт вместо магазина.
    pub is_magazine: bool,
    /// Ездит вместе с затвором.
    pub rides: bool,
    /// Что о нём написать игроку.
    pub good: Vec<&'static str>,
    pub bad: Vec<&'static str>,
    pub view: Option<ViewChange>,
    pub weapon: Option<WeaponChange>,
    pub factors: Factors,
    /// На сколько метров сдвигает вдоль ствола модули других рядов или отдельные детали.
    pub moves: Vec<(Moved, f64)>,
    /// Ряды, которые с ним не работают.
    pub hides: Vec<Slot>,
    pub swaps: Vec<Swap>,
}

impl ModuleOption {
    pub fn new(name: OptionName, title: impl Into<String>, part: ModulePart) -> Self {
        Self {
            name,
            title: title.into(),
            part,
            hand: None,
            tip: None,
            behind: false,
            at: None,
            icon: None,
            is_magazine: false,
            rides: false,
            good: Vec::new(),
            bad: Vec::new(),
            view: None,
            weapon: None,
            factors: Factors::PLAIN,
            moves: Vec::new(),
            hides: Vec::new(),
            swaps: Vec::new(),
        }
    }

    pub fn about(self, good: &[&'static str], bad: &[&'static str]) -> Self {
        Self { good: good.to_vec(), bad: bad.to_vec(), ..self }
    }
}

/// Рука крестовины.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Up,
    Down,
    Left,
    Right,
    Corner,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub title: &'static str,
    pub side: Side,
    /// Место на оружии.
    pub at: Vec3,
    pub options: Vec<ModuleOption>,
}

impl Row {
    /// Добавляет к обычным модулям другие.
    #[must_use]
    pub fn with(mut self, more: impl IntoIterator<Item = ModuleOption>) -> Self {
        self.options.extend(more);
        self
    }

    pub fn option(&self, name: OptionName) -> Option<&ModuleOption> {
        self.options.iter().find(|option| option.name == name)
    }
}

/// Ряды модулей одного оружия.
pub type Rack = IndexMap<Slot, Row>;

static RACKS: LazyLock<Vec<Rack>> = LazyLock::new(|| WeaponName::ALL.iter().map(|&name| create_rack(name)).collect());

pub fn rack(name: WeaponName) -> &'static Rack {
    &RACKS[name as usize]
}

/// Обычный магазин, большой и маленький.
struct Sizes {
    at: Vec3,
    standard: u32,
    long: u32,
    short: Option<u32>,
    pistol: bool,
}

const fn sizes(at: Vec3, standard: u32, long: u32, short: u32) -> Sizes {
    Sizes { at, standard, long, short: if short > 0 { Some(short) } else { None }, pistol: false }
}

#[allow(clippy::too_many_lines)]
fn create_rack(name: WeaponName) -> Rack {
    use SightKind::{Collimator, HeavyScope, Holographic, Magnifier, Reflex, Scope};
    use WeaponName as W;

    let irons =
        |sight: Vec3, distance: f64, zoom: f64| IronsPlace { sight, distance, zoom, part: ModulePart::Detail(Part::Irons), icon: None };
    let slide_irons = |sight: Vec3, distance: f64, zoom: f64| IronsPlace {
        part: ModulePart::BuiltIn,
        icon: Some(Icon { part: Part::Slide, above: 0.034 }),
        ..irons(sight, distance, zoom)
    };
    let sight = match name {
        W::Rifle => sights(name, Holographic, irons(v(0.0, 0.063, 0.125), 0.055, 0.2), &[Holographic, Collimator, Magnifier, Scope], false),
        W::Pistol => sights(name, Reflex, slide_irons(v(0.0, 0.0398, 0.06), 0.19, 0.12), &[Reflex], true),
        W::Shotgun => {
            let bead = IronsPlace {
                part: ModulePart::Detail(Part::Bead),
                icon: Some(Icon { part: Part::Frame, above: 0.041 }),
                ..irons(v(0.0, 0.05, 0.08), 0.16, 0.12)
            };
            sights(name, Reflex, bead, &[Reflex, Holographic], false)
        }
        W::Beretta => sights(name, Reflex, slide_irons(v(0.0, 0.0388, 0.045), 0.2, 0.14), &[Reflex], true),
        W::Mp9 => sights(name, Collimator, irons(v(0.0, 0.041, 0.09), 0.12, 0.16), &[Collimator, Holographic], false),
        W::Apc9 => sights(name, Holographic, irons(v(0.0, 0.0825, 0.12), 0.07, 0.18), &[Holographic, Collimator, Magnifier], false),
        W::Scar => sights(name, Magnifier, irons(v(0.0, 0.0943, 0.155), 0.07, 0.22), &[Holographic, Collimator, Magnifier], false),
        W::Aa12 => sights(name, Collimator, irons(v(0.0, 0.1415, 0.19), 0.08, 0.14), &[Collimator, Holographic], false),
        W::Mrad => sights(name, Scope, irons(v(0.0, 0.08, 0.12), 0.08, 0.25), &[Scope, Magnifier, Holographic], false),
        W::Barrett => sights(name, HeavyScope, irons(v(0.0, 0.091, 0.17), 0.08, 0.25), &[HeavyScope, Magnifier, Holographic], false),
        W::Ak12 => sights(name, Holographic, irons(v(0.0, 0.0585, 0.12), 0.08, 0.2), &[Holographic, Collimator, Magnifier], false),
        W::Akm => sights(name, Collimator, irons(v(0.0, 0.072, -0.05), 0.22, 0.18), &[Holographic, Collimator, Magnifier], false),
        W::Vityaz => sights(name, Collimator, irons(v(0.0, 0.0665, -0.07), 0.22, 0.18), &[Holographic, Collimator, Magnifier], false),
        W::Pp2000 => sights(name, Collimator, irons(v(0.0, 0.0575, 0.0), 0.22, 0.16), &[Collimator, Holographic], false),
        W::Saiga => sights(name, Collimator, irons(v(0.0, 0.085, -0.07), 0.26, 0.14), &[Collimator, Holographic], false),
        W::Svch => sights(name, Scope, irons(v(0.0, 0.0965, 0.175), 0.08, 0.25), &[Scope, Magnifier, Holographic], false),
    };

    let lengths = |short: f64, long: f64, at: f64| Lengths { short: (short > 0.0).then_some(short), long, light: None, rides: None, at };
    let guard = match name {
        W::Rifle => rifle_barrels(),
        W::Pistol => barrels(name, lengths(0.0, 0.045, -0.1)),
        W::Shotgun => barrels(name, Lengths { rides: Some(Part::Bead), ..lengths(0.14, 0.12, -0.2) }),
        W::Beretta => barrels(name, lengths(0.0, 0.06, -0.1)),
        W::Mp9 => barrels(name, lengths(0.0, 0.1, -0.13)),
        W::Apc9 => barrels(name, lengths(0.052, 0.13, -0.13)),
        W::Scar => barrels(name, lengths(0.11, 0.12, -0.2)),
        W::Aa12 => barrels(name, lengths(0.06, 0.14, -0.36)),
        W::Mrad => barrels(name, lengths(0.22, 0.12, -0.4)),
        W::Barrett => barrels(name, lengths(0.2, 0.13, -0.4)),
        W::Ak12 => barrels(name, Lengths { light: Some("Соты"), ..lengths(0.215, 0.14, -0.2) }),
        W::Akm => barrels(name, Lengths { light: Some("Соты"), ..lengths(0.225, 0.18, -0.2) }),
        W::Vityaz => barrels(name, Lengths { light: Some("Соты"), ..lengths(0.0, 0.13, -0.17) }),
        W::Pp2000 => barrels(name, lengths(0.0, 0.11, -0.16)),
        W::Saiga => barrels(name, lengths(0.13, 0.13, -0.2)),
        W::Svch => barrels(name, lengths(0.075, 0.15, -0.2)),
    };

    const BARE: &str = "Голый ствол";
    const HIDER: &str = "Пламегаситель";
    const BRAKE: &str = "Дульный тормоз";
    let own = |hider: Part, tip: f64| OwnMuzzle { hider, suppressor: Some(tip) };
    let braked = OwnMuzzle { hider: Part::Hider, suppressor: None };
    let muzzle = match name {
        W::Rifle => muzzles(name, HIDER, Ok(own(Part::Hider, -0.545)), false, false),
        W::Pistol => muzzles(name, BARE, Err(-0.085), false, false),
        W::Shotgun => muzzles(name, BARE, Err(-0.32), true, false),
        W::Beretta => muzzles(name, BARE, Err(-0.095), false, false),
        W::Mp9 => muzzles(name, BARE, Err(-0.115), false, false),
        W::Apc9 => muzzles(name, BARE, Err(-0.18), false, false),
        W::Scar => muzzles(name, HIDER, Ok(own(Part::Hider, -0.69)), false, false),
        W::Aa12 => muzzles(name, BARE, Err(-0.35), true, false),
        W::Mrad | W::Barrett | W::Svch => muzzles(name, BRAKE, Ok(braked), false, true),
        W::Ak12 => muzzles(name, BRAKE, Ok(own(Part::Brake, -0.617)), false, false),
        W::Akm => muzzles(name, HIDER, Ok(own(Part::Brake, -0.632)), false, false),
        W::Vityaz => muzzles(name, HIDER, Ok(own(Part::Brake, -0.469)), false, false),
        W::Pp2000 => muzzles(name, BARE, Err(-0.165), false, false),
        W::Saiga => muzzles(name, BARE, Err(-0.32), true, false),
    };

    let grip = match name {
        W::Pistol | W::Beretta | W::Pp2000 => Some(lasers(name)),
        W::Mrad | W::Barrett | W::Svch => Some(bipods(name)),
        W::Shotgun => None,
        _ => Some(grips(name)),
    };

    let magazine = |Sizes { at, standard, long, short, pistol }: Sizes| magazines(at, standard, long, short, pistol);
    let magazine = match name {
        W::Rifle => magazine(sizes(v(0.0, -0.1, 0.015), 30, 45, 20)).with([drum(60, "Барабан")]),
        W::Pistol => magazine(Sizes { pistol: true, ..sizes(v(0.0, -0.088, 0.04), 15, 24, 0) }),
        W::Shotgun => tube_shells(),
        W::Beretta => magazine(Sizes { pistol: true, ..sizes(v(0.0, -0.105, 0.04), 12, 18, 0) }),
        W::Mp9 => magazine(sizes(v(0.0, -0.13, 0.02), 30, 45, 20)).with([drum(50, "Барабан")]),
        W::Apc9 => magazine(sizes(v(0.0, -0.14, -0.035), 30, 45, 20)).with([drum(50, "Барабан")]),
        W::Scar => magazine(sizes(v(0.0, -0.12, -0.01), 20, 30, 10)).with([drum(50, "Барабан")]),
        W::Aa12 => magazine(sizes(v(0.0, -0.12, 0.02), 20, 32, 8)).with([drum(40, "Барабан")]),
        W::Mrad => magazine(sizes(v(0.0, -0.08, 0.01), 10, 15, 0)),
        W::Barrett => magazine(sizes(v(0.0, -0.12, 0.1), 5, 10, 0)),
        W::Ak12 => magazine(sizes(v(0.0, -0.12, -0.03), 30, 45, 20)).with([drum(95, "Барабан")]),
        W::Akm => magazine(sizes(v(0.0, -0.115, -0.04), 30, 40, 20)).with([drum(75, "Барабан")]),
        W::Vityaz => magazine(sizes(v(0.0, -0.125, -0.06), 30, 45, 20)).with([drum(64, "Шнек")]),
        W::Pp2000 => magazine(sizes(v(0.0, -0.11, 0.0), 20, 44, 0)),
        W::Saiga => magazine(sizes(v(0.0, -0.12, -0.03), 8, 12, 5)).with([drum(20, "Барабан")]),
        W::Svch => magazine(sizes(v(0.0, -0.09, 0.03), 10, 20, 0)),
    }
    .with(foreign_rounds(name));

    use ModulePart::{Detail, Nothing};
    let [bare, pdw, steady] =
        [(OptionName::Bare, Nothing), (OptionName::Pdw, Detail(Part::PdwStock)), (OptionName::Steady, Detail(Part::SteadyStock))];
    let cut = (OptionName::Bare, Detail(Part::NoStock));
    let stock = match name {
        W::Rifle | W::Scar => Some(stocks(name, &[cut, pdw, steady])),
        W::Pistol | W::Beretta => Some(pistol_stocks()),
        W::Shotgun => Some(stocks(name, &[cut, steady])),
        W::Mp9 | W::Vityaz | W::Pp2000 => Some(stocks(name, &[bare, steady])),
        W::Aa12 | W::Mrad => Some(stocks(name, &[bare, pdw])),
        W::Barrett => None,
        W::Apc9 | W::Ak12 | W::Akm | W::Saiga | W::Svch => Some(stocks(name, &[bare, pdw, steady])),
    };

    let rows = [
        (Slot::Sight, Some(sight)),
        (Slot::Guard, Some(guard)),
        (Slot::Muzzle, Some(muzzle)),
        (Slot::Grip, grip),
        (Slot::Magazine, Some(magazine)),
        (Slot::Stock, stock),
    ];
    rows.into_iter().filter_map(|(slot, row)| Some((slot, row?))).collect()
}
