//! Ручные правки домов: цвет, высота, вид, магазины.

use std::collections::HashMap;

use super::buildings::Buildings;
use super::fix_tables::{BuildingOverride, FIXES};
use super::grid::tile_index_at;
use crate::geometry::Rgb;
use crate::js;
use crate::math::length2;

const PLACES_WITHOUT_SHOPS: [[f64; 2]; 2] = [[1860.6, 1045.2], [-226.4, 1591.4]];

const PLACES_WITH_STYLE: [([f64; 2], u8); 9] = [
    ([1860.6, 1045.2], 4),
    ([3874.8, -1601.2], 4),
    ([302.0, 1390.6], 11),
    ([332.6, 1300.4], 11),
    ([315.2, 1385.2], 11),
    ([322.4, 1467.4], 11),
    ([-132.8, 1513.8], 11),
    ([-71.8, 1559.4], 11),
    ([-2666.6, 4558.8], 6),
];

struct Avenue {
    street: &'static str,
    min: [f64; 2],
    max: [f64; 2],
}

const AVENUES_WITH_OLD_HOUSES: [Avenue; 4] = [
    Avenue { street: "Московский проспект", min: [30.0, -10100.0], max: [420.0, -3400.0] },
    Avenue { street: "проспект Стачек", min: [-3450.0, -8200.0], max: [-2900.0, -6900.0] },
    Avenue { street: "Ивановская улица", min: [6500.0, -7520.0], max: [7300.0, -7000.0] },
    Avenue { street: "Среднеохтинский проспект", min: [5350.0, 500.0], max: [5600.0, 2300.0] },
];

const AVENUE_HOUSE_MIN_QUARTERS: u16 = 14 * 4;

fn is_near(a: [f64; 2], b: [f64; 2]) -> bool {
    (a[0] - b[0]).abs() < 0.3 && (a[1] - b[1]).abs() < 0.3
}

/// Дома, чей контур начинается в этой точке.
fn buildings_at(buildings: &Buildings, at: [f64; 2]) -> Vec<usize> {
    (0..buildings.count).filter(|&building| is_near(buildings.first_point_of(building), at)).collect()
}

/// Дома без стен: верх опущен до основания.
pub(super) fn flatten_roof_bases(buildings: &mut Buildings) {
    let bases = FIXES.roof_bases();
    for building in 0..buildings.count {
        let at = buildings.first_point_of(building);
        if let Some(base) = bases.iter().find(|base| is_near(base.at, at)) {
            if let Some(quarters) = base.base_quarters {
                buildings.base_height_quarters[building] = quarters;
            }
            buildings.height_quarters[building] = buildings.base_height_quarters[building];
        }
    }
}

/// Дома без магазинов и дома с заданным видом фасада.
pub(super) fn fix_shops_and_styles(buildings: &mut Buildings) {
    let painted = FIXES.painted();
    for &spot in painted[0].spots.iter().chain(&PLACES_WITHOUT_SHOPS) {
        for building in buildings_at(buildings, spot) {
            buildings.no_shops[building] = true;
        }
    }
    for (spot, style) in PLACES_WITH_STYLE {
        for building in buildings_at(buildings, spot) {
            buildings.style[building] = style;
        }
    }
}

/// Дома, покрашенные в свой цвет: цвет добавляется в палитру.
pub(super) fn paint_buildings(buildings: &mut Buildings, palette: &mut Vec<Rgb>) {
    for painted in FIXES.painted() {
        palette.push(painted.color);
        for spot in painted.spots {
            for building in buildings_at(buildings, spot) {
                buildings.wall_color[building] = palette.len() as u16;
            }
        }
    }
}

fn palette_index(palette: &mut Vec<Rgb>, color: Rgb) -> u16 {
    let found = palette.iter().position(|entry| *entry == color).unwrap_or_else(|| {
        palette.push(color);
        palette.len() - 1
    });
    found as u16 + 1
}

fn apply_override(buildings: &mut Buildings, palette: &mut Vec<Rgb>, building: usize, fix: &BuildingOverride) {
    if let Some(color) = fix.wall_color {
        buildings.wall_color[building] = palette_index(palette, color);
    }
    if let Some(color) = fix.roof_color {
        buildings.roof_color[building] = palette_index(palette, color);
    }
    if fix.height < 0.0 {
        buildings.height_quarters[building] = buildings.base_height_quarters[building];
    } else if fix.height > 0.0 {
        buildings.height_quarters[building] = js::to_u16(fix.height * 4.0);
    }
    if let Some(style) = fix.style {
        buildings.style[building] = style;
        buildings.no_shops[building] |= style == 6;
    }
    if fix.has_no_roof_details {
        buildings.no_shops[building] = true;
        buildings.flags[building] |= 1;
    }
    if fix.is_flat_roof {
        buildings.roof_shape[building] = 0;
        buildings.roof_height_quarters[building] = 0;
    }
}

/// Ручные правки отдельных домов. Если на место их две, верна последняя.
pub(super) fn apply_building_overrides(buildings: &mut Buildings, palette: &mut Vec<Rgb>) {
    let fixes = FIXES.overrides();
    let spot_key = |at: [f64; 2]| at.map(|v| js::round(v * 5.0) as i64);
    let by_spot: HashMap<_, _> = fixes.iter().map(|fix| (spot_key(fix.at), fix)).collect();
    for building in 0..buildings.count {
        if let Some(fix) = by_spot.get(&spot_key(buildings.first_point_of(building))) {
            apply_override(buildings, palette, building, fix);
        }
    }
}

/// Высокие дома вдоль этих проспектов получают вид фасада старых домов.
pub(super) fn restyle_avenue_houses(buildings: &mut Buildings, names: &[String]) {
    for avenue in &AVENUES_WITH_OLD_HOUSES {
        let Some(street) = names.iter().position(|name| name == avenue.street) else { continue };
        for building in 0..buildings.count {
            let is_tall_khrushchev =
                buildings.style[building] == 2 && (AVENUE_HOUSE_MIN_QUARTERS..120).contains(&buildings.height_quarters[building]);
            if usize::from(buildings.street[building]) != street + 1 || !is_tall_khrushchev {
                continue;
            }
            let at = buildings.first_point_of(building);
            if (0..2).all(|axis| at[axis] > avenue.min[axis] && at[axis] < avenue.max[axis]) {
                buildings.style[building] = 1;
            }
        }
    }
}

const WRONG_BUILDING_SPOTS: [[f64; 2]; 4] = [[-3061.9, -757.5], [-3026.0, -709.2], [-4770.3, -8899.8], [-2824.0, -6684.0]];

/// Плитки вокруг точки с шагом 400 метров, за краем города `None`.
fn tiles_around([x, y]: [f64; 2]) -> impl Iterator<Item = Option<usize>> {
    let steps = [-400.0, 0.0, 400.0];
    steps.into_iter().flat_map(move |dy| steps.into_iter().map(move |dx| tile_index_at(x + dx, y + dy)))
}

/// Понижает до метра ошибочные дома у заданных точек.
pub(super) fn flatten_wrong_buildings(buildings: &mut Buildings) {
    for [x, y] in WRONG_BUILDING_SPOTS {
        let (mut best, mut best_distance) = (None, 14.0);
        for building in tiles_around([x, y]).flat_map(|tile| buildings.in_tile(tile)) {
            if buildings.base_height_quarters[building] > 9 {
                continue;
            }
            let outline = buildings.outline_of(building);
            let count = outline.len() as f64;
            let (mut center_x, mut center_y) = (0.0, 0.0);
            for index in outline {
                let point = buildings.point(index);
                center_x += point[0] / count;
                center_y += point[1] / count;
            }
            let distance = length2(center_x - x, center_y - y);
            if distance < best_distance {
                best_distance = distance;
                best = Some(building);
            }
        }
        if let Some(building) = best {
            buildings.height_quarters[building] = 1;
            buildings.style[building] = 8;
            buildings.flags[building] &= !3;
        }
    }
}

/// Высота и вид дома на юге, он узнаётся по двум углам.
pub(super) fn patch_district_building(buildings: &mut Buildings) {
    const CORNERS: [[f64; 2]; 2] = [[7020.0, 12274.0], [7116.0, 12464.0]];
    for tile in tiles_around([7073.0, 12392.0]) {
        for building in buildings.in_tile(tile) {
            let has = |corner: [f64; 2]| {
                buildings.outline_of(building).any(|index| {
                    let [x, y] = buildings.point(index);
                    length2(x - corner[0], y - corner[1]) < 3.0
                })
            };
            if CORNERS.into_iter().all(has) {
                buildings.height_quarters[building] = 4;
                buildings.style[building] = 8;
            }
        }
    }
}
