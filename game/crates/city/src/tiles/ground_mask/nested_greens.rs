use shared::city::{GreenPolygon, TILE_COLUMNS};

use super::points_of;
use crate::geometry::is_inside_rings;
use crate::tiles::CityPlan;

/// Площадь контура, точки по кругу.
pub(in crate::tiles) fn ring_area(points: &[[f64; 2]]) -> f64 {
    let next = points.iter().cycle().skip(1);
    let doubled = points.iter().zip(next).fold(0.0, |sum, (a, b)| sum + (a[0] * b[1] - b[0] * a[1]));
    (doubled / 2.0).abs()
}

fn is_pitch(green: &GreenPolygon) -> bool {
    green.kind == 5 && !green.is_hole
}

/// Лежит ли внутри участка спортивная площадка поменьше.
fn has_pitch_inside(greens: &[GreenPolygon], outer: &GreenPolygon) -> bool {
    let outline: Vec<[f64; 2]> = points_of(&outer.outline).collect();
    let outer_area = ring_area(&outline);
    greens.iter().filter(|other| !std::ptr::eq(*other, outer) && is_pitch(other)).any(|other| {
        let inner: Vec<[f64; 2]> = points_of(&other.outline).collect();
        let count = inner.len() as f64;
        let center = inner.iter().fold([0.0, 0.0], |[x, y], point| [x + point[0] / count, y + point[1] / count]);
        let area = ring_area(&inner);
        is_inside_rings(&[&outline], center) && area < outer_area * 0.85 && area > outer_area * 0.1
    })
}

/// Есть ли внутри спортивной площадки другая: тогда внешняя это дорожка вокруг поля. Площадку на краю плитки смотрит и у соседей.
pub(in crate::tiles) fn has_nested_green(plan: &CityPlan, tile: usize, green: &GreenPolygon) -> bool {
    const SIDES: [isize; 4] = [1, -1, TILE_COLUMNS as isize, -(TILE_COLUMNS as isize)];
    let greens_of = |tile: usize| plan.city.greens.get(&tile).map_or(&[][..], Vec::as_slice);
    let touches = |other: &GreenPolygon| {
        let is_shared = |a: &[f64; 2]| points_of(&other.outline).any(|b| (a[0] - b[0]).abs() + (a[1] - b[1]).abs() < 1.2);
        points_of(&green.outline).filter(is_shared).count() > 1
    };
    has_pitch_inside(greens_of(tile), green)
        || SIDES.iter().filter_map(|&offset| tile.checked_add_signed(offset)).any(|tile| {
            let greens = greens_of(tile);
            greens.iter().any(|other| is_pitch(other) && touches(other) && has_pitch_inside(greens, other))
        })
}
