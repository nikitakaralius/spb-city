//! Вещи в ящике боя или в рюкзаке.

use crate::weapon::crates::CrateKind;
use crate::weapon::names::{Find, WeaponName};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Pack {
    pub weapons: Vec<WeaponName>,
    pub kits: u32,
    pub modules: Vec<Find>,
}

impl Pack {
    pub fn of_weapon(name: WeaponName) -> Self {
        Self { weapons: vec![name], ..Self::default() }
    }

    pub fn of_kits(kits: u32) -> Self {
        Self { kits, ..Self::default() }
    }

    pub fn of_module(find: Find) -> Self {
        Self { modules: vec![find], ..Self::default() }
    }

    pub fn is_empty(&self) -> bool {
        self.weapons.is_empty() && self.kits == 0 && self.modules.is_empty()
    }

    /// Что видно снаружи: оружие главнее аптечек, аптечки главнее модулей.
    pub fn main(&self) -> CrateKind {
        match self.weapons.first() {
            Some(&name) => CrateKind::Weapon(name),
            None if self.kits > 0 => CrateKind::Medkit,
            None => CrateKind::Module,
        }
    }

    /// Что останется, если забрать `got`.
    #[must_use]
    pub fn without(&self, got: &Self) -> Self {
        Self {
            weapons: self.weapons.iter().copied().filter(|name| !got.weapons.contains(name)).collect(),
            kits: self.kits.saturating_sub(got.kits),
            modules: self.modules.iter().copied().filter(|name| !got.modules.contains(name)).collect(),
        }
    }

    /// Что останется, если забрать `got` и оставить взамен своё оружие `left`.
    #[must_use]
    pub fn exchange(&self, got: &Self, left: Option<WeaponName>) -> Self {
        let mut rest = self.without(got);
        rest.weapons.extend(left.filter(|name| !rest.weapons.contains(name)));
        rest
    }

    pub fn together<'a>(packs: impl IntoIterator<Item = &'a Self>) -> Self {
        packs.into_iter().fold(Self::default(), |mut all, pack| {
            all.weapons.extend(&pack.weapons);
            all.kits += pack.kits;
            all.modules.extend(&pack.modules);
            all
        })
    }
}
