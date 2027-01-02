use shared::city::{TILE_SIZE, WaterPolygon};
use shared::js::{cos, sin};

use super::plan::{CityPlan, tile_origin};
use crate::geometry::is_inside_rings;
use crate::tiles::bounds_of;

/// Дом рядом с плиткой.
struct Footprint {
    bounds: [f64; 4],
    rings: Vec<Vec<[f64; 2]>>,
    /// Низ и верх в четвертях метра.
    base: u16,
    top: u16,
}

/// Дома и вода плитки и её соседей: что задевает точка или луч.
pub struct BuildingHits {
    footprints: Vec<Footprint>,
    ponds: Vec<Vec<[f64; 2]>>,
}

/// Квадрат из пяти точек: середина и углы.
const SQUARE: [[f64; 2]; 5] = [[0.0, 0.0], [1.0, 1.0], [-1.0, 1.0], [1.0, -1.0], [-1.0, -1.0]];

/// Низ обычного дома: выше него арки и надстройки, под ними можно стоять.
pub const GROUND_BASE: u16 = 12;

impl BuildingHits {
    pub fn new(plan: &CityPlan, tile: usize) -> Self {
        let [left, bottom] = tile_origin(tile);
        let [low, high] = [[left - 120.0, bottom - 120.0], [left + TILE_SIZE + 120.0, bottom + TILE_SIZE + 120.0]];
        let buildings = &plan.city.buildings;
        let footprint = |building: usize| {
            let (base, top) = (buildings.base_height_quarters[building], buildings.height_quarters[building]);
            if base > 32 || i32::from(top) - i32::from(base) < 4 {
                return None;
            }
            let rings = plan.rings_of(building);
            let bounds = bounds_of(rings[0].iter().copied());
            let [x0, y0, x1, y1] = bounds;
            (x0 < high[0] && x1 > low[0] && y0 < high[1] && y1 > low[1]).then_some(Footprint { bounds, rings, base, top })
        };
        let footprints = plan.tiles_around(tile).flat_map(|tile| plan.buildings_in(tile)).filter_map(footprint).collect();
        let ponds = plan.city.water.get(&tile).into_iter().flatten();
        let outline = |pond: &WaterPolygon| pond.outline.as_chunks::<2>().0.iter().map(|point| point.map(f64::from)).collect();
        Self { footprints, ponds: ponds.map(outline).collect() }
    }

    /// Внутри ли точка дома, чей низ не выше `max_base` четвертей метра. Обычно `GROUND_BASE`.
    pub fn is_inside(&self, at: [f64; 2], max_base: u16) -> bool {
        let [x, y] = at;
        self.footprints.iter().any(|house| {
            let [x0, y0, x1, y1] = house.bounds;
            house.base <= max_base && x > x0 && x < x1 && y > y0 && y < y1 && is_inside_rings(&house.rings, at)
        })
    }

    /// В воде ли точка самой плитки.
    pub fn is_in_pond(&self, at: [f64; 2]) -> bool {
        self.ponds.iter().any(|outline| is_inside_rings(&[outline], at))
    }

    /// Задевает ли дом или воду хотя бы одна из точек. `offsets`: вперёд и вправо от `at`, если смотреть под углом `angle`.
    pub fn hits_at_offsets(&self, [x, y]: [f64; 2], angle: f64, offsets: impl IntoIterator<Item = [f64; 2]>) -> bool {
        let (c, s) = (cos(angle), sin(angle));
        offsets.into_iter().any(|[along, across]| {
            let at = [x + along * c + across * s, y + along * s - across * c];
            self.is_inside(at, GROUND_BASE) || self.is_in_pond(at)
        })
    }

    /// Задевает ли дом или воду квадрат с половиной стороны `half`.
    pub fn hits_square(&self, at: [f64; 2], half: f64) -> bool {
        self.hits_at_offsets(at, 0.0, SQUARE.map(|[along, across]| [along * half, across * half]))
    }

    /// Сколько до стены по лучу, но не больше `reach`. Дома ниже `min_height` метров не считаются.
    pub fn ray(&self, [x, y]: [f64; 2], [dx, dy]: [f64; 2], reach: f64, min_height: f64) -> f64 {
        let mut nearest = reach;
        for house in &self.footprints {
            let [x0, y0, x1, y1] = house.bounds;
            let is_far = x0 > x + nearest || x1 < x - nearest || y0 > y + nearest || y1 < y - nearest;
            if house.base > GROUND_BASE || f64::from(house.top) < min_height * 4.0 || is_far {
                continue;
            }
            for ring in &house.rings {
                for (i, a) in ring.iter().enumerate() {
                    let b = ring[(i + ring.len() - 1) % ring.len()];
                    let (ex, ey) = (a[0] - b[0], a[1] - b[1]);
                    let det = dx * ey - dy * ex;
                    if det.abs() < 0.000001 {
                        continue;
                    }
                    let (off_x, off_y) = (b[0] - x, b[1] - y);
                    let distance = (off_x * ey - off_y * ex) / det;
                    let along = (off_x * dy - off_y * dx) / det;
                    if distance > 0.0 && distance < nearest && (0.0..=1.0).contains(&along) {
                        nearest = distance;
                    }
                }
            }
        }
        nearest
    }
}
