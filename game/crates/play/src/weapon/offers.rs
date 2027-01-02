//! Что из находок игроку пригодится. Лишнее не предлагается вовсе.

use super::arsenal::{Arsenal, Deal, DealKind};
use super::catalog::weapon;
use super::kits::Kits;
use super::modules::{Stash, find_title};
use super::names::{Find, WeaponName};
use super::pack::Pack;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Offer {
    Weapon(Deal),
    /// Сколько аптечек.
    Kits(u32),
    Module(Find),
}

/// Какая вещь лежит: две одинаковые в одном рюкзаке не бывают.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ThingId {
    Weapon(WeaponName),
    Medkit,
    Module(Find),
}

/// Вещь в ящике или рюкзаке, которая игроку пригодится.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Thing {
    pub id: ThingId,
    pub offer: Offer,
    /// Что попросить у сервера, чтобы её взять.
    pub pack: Pack,
}

/// Подпись: название и пояснение к нему.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FaceText {
    pub title: &'static str,
    pub note: String,
}

impl Offer {
    pub fn face(&self) -> FaceText {
        match *self {
            Self::Kits(count) => FaceText { title: "Аптечка", note: if count > 1 { format!("×{count}") } else { String::new() } },
            Self::Module(find) => FaceText { title: find_title(find), note: String::new() },
            Self::Weapon(Deal { kind, name }) => {
                let note = match kind {
                    DealKind::Ammo => "патроны".to_owned(),
                    DealKind::New => String::new(),
                    DealKind::Swap(dropped) => format!("⇄ {}", weapon(dropped).title),
                };
                FaceText { title: weapon(name).title, note }
            }
        }
    }

    /// Та же подпись одной строкой: что лежит под рукой.
    pub fn describe(&self) -> String {
        let FaceText { title, note } = self.face();
        if note.is_empty() { title.to_owned() } else { format!("{title} {note}") }
    }

    /// Оружие, которое придётся оставить.
    pub const fn dropped(&self) -> Option<WeaponName> {
        match self {
            Self::Weapon(deal) => deal.dropped(),
            Self::Kits(_) | Self::Module(_) => None,
        }
    }
}

/// Что у игрока уже есть.
#[derive(Clone, Copy)]
pub struct Belongings<'a> {
    pub arsenal: &'a Arsenal,
    pub kits: &'a Kits,
    pub stash: &'a Stash,
    /// Оружие в руках.
    pub held: Option<WeaponName>,
}

impl Belongings<'_> {
    pub fn of_weapon(&self, name: WeaponName) -> Option<Offer> {
        self.arsenal.offer(name, self.held, false).map(Offer::Weapon)
    }

    /// Сначала оружие, потом аптечки, потом модули. `is_bag`: вещи лежат в рюкзаке, а не в ящике.
    pub fn of_pack(&self, pack: &Pack, is_bag: bool) -> Vec<Thing> {
        let guns = pack.weapons.iter().filter_map(|&name| {
            let deal = self.arsenal.offer(name, self.held, is_bag)?;
            Some(Thing { id: ThingId::Weapon(name), offer: Offer::Weapon(deal), pack: Pack::of_weapon(name) })
        });
        let wanted = pack.kits.min(self.kits.room());
        let cure = (wanted > 0).then(|| Thing { id: ThingId::Medkit, offer: Offer::Kits(wanted), pack: Pack::of_kits(wanted) });
        let finds = pack.modules.iter().filter(|&&find| !self.stash.has_find(find));
        let finds = finds.map(|&find| Thing { id: ThingId::Module(find), offer: Offer::Module(find), pack: Pack::of_module(find) });
        guns.chain(cure).chain(finds).collect()
    }

    /// Всё, что можно забрать разом: оружие из рук ради чужого так не отдают.
    pub fn all_of(&self, things: &[Thing]) -> Pack {
        let mut free = self.arsenal.slots().iter().filter(|slot| slot.is_none()).count();
        let is_taken = |thing: &&Thing| match thing.offer {
            Offer::Weapon(Deal { kind: DealKind::New, .. }) => {
                let fits = free > 0;
                free = free.saturating_sub(1);
                fits
            }
            Offer::Weapon(Deal { kind: DealKind::Swap(_), .. }) => false,
            _ => true,
        };
        Pack::together(things.iter().filter(is_taken).map(|thing| &thing.pack))
    }
}
