use std::f64::consts::PI;

use shared::js;

use super::sealed::SEALED;
use crate::shots::Terrain;
use crate::weapon::names::WeaponName;

const ORIGIN: f64 = 2000.0;
const TRIES: i32 = 8;
const ROOM: f64 = 0.8;
const ROADSIDE: f64 = 10.0;

/// Где в городе можно поставить ящик.
pub trait Streets: Terrain {
    /// Ближайшее свободное место, где вокруг `room` метров пусто.
    fn free_at(&self, x: f64, y: f64, room: f64) -> Option<[f64; 2]>;

    /// Есть ли улица не дальше `reach` метров.
    fn has_street(&self, x: f64, y: f64, reach: f64) -> bool;
}

/// Что лежит в ящике.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CrateKind {
    Weapon(WeaponName),
    Medkit,
    Module,
}

/// Клетка сетки ящиков.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Cell {
    pub column: i32,
    pub row: i32,
}

/// Где в клетке стоит ящик.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub x: f64,
    pub y: f64,
    pub height: f64,
    pub yaw: f64,
}

/// Число от 0 до 1, одинаковое у всех игроков.
pub fn chance(Cell { column, row }: Cell, salt: i32) -> f64 {
    let mix = |value: u32, shift: u32, by: u32| (value ^ (value >> shift)).wrapping_mul(by);
    let seed =
        (column as u32).wrapping_mul(0x9e37_79b1) ^ (row as u32).wrapping_mul(0x85eb_ca6b) ^ (salt as u32 + 1).wrapping_mul(0xc2b2_ae35);
    let value = mix(mix(seed, 15, 0x2c1b_3c6d), 12, 0x297a_2d39);
    f64::from(value ^ (value >> 15)) / 4_294_967_296.0
}

/// Сетка ящиков, та же, что на сервере (`server/src/crates.rs`).
#[derive(Clone, Copy, Debug)]
pub struct Grid {
    /// Сторона клетки в метрах.
    size: f64,
    /// Ящики стоят и во дворах, куда можно войти.
    has_yards: bool,
}

pub const CITY: Grid = Grid { size: 90.0, has_yards: false };
pub const BATTLE: Grid = Grid { size: 50.0, has_yards: true };

impl Grid {
    pub fn cell_at(&self, x: f64, y: f64) -> Cell {
        let index = |value: f64| ((value / self.size).floor() + ORIGIN) as i32;
        Cell { column: index(x), row: index(y) }
    }

    /// Клетки вокруг места, ближние впереди.
    pub fn cells_around(&self, x: f64, y: f64, reach: i32) -> Vec<Cell> {
        let Cell { column, row } = self.cell_at(x, y);
        let steps = (-reach..=reach).flat_map(|right| (-reach..=reach).map(move |up| (right, up)));
        let mut cells: Vec<_> = steps
            .map(|(right, up)| (js::hypot(&[f64::from(right), f64::from(up)]), Cell { column: column + right, row: row + up }))
            .collect();
        cells.sort_by(|(a, _), (b, _)| a.total_cmp(b));
        cells.into_iter().map(|(_, cell)| cell).collect()
    }

    /// Ящик клетки. Место зависит только от города, поэтому у всех игроков оно одно. `None`: ставить негде.
    pub fn place_crate(&self, map: &dyn Streets, cell: Cell) -> Option<Place> {
        let is_anywhere = self.has_yards && !SEALED.contains(&cell);
        let at = |index: i32, salt: i32| (f64::from(index) - ORIGIN + chance(cell, salt)) * self.size;
        let [x, y] = (0..TRIES).find_map(|i| {
            let [x, y] = map.free_at(at(cell.column, i * 2), at(cell.row, i * 2 + 1), ROOM)?;
            (self.cell_at(x, y) == cell && (is_anywhere || map.has_street(x, y, ROADSIDE))).then_some([x, y])
        })?;
        Some(Place { x, y, height: map.ground(x, y, Some(3.0)).unwrap_or(0.0), yaw: chance(cell, 101) * PI })
    }
}

/// Что бывает в ящиках города. Чем больше доля, тем чаще попадается.
const SHARES: [(WeaponName, usize); 15] = [
    (WeaponName::Rifle, 3),
    (WeaponName::Shotgun, 3),
    (WeaponName::Mp9, 3),
    (WeaponName::Apc9, 3),
    (WeaponName::Scar, 2),
    (WeaponName::Beretta, 2),
    (WeaponName::Aa12, 2),
    (WeaponName::Mrad, 1),
    (WeaponName::Barrett, 1),
    (WeaponName::Ak12, 3),
    (WeaponName::Akm, 2),
    (WeaponName::Vityaz, 3),
    (WeaponName::Pp2000, 3),
    (WeaponName::Saiga, 2),
    (WeaponName::Svch, 1),
];

/// Оружие, которое лежит в ящиках города.
pub fn found() -> impl Iterator<Item = WeaponName> {
    SHARES.iter().map(|&(name, _)| name)
}

/// Что лежит в этой клетке города.
pub fn arms_in(cell: Cell) -> WeaponName {
    let arms: Vec<WeaponName> = SHARES.iter().flat_map(|&(name, share)| std::iter::repeat_n(name, share)).collect();
    arms[(chance(cell, 100) * arms.len() as f64) as usize]
}
