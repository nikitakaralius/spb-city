use std::collections::HashMap;

use shared::city::{StreetNode, TILE_SIZE};
use shared::math::length2;

use crate::geometry::houses::Ring;
use crate::geometry::is_inside_rings;
use crate::tiles::ground_mask::points_of;
use crate::tiles::street_tile::parking_bans::ParkingBans;
use crate::tiles::street_tile::site::{Site, is_in_circle};
use crate::tiles::{TREE_CLEARINGS, YARD_CLEARINGS, bounds_of, is_on_bridge_approach, nearest_road};

/// Дом рядом с плиткой и рамка с запасом на ширину машины.
pub(super) struct HouseBox {
    bounds: [f64; 4],
    pub rings: Vec<Ring>,
    pub building: usize,
    pub tile: usize,
}

/// Занятые и запретные места для машин во дворах.
pub(super) struct CarSpots<'a> {
    site: &'a Site<'a>,
    bans: &'a ParkingBans,
    pub houses: Vec<HouseBox>,
    trees: Vec<&'a StreetNode>,
    passages: Vec<&'a [[f64; 2]]>,
    ponds: Vec<Vec<[f64; 2]>>,
    /// Машины по клеткам в шесть метров.
    cars: HashMap<[i32; 2], Vec<[f64; 2]>>,
}

/// Расстояние от точки до стен дома, внутри дома минус один.
fn signed_distance(rings: &[Ring], [x, y]: [f64; 2]) -> f64 {
    if is_inside_rings(rings, [x, y]) {
        return -1.0;
    }
    let mut nearest = 1e9_f64;
    for ring in rings {
        for (i, a) in ring.iter().enumerate() {
            let b = ring[(i + ring.len() - 1) % ring.len()];
            let (ex, ey) = (b[0] - a[0], b[1] - a[1]);
            let t = (((x - a[0]) * ex + (y - a[1]) * ey) / (ex * ex + ey * ey + 0.000001)).clamp(0.0, 1.0);
            nearest = nearest.min(length2(a[0] + ex * t - x, a[1] + ey * t - y));
        }
    }
    nearest
}

fn collect_houses(site: &Site<'_>) -> Vec<HouseBox> {
    const RAISED: f64 = 4.0;
    let [left, bottom] = site.origin;
    let mut boxes = vec![];
    for tile in site.tiles_beside() {
        for building in site.plan.buildings_in(tile) {
            let house = site.plan.house(building);
            if house.base() > RAISED {
                continue;
            }
            let rings = house.rings();
            let [x0, y0, x1, y1] = bounds_of(rings[0].iter().copied());
            if x1 >= left - 4.0 && x0 <= left + TILE_SIZE + 4.0 && y1 >= bottom - 4.0 && y0 <= bottom + TILE_SIZE + 4.0 {
                boxes.push(HouseBox { bounds: [x0 - 1.1, y0 - 1.1, x1 + 1.1, y1 + 1.1], rings, building, tile });
            }
        }
    }
    boxes
}

impl<'a> CarSpots<'a> {
    pub fn new(site: &'a Site<'a>, bans: &'a ParkingBans) -> Self {
        const TREE: u8 = 0;
        let ponds = site.plan.city.water.get(&site.tile).into_iter().flatten();
        Self {
            site,
            bans,
            houses: collect_houses(site),
            trees: site.plan.street_nodes.in_tile(site.tile).filter(|node| node.kind == TREE).collect(),
            passages: site.plan.passages_in(site.tile).map(|passage| passage.path.as_chunks::<2>().0).collect(),
            ponds: ponds.map(|pond| points_of(&pond.outline).collect()).collect(),
            cars: HashMap::new(),
        }
    }

    /// Внутри дома или ближе `gap` к его стене.
    pub fn is_near_wall(&self, at: [f64; 2], gap: f64) -> bool {
        let [x, y] = at;
        self.houses.iter().any(|house| {
            let [x0, y0, x1, y1] = house.bounds;
            x > x0 && x < x1 && y > y0 && y < y1 && signed_distance(&house.rings, at) < gap
        })
    }

    /// Занимает место под машину, если рядом нет домов, дорог, деревьев, воды и других машин.
    pub fn claim(&mut self, at: [f64; 2], direction: [f64; 2]) -> bool {
        let is_free = self.site.is_in_tile(at)
            && !self.is_near_car(at, direction)
            && !self.is_in_forbidden_place(at)
            && ![-1.7, 0.0, 1.7]
                .iter()
                .any(|offset| self.is_near_wall([at[0] + direction[0] * offset, at[1] + direction[1] * offset], 1.15));
        if is_free {
            self.cars.entry(cell_of(at)).or_default().push(at);
        }
        is_free
    }

    fn is_near_car(&self, at: [f64; 2], direction: [f64; 2]) -> bool {
        let [column, row] = cell_of(at);
        let around = (-1..=1).flat_map(|i| (-1..=1).map(move |j| [column + i, row + j]));
        around.filter_map(|cell| self.cars.get(&cell)).flatten().any(|other| {
            let (dx, dy) = (other[0] - at[0], other[1] - at[1]);
            let along = (dx * direction[0] + dy * direction[1]).abs();
            let across = (dx * direction[1] - dy * direction[0]).abs();
            (along < 5.2 && across < 2.3) || length2(dx, dy) < 3.4
        })
    }

    fn is_in_forbidden_place(&self, at: [f64; 2]) -> bool {
        let near = |[x, y]: [f64; 2], radius: f64| is_in_circle(at, [x, y, radius]);
        is_on_bridge_approach(at, 3.0)
            || self.bans.is_at_entrance(at)
            || nearest_road(&self.site.segments, at[0], at[1], 1.3).is_some()
            || self.trees.iter().any(|tree| near([tree.x, tree.y], 2.6))
            || self.passages.iter().any(|path| path.iter().any(|&point| near(point, 7.0)))
            || TREE_CLEARINGS.iter().any(|&[x, y, radius]| near([x, y], radius + 3.0))
            || self.site.plan.clear_spots.iter().any(|spot| near([spot.x, spot.y], spot.radius + 2.4))
            || YARD_CLEARINGS.iter().any(|&circle| is_in_circle(at, circle))
            || self.ponds.iter().any(|outline| is_inside_rings(&[outline], at) || outline.iter().any(|&point| near(point, 5.0)))
    }
}

fn cell_of(at: [f64; 2]) -> [i32; 2] {
    at.map(|v| (v / 6.0).floor() as i32)
}
