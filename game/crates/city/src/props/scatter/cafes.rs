use std::f64::consts::PI;
use std::sync::LazyLock;

use shared::city::hash01;
use shared::js::{cos, sin};

use super::{StreetSpace, is_in_tile};
use crate::props::loose::{LooseKind, LooseProp};
use crate::props::street_kit::{Prop, StreetKit};
use shared::city::TILE_SIZE;

/// Летнее кафе на карте.
struct CafeSite {
    /// В дециметрах: от них считается и случайное число.
    at: [f64; 2],
    yaw_degrees: f64,
    is_wide: bool,
}

static SITES: LazyLock<Vec<CafeSite>> = LazyLock::new(|| {
    let table = include_str!("../../../data/cafes.txt");
    let site = |line: &str| {
        let [x, y, yaw, width] = line.split(' ').map(|n| n.parse::<i32>().expect("таблица из целых чисел")).collect::<Vec<_>>()[..]
        else {
            panic!("в строке таблицы кафе не четыре числа: {line}")
        };
        CafeSite { at: [x, y].map(f64::from), yaw_degrees: f64::from(yaw), is_wide: width >= 60 }
    };
    table.lines().map(site).collect()
});

/// Ставит летние кафе по списку мест: одни сеткой со стульями для посетителей, другие свободными столами.
pub fn place_cafes(origin: [f64; 2], space: &mut impl StreetSpace, kit: &mut StreetKit<'_>) {
    let [left, bottom] = origin;
    for site in SITES.iter() {
        let [x, y] = site.at.map(|v| v / 10.0);
        if !is_in_tile(origin, [x, y]) {
            continue;
        }
        let yaw = site.yaw_degrees * PI / 180.0;
        let (c, s) = (cos(yaw), sin(yaw));
        let roll = hash01(site.at[0], site.at[1]);
        let along = |[x, y]: [f64; 2], along: f64| [x + c * along, y + s * along];
        let spots_of = |center: [f64; 2]| [-1.75, 0.0, 1.75].map(|shift| along(center, shift));
        let centers = [0.0, 1.6, -1.6, 3.2, -3.2, 5.0, -5.0].map(|shift| [x + c * shift + s * 0.25, y + s * shift - c * 0.25]);
        let fits = |&center: &[f64; 2]| {
            let [cx, cy] = center;
            cx >= left + 3.0
                && cy >= bottom + 3.0
                && cx <= left + TILE_SIZE - 3.0
                && cy <= bottom + TILE_SIZE - 3.0
                && !space.is_near_door(center, 4.2)
                && spots_of(center).into_iter().all(|spot| space.is_free(spot, 0.8, 0.0))
        };
        let Some(center) = centers.into_iter().find(fits) else { continue };
        spots_of(center).into_iter().for_each(|spot| space.occupy(spot, 1.1));
        if !(site.is_wide && roll < 0.5) {
            kit.place(Prop::Cafe { tables: 2 }, [center[0] - left, center[1] - bottom, 0.16], yaw, roll);
            continue;
        }
        let heading = PI / 2.0 - yaw;
        for shift in [-1.45, 1.45] {
            let table = along(center, shift);
            kit.spots.loose.push(LooseProp::new(LooseKind::Table, table, heading, roll));
            for k in 0..3 {
                let k = f64::from(k);
                let angle = heading + k * 2.094 + roll * 2.0 + shift;
                let at = [table[0] + sin(angle) * 0.72, table[1] + cos(angle) * 0.72];
                kit.spots.loose.push(LooseProp::new(LooseKind::Chair, at, angle + PI, (roll * 7.0 + k * 0.13) % 1.0));
            }
        }
    }
}
