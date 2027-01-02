use crate::net::protocol::{ClientMessage, Lift, Module, Pack as NetPack, Stock as NetStock, Weapon};
use crate::weapon::crates::{Cell, Stock};
use crate::weapon::gun::Gun;
use crate::weapon::names::{Find, WeaponName};
use crate::weapon::pack::Pack;

impl From<&NetPack> for Pack {
    fn from(pack: &NetPack) -> Self {
        Self {
            weapons: pack.weapons.iter().filter_map(|weapon| weapon.name()).collect(),
            kits: pack.kits.into(),
            modules: pack.modules.iter().map(|&module| Find::ALL[module as usize]).collect(),
        }
    }
}

impl From<&Pack> for NetPack {
    fn from(pack: &Pack) -> Self {
        Self {
            weapons: pack.weapons.iter().map(|&name| Weapon::from(Some(name))).collect(),
            kits: pack.kits as u8,
            modules: pack.modules.iter().map(|&find| Module::ALL[find as usize]).collect(),
        }
    }
}

/// Что лежит в ящике боя и в какой он клетке.
pub fn stock_of(stock: &NetStock) -> (Cell, Stock) {
    let cell = Cell { column: stock.cell.column.into(), row: stock.cell.row.into() };
    (cell, Stock { number: stock.number.into(), pack: (&stock.pack).into() })
}

/// Что игрок несёт.
pub fn own_pack(gun: &Gun) -> NetPack {
    NetPack::from(&Pack { weapons: gun.arsenal.owned(), kits: gun.kits.count(), modules: gun.stash.found().collect() })
}

/// Просьба забрать `pack` из ящика или рюкзака, `left`: оружие взамен.
pub fn lift(number: u32, pack: &Pack, left: Option<WeaponName>) -> ClientMessage {
    ClientMessage::Lift(Lift { number: number as u16, pack: pack.into(), left: left.into() })
}
