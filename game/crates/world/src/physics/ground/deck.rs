use shared::city::{Road, tile_index_at};
use shared::driving::surface::RaisedBridge;
use shared::math::length2;

use super::cells::{CellMemory, distance_to_segment, share_along};
use super::road_index::RoadIndex;
use super::{CityGround, GROUND_HEIGHT};

/// На такую ступеньку можно подняться.
const MAX_STEP: f64 = 1.1;

/// Отрезок приподнятой дороги.
struct DeckPiece {
    is_palace_bridge: bool,
    start: [f64; 2],
    along: [f64; 2],
    start_height: f64,
    rise: f64,
    /// Докуда от оси тянется полотно.
    reach: f64,
}

pub struct DeckMap {
    cells: CellMemory<Vec<DeckPiece>>,
    /// Номер названия Дворцового моста.
    palace_bridge: usize,
}

fn pieces_of(road: &Road, palace_bridge: usize) -> impl Iterator<Item = DeckPiece> {
    let side = if road.has_own_deck {
        0.5
    } else if road.is_over_water {
        2.1
    } else {
        0.9
    };
    (0..road.point_count().saturating_sub(1)).filter_map(move |index| {
        let (start_height, end_height) = (road.height(index), road.height(index + 1));
        if !road.is_bridge && start_height < 0.3 && end_height < 0.3 {
            return None;
        }
        let (start, end) = (road.point(index), road.point(index + 1));
        Some(DeckPiece {
            is_palace_bridge: palace_bridge != 0 && road.name_index == palace_bridge,
            start,
            along: [end[0] - start[0], end[1] - start[1]],
            start_height,
            rise: end_height - start_height,
            reach: road.width / 2.0 + side,
        })
    })
}

impl DeckMap {
    pub fn new(palace_bridge: usize) -> Self {
        Self { cells: CellMemory::new(), palace_bridge }
    }

    pub fn height(&self, roads: &[Road], index: &RoadIndex, gap: Option<&RaisedBridge>, at: [f64; 2], level: f64) -> Option<f64> {
        let pieces = self.cells.get(at[0], at[1], |cell| {
            let near = index.elevated_in(tile_index_at(cell.x, cell.y));
            near.iter()
                .flat_map(|&road| pieces_of(&roads[road], self.palace_bridge))
                .filter(|piece| distance_to_segment([cell.x, cell.y], piece.start, piece.along) < cell.reach + piece.reach)
                .collect()
        })?;
        let mut highest = -9.0;
        for piece in pieces {
            let t = share_along(at, piece.start, piece.along);
            let away = [piece.start[0] + piece.along[0] * t - at[0], piece.start[1] + piece.along[1] * t - at[1]];
            if length2(away[0], away[1]) >= piece.reach {
                continue;
            }
            let height = piece.start_height + piece.rise * t + GROUND_HEIGHT;
            let is_gap = || piece.is_palace_bridge && gap.is_some_and(|bridge| bridge.is_over_gap(at[0], at[1]));
            if height < level + MAX_STEP && height > highest && !is_gap() {
                highest = height;
            }
        }
        (highest > -9.0).then_some(highest)
    }
}

impl CityGround {
    /// Попадает ли точка моста на соседнюю дорогу той же высоты. `own_road` и `direction`: дорога, по которой едем, и куда.
    pub fn is_on_another_road(&self, own_road: usize, [x, y]: [f64; 2], height: f64, direction: [f64; 2]) -> bool {
        let others = self.roads.elevated_in(tile_index_at(x, y)).iter().filter(|&&road| road != own_road);
        others.map(|&road| &self.city.roads[road]).filter(|road| road.class <= 4).any(|road| {
            (0..road.point_count().saturating_sub(1)).any(|index| {
                let (from, to) = (road.point(index), road.point(index + 1));
                let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
                let length = shared::js::or(length2(dx, dy), 1.0);
                let along = ((x - from[0]) * dx + (y - from[1]) * dy) / length;
                if along < 0.0 || along > length {
                    return false;
                }
                let is_parallel = (direction[0] * dx + direction[1] * dy).abs() / length > 0.9;
                let deck = road.height(index) + (road.height(index + 1) - road.height(index)) * along / length;
                ((x - from[0]) * dy - (y - from[1]) * dx).abs() / length < road.width / 2.0 + if is_parallel { 2.6 } else { -0.2 }
                    && (deck - height).abs() < 1.3
            })
        })
    }
}
