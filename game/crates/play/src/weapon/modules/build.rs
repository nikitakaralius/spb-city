//! Какие модули стоят на оружии игрока и что от этого меняется.

use std::cell::RefCell;
use std::rc::Rc;

use indexmap::IndexMap;
use shared::math::Vec3;

use super::catalog::{Factors, ModuleOption, Moved, Rack, rack};
use crate::weapon::aim::{self, AimView};
use crate::weapon::catalog::{Weapon, v, weapon};
use crate::weapon::names::{OptionName, Part, Slot, WeaponName};

/// Что стоит на оружии.
pub type Fitted = IndexMap<Slot, OptionName>;

/// Оружие со всеми его модулями.
#[derive(Clone, Debug)]
pub struct Assembled {
    pub factors: Factors,
    pub weapon: Weapon,
    pub view: AimView,
    /// Детали модулей, кроме магазина.
    pub parts: Vec<Part>,
    /// На сколько сдвинуты детали вдоль ствола.
    pub moved: IndexMap<Part, f64>,
    /// На сколько ближе обычного левая рука.
    pub hand_back: f64,
    /// Где на оружии стоит модуль каждого ряда.
    pub points: IndexMap<Slot, Vec3>,
    /// Ряды, которые сейчас ни на что не влияют.
    pub idle: Vec<Slot>,
    /// Детали, которые ездят с затвором.
    pub riders: Vec<Part>,
    /// Деталь левой руки: за рукоять она берётся иначе, чем за цевьё.
    pub hand: Part,
    /// Деталь, которая стоит в шахте магазина.
    pub magazine: Part,
}

fn standard_of(name: WeaponName) -> Fitted {
    rack(name).iter().map(|(&slot, row)| (slot, row.options[0].name)).collect()
}

fn firsts(name: WeaponName) -> impl Iterator<Item = &'static ModuleOption> {
    rack(name).values().map(|row| &row.options[0])
}

/// Детали модулей, с которыми оружие находят.
pub fn standard_parts(name: WeaponName) -> Vec<Part> {
    firsts(name).filter(|option| !option.is_magazine).filter_map(|option| option.part.detail()).collect()
}

/// Магазин, с которым оружие находят.
pub fn standard_magazine(name: WeaponName) -> Part {
    let first = &rack(name)[&Slot::Magazine].options[0];
    first.part.detail().filter(|_| first.is_magazine).unwrap_or(Part::Magazine)
}

fn assemble(name: WeaponName, fitted: &Fitted) -> Assembled {
    let rack = rack(name);
    let chosen: Vec<(Slot, &ModuleOption)> =
        fitted.iter().map(|(&slot, &option)| (slot, rack[&slot].option(option).expect("модуль есть в своём ряду"))).collect();
    let idle: Vec<Slot> = chosen.iter().flat_map(|(_, option)| option.hides.iter().copied()).collect();
    let working: Vec<_> = chosen.iter().filter(|(slot, _)| !idle.contains(slot)).copied().collect();
    let options = || working.iter().map(|&(_, option)| option);

    let mut factors = Factors::PLAIN;
    options().for_each(|option| factors *= option.factors);
    let mut moves: IndexMap<Moved, f64> = IndexMap::new();
    for &(what, by) in options().flat_map(|option| &option.moves) {
        *moves.entry(what).or_default() += by;
    }
    let move_of = |what: Moved| moves.get(&what).copied().unwrap_or(0.0);
    let swap_of = |part: Part| options().flat_map(|option| &option.swaps).rfind(|swap| swap.from == part);
    let along = |point: Vec3, by: f64| point + v(0.0, 0.0, by);

    let mut assembled = weapon(name);
    options().filter_map(|option| option.weapon).for_each(|change| change.apply(&mut assembled));
    let mut view = aim::view(name);
    options().filter_map(|option| option.view).for_each(|change| change.apply(&mut view));
    options().filter_map(|option| swap_of(option.part.detail()?)).for_each(|swap| swap.view.apply(&mut view));
    let [near, far, least] = assembled.falloff;

    Assembled {
        factors,
        weapon: Weapon {
            muzzle: along(assembled.muzzle, move_of(Moved::Slot(Slot::Muzzle))),
            falloff: [near * factors.reach, far * factors.reach, least],
            climb: assembled.climb * factors.climb,
            flash: assembled.flash * factors.flash,
            reload: assembled.reload.slowed(factors.reload),
            ..assembled
        },
        view: AimView { time: view.time * factors.aim_time, ..view },
        parts: options()
            .filter(|option| !option.is_magazine)
            .filter_map(|option| option.part.detail())
            .map(|part| swap_of(part).map_or(part, |swap| swap.to))
            .collect(),
        moved: working
            .iter()
            .filter_map(|(slot, option)| {
                let part = option.part.detail()?;
                let (with_slot, own) = (move_of(Moved::Slot(*slot)), move_of(Moved::Part(part)));
                (with_slot != 0.0 || own != 0.0).then_some((part, with_slot + own))
            })
            .collect(),
        hand_back: move_of(Moved::Slot(Slot::Grip)),
        points: chosen
            .iter()
            .map(|(slot, option)| (*slot, along(option.at.unwrap_or(rack[slot].at), move_of(Moved::Slot(*slot)))))
            .collect(),
        idle,
        riders: options().filter(|option| option.rides).filter_map(|option| option.part.detail()).collect(),
        hand: options().find_map(|option| option.hand).unwrap_or(Part::Hand),
        magazine: options().find(|option| option.is_magazine).and_then(|option| option.part.detail()).unwrap_or(Part::Magazine),
    }
}

/// Какие модули стоят на каждом оружии игрока.
#[derive(Debug, Clone)]
pub struct Modules {
    fitted: Vec<Fitted>,
    built: RefCell<Vec<Option<Rc<Assembled>>>>,
}

impl Default for Modules {
    fn default() -> Self {
        Self {
            fitted: WeaponName::ALL.iter().map(|&name| standard_of(name)).collect(),
            built: RefCell::new(vec![None; WeaponName::ALL.len()]),
        }
    }
}

impl Modules {
    pub fn rack(&self, name: WeaponName) -> &'static Rack {
        rack(name)
    }

    pub fn fitted(&self, name: WeaponName) -> &Fitted {
        &self.fitted[name as usize]
    }

    /// Оружие, каким оно стало с модулями. Собирается один раз, пока модули не сменили.
    pub fn of(&self, name: WeaponName) -> Rc<Assembled> {
        let mut built = self.built.borrow_mut();
        built[name as usize].get_or_insert_with(|| Rc::new(assemble(name, self.fitted(name)))).clone()
    }

    /// Меняет модуль. `false`: такой уже стоит.
    pub fn fit(&mut self, name: WeaponName, slot: Slot, option: OptionName) -> bool {
        if self.fitted(name).get(&slot) == Some(&option) {
            return false;
        }
        self.fitted[name as usize].insert(slot, option);
        self.built.get_mut()[name as usize] = None;
        true
    }

    /// Найденное оружие всегда со штатными модулями.
    pub fn reset(&mut self, name: WeaponName) {
        self.fitted[name as usize] = standard_of(name);
        self.built.get_mut()[name as usize] = None;
    }

    /// Как называется то, что собрано.
    pub fn title(&self, name: WeaponName) -> &'static str {
        build_title(name, self.fitted(name))
    }
}

/// Какие модули должны стоять, любой из перечисленных.
type Needs = &'static [(Slot, &'static [OptionName])];

const SHORT: (Slot, &[OptionName]) = (Slot::Guard, &[OptionName::Compact]);
const LONG: (Slot, &[OptionName]) = (Slot::Guard, &[OptionName::Marksman]);
const DRUM: (Slot, &[OptionName]) = (Slot::Magazine, &[OptionName::Drum]);
const SMALL: (Slot, &[OptionName]) = (Slot::Magazine, &[OptionName::Small]);
const BIG: (Slot, &[OptionName]) = (Slot::Magazine, &[OptionName::Heavy]);
const AUTO: (Slot, &[OptionName]) = (Slot::Magazine, &[OptionName::Auto]);
const FOLDED: (Slot, &[OptionName]) = (Slot::Stock, &[OptionName::Pdw]);
const STEADY: (Slot, &[OptionName]) = (Slot::Stock, &[OptionName::Steady]);

/// Что получилось из модулей. Подходит первая сборка сверху.
const fn recipes(name: WeaponName) -> &'static [(&'static str, Needs)] {
    const OWN_MAGAZINES: &[OptionName] = &[OptionName::Short, OptionName::Standard, OptionName::Long];
    match name {
        WeaponName::Rifle => &[
            ("Honey Badger", &[(Slot::Guard, &[OptionName::Silent]), FOLDED, (Slot::Magazine, OWN_MAGAZINES)]),
            ("Colt 9 мм", &[SMALL]),
            ("Beowulf .50", &[BIG]),
            ("M4 LSW", &[DRUM, LONG]),
            ("Mk12 SPR", &[LONG, (Slot::Sight, &[OptionName::Scope, OptionName::Magnifier])]),
            ("Mk18", &[SHORT]),
        ],
        WeaponName::Ak12 => &[("АК-15К", &[BIG, SHORT]), ("АК-15", &[BIG]), ("РПК-16", &[LONG]), ("АК-12К", &[SHORT])],
        WeaponName::Akm => &[
            ("АКС-74У", &[SMALL, SHORT]),
            ("РПК-74", &[SMALL, LONG]),
            ("АКС-74", &[SMALL, FOLDED]),
            ("АК-74", &[SMALL]),
            ("РПК", &[LONG]),
            ("АКМСУ", &[SHORT]),
            ("АКМС", &[FOLDED]),
        ],
        WeaponName::Vityaz => &[("Бизон", &[DRUM]), ("Сайга-9", &[LONG])],
        WeaponName::Scar => &[
            ("SCAR-L CQC", &[SMALL, SHORT]),
            ("SCAR-L", &[SMALL]),
            ("Mk20 SSR", &[LONG, STEADY]),
            ("SCAR-H PR", &[LONG]),
            ("SCAR-H CQC", &[SHORT]),
        ],
        WeaponName::Mp9 => &[("MP9 карабин", &[LONG])],
        WeaponName::Apc9 => &[("APC45", &[BIG]), ("APC9K", &[SHORT]), ("APC9 карабин", &[LONG])],
        WeaponName::Pp2000 => &[("ПП-2000 карабин", &[LONG])],
        WeaponName::Shotgun => &[("Обрез", &[SHORT, (Slot::Stock, &[OptionName::Bare])])],
        WeaponName::Saiga => &[("Сайга-12К", &[SHORT])],
        WeaponName::Aa12 => &[("AA-12 CQB", &[SHORT])],
        WeaponName::Mrad => &[("MRAD .308", &[SMALL]), ("MRADELR", &[LONG])],
        WeaponName::Barrett => &[("M82CQ", &[SHORT])],
        WeaponName::Svch => &[("СВЧ .338", &[BIG]), ("СВЧ карабин", &[SHORT])],
        WeaponName::Pistol => &[("Glock 18", &[AUTO]), ("Glock карабин", &[STEADY])],
        WeaponName::Beretta => &[("Beretta 93R", &[AUTO]), ("Beretta карабин", &[STEADY])],
    }
}

pub fn build_title(name: WeaponName, fitted: &Fitted) -> &'static str {
    let suits = |needs: Needs| needs.iter().all(|(slot, wanted)| fitted.get(slot).is_some_and(|option| wanted.contains(option)));
    recipes(name).iter().find(|(_, needs)| suits(needs)).map_or(weapon(name).title, |(title, _)| title)
}
