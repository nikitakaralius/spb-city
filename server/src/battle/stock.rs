use crate::arenas::{Arena, Kind};
use crate::crates::{BATTLE_CELL, cell_at, middle_of};
use crate::protocol::{Module, Pack, Stock, Take, Weapon};
use crate::random::Dice;

/// Чем больше доля, тем чаще попадается.
const GUNS: [(Weapon, usize); 16] = [
    (Weapon::Rifle, 8),
    (Weapon::Ak12, 7),
    (Weapon::Mp9, 6),
    (Weapon::Apc9, 6),
    (Weapon::Shotgun, 6),
    (Weapon::Akm, 5),
    (Weapon::Vityaz, 5),
    (Weapon::Pp2000, 5),
    (Weapon::Pistol, 5),
    (Weapon::Scar, 4),
    (Weapon::Saiga, 4),
    (Weapon::Beretta, 4),
    (Weapon::Aa12, 3),
    (Weapon::Svch, 2),
    (Weapon::Mrad, 1),
    (Weapon::Barrett, 1),
];
const HEAVY: [Weapon; 6] = [
    Weapon::Rifle,
    Weapon::Ak12,
    Weapon::Akm,
    Weapon::Scar,
    Weapon::Aa12,
    Weapon::Saiga,
];
const MODULES: [Module; 20] = [
    Module::Dot,
    Module::Holographic,
    Module::Magnifier,
    Module::Scope,
    Module::Suppressor,
    Module::Compensator,
    Module::Vertical,
    Module::Angled,
    Module::Pointer,
    Module::Standard,
    Module::Long,
    Module::Light,
    Module::Compact,
    Module::Marksman,
    Module::Silent,
    Module::Folding,
    Module::Steady,
    Module::Drum,
    Module::Small,
    Module::Heavy,
];

/// В остальных клетках ящика нет. В маленьком месте ящики стоят во всех.
const FILLED: f32 = 0.75;
/// Доля богатых ящиков: там тяжёлое оружие, аптечка и несколько модулей.
const RICH: f32 = 0.1;
const GUN: f32 = 0.55;
const SECOND_GUN: f32 = 0.12;
const KIT: f32 = 0.35;
/// Сколько модулей в обычном ящике и в богатом.
const FEW: [usize; 10] = [0, 0, 1, 1, 1, 1, 1, 2, 2, 2];
const MANY: [usize; 3] = [2, 2, 3];
/// Клетка у самого края места ещё годится.
const EDGE: f32 = 30.0;

fn gun(dice: &mut Dice) -> Weapon {
    let mut left = dice.index(GUNS.iter().map(|(_, share)| share).sum());
    for (weapon, share) in GUNS {
        if left < share {
            return weapon;
        }
        left -= share;
    }
    Weapon::Rifle
}

fn modules(count: usize, dice: &mut Dice) -> Vec<Module> {
    let mut all = MODULES;
    dice.shuffle(&mut all);
    all[..count].to_vec()
}

fn rich(dice: &mut Dice) -> Pack {
    let count = dice.pick(&MANY);
    Pack {
        weapons: vec![dice.pick(&HEAVY)],
        kits: 1 + dice.index(2) as u8,
        modules: modules(count, dice),
    }
}

/// Пустым ящик не бывает: если не выпало ничего, внутри один модуль.
fn plain(dice: &mut Dice) -> Pack {
    let mut weapons = Vec::new();
    if dice.share() < GUN {
        weapons.push(gun(dice));
        let second = gun(dice);
        if dice.share() < SECOND_GUN && second != weapons[0] {
            weapons.push(second);
        }
    }
    let kits = u8::from(dice.share() < KIT);
    let mut count = dice.pick(&FEW);
    if weapons.is_empty() && kits == 0 {
        count = count.max(1);
    }
    Pack {
        weapons,
        kits,
        modules: modules(count, dice),
    }
}

/// Ящики боя и что в них: в каждом бою по-новому. Где в клетке стоит ящик, браузеры находят сами.
pub fn fill(arena: &Arena, dice: &mut Dice) -> Vec<Stock> {
    let (x, y) = arena.center;
    let reach = arena.radius + EDGE;
    let from = cell_at(x - reach, y - reach, BATTLE_CELL);
    let to = cell_at(x + reach, y + reach, BATTLE_CELL);
    let filled = if arena.kind == Kind::Tight { 1.0 } else { FILLED };
    let mut stocks = Vec::new();
    for column in from.column..=to.column {
        for row in from.row..=to.row {
            let cell = Take { column, row };
            let (middle_x, middle_y) = middle_of(&cell, BATTLE_CELL);
            if (middle_x - x).hypot(middle_y - y) > reach || dice.share() >= filled {
                continue;
            }
            let pack = if dice.share() < RICH { rich(dice) } else { plain(dice) };
            stocks.push(Stock {
                number: stocks.len() as u16 + 1,
                cell,
                pack,
            });
        }
    }
    stocks
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arenas::ARENAS;

    #[test]
    fn every_arena_gets_different_crates_and_none_is_empty() {
        for arena in ARENAS {
            let stocks = fill(arena, &mut Dice::new(3));
            assert!(stocks.iter().all(|stock| !stock.pack.is_empty()));
            let expected = if arena.kind == Kind::Tight { 35..90 } else { 300..420 };
            assert!(expected.contains(&stocks.len()), "{} {}", arena.name, stocks.len());
            assert_ne!(stocks, fill(arena, &mut Dice::new(4)));
        }
    }

    #[test]
    fn heavy_guns_beat_pistols_snipers_are_rare_and_modules_are_many() {
        let mut dice = Dice::new(5);
        let stocks = Vec::from_iter(ARENAS.iter().flat_map(|arena| fill(arena, &mut dice)));
        let holds = |weapons: &[Weapon]| {
            let count = stocks
                .iter()
                .filter(|stock| stock.pack.weapons.iter().any(|weapon| weapons.contains(weapon)))
                .count();
            count as f32 / stocks.len() as f32
        };
        let modules: usize = stocks.iter().map(|stock| stock.pack.modules.len()).sum();
        let pistols = holds(&[Weapon::Pistol, Weapon::Beretta]);
        let heavy = holds(&HEAVY);
        assert!(pistols > 0.05 && pistols < heavy * 0.5, "{pistols} {heavy}");
        assert!(heavy < 0.4, "{heavy}");
        assert!(holds(&[Weapon::Mrad, Weapon::Barrett]) < 0.05);
        let share = modules as f32 / stocks.len() as f32;
        assert!((1.0..1.5).contains(&share), "{share}");
    }
}
