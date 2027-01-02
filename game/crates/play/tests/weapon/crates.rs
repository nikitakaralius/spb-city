use play::shots::Terrain;
use play::weapon::crates::{BATTLE, CITY, Cell, CrateKind, Crates, Stock, Streets, arms_in};
use play::weapon::names::{Find, WeaponName};
use play::weapon::pack::Pack;
use shared::digest::{Dice, Digest};
use shared::js::{cos, sin};

use crate::support::{flag, matches_reference};

/// Город, в котором часть мест занята, часть далеко от улиц.
struct Town;

impl Terrain for Town {
    fn ground(&self, x: f64, y: f64, _below: Option<f64>) -> Option<f64> {
        (sin(y) <= 0.9).then(|| sin(x * 0.01))
    }

    fn has_water(&self, _x: f64, _y: f64) -> bool {
        false
    }

    fn water_level(&self) -> f64 {
        -1.5
    }
}

impl Streets for Town {
    fn free_at(&self, x: f64, y: f64, _room: f64) -> Option<[f64; 2]> {
        (sin(x * 0.3) <= 0.8).then(|| [x + sin(y) * 4.0, y + cos(x) * 4.0])
    }

    fn has_street(&self, x: f64, y: f64, _reach: f64) -> bool {
        sin(x * 0.02 + y * 0.03) > -0.3
    }
}

fn key(Cell { column, row }: Cell) -> String {
    format!("{column}:{row}")
}

const fn kind_key(kind: CrateKind) -> &'static str {
    match kind {
        CrateKind::Weapon(name) => name.key(),
        CrateKind::Medkit => "medkit",
        CrateKind::Module => "module",
    }
}

fn pack_text(pack: &Pack) -> String {
    let names = |list: Vec<&str>| list.iter().map(|name| format!("\"{name}\"")).collect::<Vec<_>>().join(",");
    let weapons = names(pack.weapons.iter().map(|name| name.key()).collect());
    let modules = names(pack.modules.iter().map(|name| name.key()).collect());
    format!("{{\"weapons\":[{weapons}],\"kits\":{},\"modules\":[{modules}]}}", pack.kits)
}

fn random_pack(dice: &mut Dice) -> Pack {
    let weapons = WeaponName::ALL.iter().copied().filter(|_| dice.below(12) == 0).collect();
    let kits = dice.below(3);
    Pack { weapons, kits, modules: Find::ALL.iter().copied().filter(|_| dice.below(12) == 0).collect() }
}

fn live(is_battle: bool) -> Digest {
    let mut digest = Digest::new();
    let mut dice = Dice::new(91);
    let mut player = [0.0, 0.0];
    let grid = if is_battle { BATTLE } else { CITY };
    let mut crates = Crates::new(is_battle);
    for i in 0..3000 {
        if dice.below(10) == 0 {
            player = [player[0] + dice.between(-60.0, 90.0), player[1] + dice.between(-90.0, 60.0)];
        }
        if dice.below(700) == 0 {
            crates.reset();
        }
        if dice.below(300) == 0 {
            crates.settle();
        }
        if is_battle && dice.below(200) == 0 {
            let cells: Vec<Cell> = grid.cells_around(player[0], player[1], 6).into_iter().filter(|_| dice.below(3) > 0).collect();
            crates.fill((0..).zip(cells).map(|(number, cell)| (cell, Stock { number, pack: random_pack(&mut dice) })));
        }
        if is_battle && dice.below(3) == 0 {
            let (number, got) = (dice.below(150), random_pack(&mut dice));
            let left = (dice.below(3) == 0).then(|| WeaponName::ALL[dice.below(WeaponName::ALL.len() as u32) as usize]);
            digest.number(flag(crates.lift(number, &got, left)));
        }
        if !is_battle && dice.below(4) == 0 && crates.all().count() > 0 {
            let chosen = dice.below(crates.all().count() as u32) as usize;
            let cell = crates.all().nth(chosen).expect("такой ящик есть").cell;
            crates.open(cell, dice.between(0.0, 900.0));
        }
        crates.step(f64::from(i) * 16.0, player, &Town);
        if i % 5 != 0 {
            continue;
        }
        for one in crates.all() {
            digest.text(&key(one.cell)).text(kind_key(one.kind));
            digest.numbers(&[one.place.x, one.place.y, one.place.height, one.place.yaw]);
            if let Some(Stock { number, pack }) = &one.stock {
                digest.number(*number).text(&pack_text(pack));
            }
        }
        digest.text(&crates.get(dice.below(100)).map_or_else(String::new, |one| key(one.cell)));
    }
    for cell in grid.cells_around(0.0, 0.0, 20) {
        digest.text(arms_in(cell).key()).text(&key(cell));
    }
    digest
}

#[test]
fn live_crates_around_player_match_old_game() {
    // Arrange
    let modes = [("city", false), ("battle", true)];

    // Act
    let digests = modes.map(|(name, is_battle)| (name.to_owned(), live(is_battle)));

    // Assert
    matches_reference("crates", digests);
}
