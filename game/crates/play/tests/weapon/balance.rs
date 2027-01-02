//! Урон, темп и дальность каждой сборки те же, что у сервера: он проверяет выстрелы по своей таблице.

use play::shots::RANGE;
use play::weapon::catalog::Weapon;
use play::weapon::modules::{Modules, rack};
use play::weapon::names::{Barrel, Caliber, WeaponName};

const SERVER: &str = include_str!("../../../../../server/src/weapons.rs");

/// Интервал, лучи, дальность, урон и спад из правил сервера.
fn rules(name: &str) -> [f64; 7] {
    let block = SERVER.split_once(&format!("const {name}: Rules = Rules {{")).unwrap_or_else(|| panic!("у сервера нет {name}")).1;
    let block = block.split_once("};").expect("правило закрыто").0;
    let numbers: Vec<f64> = block.split(|sign: char| !sign.is_ascii_digit() && sign != '.').filter_map(|word| word.parse().ok()).collect();
    numbers.try_into().unwrap_or_else(|numbers| panic!("{name}: {numbers:?}"))
}

fn server_name(name: WeaponName, caliber: Option<Caliber>) -> String {
    let kind = caliber.map_or(String::new(), |caliber| format!("_{}", caliber.key().to_uppercase()));
    format!("{}{kind}", name.key().to_uppercase())
}

fn reach_of(barrel: Option<Barrel>, own_rays: f64) -> f64 {
    match barrel {
        None | Some(Barrel::Usual) => 1.0,
        Some(Barrel::Short) => 0.6,
        Some(Barrel::Long) if own_rays > 1.0 => 1.4,
        Some(Barrel::Long) => 1.9,
    }
}

fn check(name: WeaponName, weapon: &Weapon) {
    let [interval, rays, range, damage, full, far, least] = rules(&server_name(name, weapon.caliber));
    let reach = reach_of(weapon.barrel, rules(&server_name(name, None))[1]);
    let expected = [interval / 1000.0, rays, range, damage, full * reach, far * reach, least];
    let [own_full, own_far, own_least] = weapon.falloff;
    let pellets = f64::from(weapon.pellets.unwrap_or(1));
    let actual = [weapon.interval, pellets, weapon.range.unwrap_or(RANGE), weapon.damage, own_full, own_far, own_least];
    for (actual, expected) in actual.iter().zip(expected) {
        assert!(
            (actual - expected).abs() < 1e-9,
            "{} {:?} {:?}: {actual} у игрока, {expected} у сервера",
            name.key(),
            weapon.caliber,
            weapon.barrel
        );
    }
}

#[test]
fn weapon_every_module_shoots_by_server_rules() {
    let mut checked = 0;
    for &name in WeaponName::ALL {
        for (&slot, row) in rack(name) {
            for option in &row.options {
                // Arrange
                let mut modules = Modules::default();

                // Act
                modules.fit(name, slot, option.name);

                // Assert
                check(name, &modules.of(name).weapon);
                checked += 1;
            }
        }
    }
    assert!(checked > 200, "проверено всего {checked}");
}
