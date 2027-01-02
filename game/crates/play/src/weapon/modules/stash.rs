//! Найденные модули. Находка остаётся до конца боя и годится на любое оружие, даже если его пока нет.

use indexmap::IndexSet;

use super::build::Fitted;
use super::catalog::rack;
use crate::weapon::names::{Find, OptionName, Slot, WeaponName};

pub const fn find_title(find: Find) -> &'static str {
    match find {
        Find::Dot => "Коллиматор",
        Find::Holographic => "Голографический",
        Find::Magnifier => "Оптика ×3",
        Find::Scope => "Снайперский",
        Find::Suppressor => "Глушитель",
        Find::Compensator => "Компенсатор",
        Find::Vertical => "Рукоять",
        Find::Angled => "Угловая рукоять",
        Find::Pointer => "Лазер",
        Find::Standard => "Средний магазин",
        Find::Long => "Большой магазин",
        Find::Light => "Лёгкое цевьё",
        Find::Compact => "Короткий ствол",
        Find::Marksman => "Длинный ствол",
        Find::Silent => "Тихий ствол M4",
        Find::Folding => "Складной приклад",
        Find::Steady => "Тяжёлый приклад",
        Find::Drum => "Барабан",
        Find::Small => "Лёгкий патрон",
        Find::Heavy => "Тяжёлый патрон",
    }
}

/// Какой модуль открывает находка: на одном оружии всегда один, на разном они называются по-разному.
pub const fn find_options(find: Find) -> &'static [OptionName] {
    match find {
        Find::Dot => &[OptionName::Collimator, OptionName::Reflex],
        Find::Holographic => &[OptionName::Holographic],
        Find::Magnifier => &[OptionName::Magnifier],
        Find::Scope => &[OptionName::Scope, OptionName::HeavyScope],
        Find::Suppressor => &[OptionName::Suppressor],
        Find::Compensator => &[OptionName::Compensator, OptionName::Choke],
        Find::Vertical => &[OptionName::Vertical, OptionName::Bipod],
        Find::Angled => &[OptionName::Angled],
        Find::Pointer => &[OptionName::Pointer],
        Find::Standard => &[OptionName::Standard, OptionName::Carrier],
        Find::Long => &[OptionName::Long],
        Find::Light => &[OptionName::Light],
        Find::Compact => &[OptionName::Compact],
        Find::Marksman => &[OptionName::Marksman],
        Find::Silent => &[OptionName::Silent],
        Find::Folding => &[OptionName::Pdw],
        Find::Steady => &[OptionName::Steady],
        Find::Drum => &[OptionName::Drum],
        Find::Small => &[OptionName::Small, OptionName::Auto],
        Find::Heavy => &[OptionName::Heavy, OptionName::Slug],
    }
}

/// Меняют характер оружия, поэтому сами не встают.
const fn is_chosen(find: Find) -> bool {
    matches!(
        find,
        Find::Long | Find::Compact | Find::Marksman | Find::Silent | Find::Folding | Find::Steady | Find::Drum | Find::Small | Find::Heavy
    )
}

/// Снять лишнее можно и без находок.
const FREE: OptionName = OptionName::Bare;

fn find_of(option: OptionName) -> Option<Find> {
    Find::ALL.iter().copied().find(|&find| find_options(find).contains(&option))
}

fn suits(name: WeaponName, find: Find) -> bool {
    rack(name).values().flat_map(|row| &row.options[1..]).any(|option| find_of(option.name) == Some(find))
}

#[derive(Clone, Debug, Default)]
pub struct Stash {
    /// Искать ничего не надо, доступно всё.
    has_all: bool,
    found: IndexSet<Find>,
    fresh: IndexSet<Find>,
}

impl Stash {
    pub fn new(has_all: bool) -> Self {
        Self { has_all, ..Self::default() }
    }

    pub fn has(&self, name: WeaponName, slot: Slot, option: OptionName) -> bool {
        let is_standard = || rack(name).get(&slot).is_some_and(|row| row.options[0].name == option);
        self.has_all || option == FREE || is_standard() || find_of(option).is_some_and(|find| self.found.contains(&find))
    }

    pub fn has_find(&self, find: Find) -> bool {
        self.found.contains(&find)
    }

    pub fn add(&mut self, find: Find) {
        self.found.insert(find);
        self.fresh.insert(find);
    }

    /// Всё найденное, по порядку.
    pub fn found(&self) -> impl Iterator<Item = Find> + '_ {
        self.found.iter().copied()
    }

    /// Есть ли для оружия находка, которую игрок ещё не видел в крестовине.
    pub fn has_news(&self, name: WeaponName) -> bool {
        self.fresh.iter().any(|&find| suits(name, find))
    }

    pub fn look(&mut self, name: WeaponName) {
        self.fresh.retain(|&find| !suits(name, find));
    }

    /// Чем занять пустые места оружия. Большой магазин сам не встаёт: за него платят скоростью, а снять его с телефона нечем.
    pub fn spare(&self, name: WeaponName, fitted: &Fitted) -> Vec<(Slot, OptionName)> {
        let spare_in = |slot: Slot, options: &[super::catalog::ModuleOption]| {
            let is_free = fitted.get(&slot) == Some(&options[0].name);
            let suits = |option: OptionName| option != FREE && !find_of(option).is_some_and(is_chosen) && self.has(name, slot, option);
            options[1..].iter().map(|option| option.name).find(|&option| is_free && suits(option))
        };
        rack(name).iter().filter_map(|(&slot, row)| Some((slot, spare_in(slot, &row.options)?))).collect()
    }

    pub fn reset(&mut self) {
        self.found.clear();
        self.fresh.clear();
    }
}
