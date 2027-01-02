//! Что игрок несёт и сколько у него патронов.

use super::catalog::weapon;
use super::magazine::{CRATE_MAGAZINES, Rounds};
use super::names::WeaponName;

/// С чем начинают: места под оружие и патроны.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outfit {
    pub slots: Vec<Option<WeaponName>>,
    pub ammo: Vec<(WeaponName, Rounds)>,
}

impl Outfit {
    /// Пистолет с двумя магазинами и свободное место под второе оружие.
    pub fn start() -> Self {
        Self { slots: vec![Some(WeaponName::Pistol), None], ammo: vec![(WeaponName::Pistol, Rounds { loaded: 15, reserve: 15 })] }
    }

    /// Начало боя: руки пустые.
    pub fn bare() -> Self {
        Self { slots: vec![None, None], ammo: Vec::new() }
    }

    /// Всё сразу: для проверок.
    pub fn with(names: &[WeaponName]) -> Self {
        let full = |&name: &WeaponName| (name, Rounds { loaded: weapon(name).capacity, reserve: weapon(name).reserve });
        Self { slots: names.iter().copied().map(Some).collect(), ammo: names.iter().map(full).collect() }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DealKind {
    Ammo,
    New,
    /// Обмен: что придётся оставить.
    Swap(WeaponName),
}

/// Что даст находка.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Deal {
    pub kind: DealKind,
    pub name: WeaponName,
}

impl Deal {
    pub const fn dropped(&self) -> Option<WeaponName> {
        match self.kind {
            DealKind::Swap(name) => Some(name),
            DealKind::Ammo | DealKind::New => None,
        }
    }
}

/// Откуда берут оружие.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Source {
    /// Лежит в сумке, а не в ящике.
    pub is_bag: bool,
    /// Что отдать взамен.
    pub drop: Option<WeaponName>,
    /// Сколько в нём патронов, если игрок сам его здесь оставил.
    pub rounds: Option<Rounds>,
}

/// Патроны к нему есть в любом ящике.
const SIDEARM: WeaponName = WeaponName::Pistol;

#[derive(Clone, Debug)]
pub struct Arsenal {
    outfit: Outfit,
    slots: Vec<Option<WeaponName>>,
    stores: [Rounds; WeaponName::ALL.len()],
}

impl Arsenal {
    pub fn new(outfit: Outfit) -> Self {
        let mut arsenal = Self { slots: Vec::new(), stores: [Rounds::EMPTY; WeaponName::ALL.len()], outfit };
        arsenal.reset();
        arsenal
    }

    pub fn slots(&self) -> &[Option<WeaponName>] {
        &self.slots
    }

    pub fn rounds(&self, name: WeaponName) -> Rounds {
        self.stores[name as usize]
    }

    pub fn rounds_mut(&mut self, name: WeaponName) -> &mut Rounds {
        &mut self.stores[name as usize]
    }

    pub fn has(&self, name: WeaponName) -> bool {
        self.slots.contains(&Some(name))
    }

    pub fn owned(&self) -> Vec<WeaponName> {
        self.slots.iter().flatten().copied().collect()
    }

    fn wants(&self, name: WeaponName) -> bool {
        self.has(name) && self.rounds(name).reserve < weapon(name).reserve
    }

    /// Что даст оружие `name` тому, кто держит `held`.
    pub fn offer(&self, name: WeaponName, held: Option<WeaponName>, is_bag: bool) -> Option<Deal> {
        if self.has(name) {
            return (self.wants(name) || (!is_bag && self.wants(SIDEARM))).then_some(Deal { kind: DealKind::Ammo, name });
        }
        if self.slots.contains(&None) {
            return Some(Deal { kind: DealKind::New, name });
        }
        let last = || self.slots.last().copied().flatten();
        let dropped = held.filter(|&held| self.has(held)).or_else(last)?;
        Some(Deal { kind: DealKind::Swap(dropped), name })
    }

    fn refill(&mut self, name: WeaponName, magazines: u32) {
        if self.has(name) {
            self.rounds_mut(name).restock(&weapon(name), magazines);
        }
    }

    /// В сумке полный магазин и один запасной, в ящике на магазин больше и патроны к пистолету.
    pub fn take(&mut self, name: WeaponName, held: Option<WeaponName>, source: Source) -> Option<Deal> {
        let Source { is_bag, drop, rounds } = source;
        let mut deal = self.offer(name, held, is_bag)?;
        if let (DealKind::Swap(_), Some(drop)) = (deal.kind, drop.filter(|&drop| self.has(drop))) {
            deal.kind = DealKind::Swap(drop);
        }
        let is_fresh = deal.kind != DealKind::Ammo;
        if is_fresh {
            let dropped = deal.dropped();
            if let Some(slot) = self.slots.iter_mut().find(|slot| **slot == dropped) {
                *slot = Some(name);
            }
            if let Some(dropped) = dropped {
                *self.rounds_mut(dropped) = Rounds::EMPTY;
            }
            *self.rounds_mut(name) = rounds.unwrap_or(Rounds { loaded: weapon(name).capacity, reserve: 0 });
            if rounds.is_some() {
                return Some(deal);
            }
        }
        if is_bag {
            self.refill(name, if is_fresh { 1 } else { 2 });
        } else {
            self.refill(name, CRATE_MAGAZINES);
            if name != SIDEARM {
                self.refill(SIDEARM, CRATE_MAGAZINES);
            }
        }
        Some(deal)
    }

    /// Снова то, с чем начинали.
    pub fn reset(&mut self) {
        self.slots.clone_from(&self.outfit.slots);
        self.stores = [Rounds::EMPTY; WeaponName::ALL.len()];
        for &(name, rounds) in &self.outfit.ammo {
            self.stores[name as usize] = rounds;
        }
    }
}
