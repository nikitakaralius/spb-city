//! Расстановка предметов вдоль улиц плитки.

mod cafes;
mod clutter;
mod curb_snow;
mod loose;
mod sidewalk;
mod street_props;
mod tile_space;

pub use cafes::place_cafes;
pub use clutter::scatter_street_clutter;
pub use curb_snow::build_curb_snow;
pub use loose::{Playground, scatter_loose_props, scatter_playground_props};
pub use sidewalk::scatter_sidewalk_furniture;
pub use street_props::place_street_props;
pub use tile_space::{Circle, Placed, TileSpace};

use shared::city::{Road, TILE_SIZE};
use shared::js::atan2;
use shared::math::length2;

/// Что предметы спрашивают у плитки о местах на карте. Точки в координатах города.
pub trait StreetSpace {
    /// До края дороги меньше `gap`.
    fn is_near_road(&self, at: [f64; 2], gap: f64) -> bool;

    fn is_on_lawn(&self, at: [f64; 2]) -> bool;

    /// Круг не задевает дорогу, дома, дорожки и занятые места. `margin`: запас до расчищенных мест.
    fn is_free(&self, at: [f64; 2], radius: f64, margin: f64) -> bool;

    fn occupy(&mut self, at: [f64; 2], radius: f64);

    /// Сколько до стены по лучу, но не больше `reach`.
    fn wall_distance(&self, from: [f64; 2], direction: [f64; 2], reach: f64) -> f64;

    /// Крыльцо или дверь метро ближе `radius`.
    fn is_near_door(&self, at: [f64; 2], radius: f64) -> bool;

    /// Дорожка, дом или вода: снежный вал здесь прерывается.
    fn breaks_snow_bank(&self, at: [f64; 2]) -> bool;

    /// Переход или арка рядом: вал здесь прерывается, чтобы было где пройти.
    fn is_near_crossing(&self, at: [f64; 2]) -> bool;

    /// Дом, машина или дорожка во дворе ближе `radius`.
    fn is_obstructed(&self, at: [f64; 2], radius: f64) -> bool;

    /// Занимает круг, если он свободен.
    fn claim(&mut self, at: [f64; 2], radius: f64) -> bool {
        self.claim_with_margin(at, radius, 0.0)
    }

    fn claim_with_margin(&mut self, at: [f64; 2], radius: f64, margin: f64) -> bool {
        let is_free = self.is_free(at, radius, margin);
        if is_free {
            self.occupy(at, radius);
        }
        is_free
    }
}

/// Плитка ближе пяти с половиной километров от центра.
fn is_central([x, y]: [f64; 2]) -> bool {
    length2(x + 250.0, y + 250.0) < 5400.0
}

fn is_in_tile([left, bottom]: [f64; 2], [x, y]: [f64; 2]) -> bool {
    x >= left && x < left + TILE_SIZE && y >= bottom && y < bottom + TILE_SIZE
}

/// Как идти вдоль тротуаров.
struct CurbWalk {
    narrowest: f64,
    stride: f64,
}

/// Остановка на краю улицы.
struct CurbSpot<'a> {
    road: &'a Road,
    /// 1 слева по порядку точек, -1 справа.
    side: f64,
    /// Номер отрезка, удвоенный: так его считают случайные числа.
    edge: f64,
    /// Пройдено по отрезку и его длина.
    along: f64,
    edge_length: f64,
    /// Точка на оси улицы.
    at: [f64; 2],
    direction: [f64; 2],
    /// От оси к тротуару.
    normal: [f64; 2],
}

impl CurbSpot<'_> {
    fn index(&self) -> f64 {
        self.road.index as f64
    }

    /// Точка на `offset` дальше края улицы.
    fn aside(&self, offset: f64) -> [f64; 2] {
        let reach = self.road.width / 2.0 + offset;
        [self.at[0] + self.normal[0] * reach, self.at[1] + self.normal[1] * reach]
    }

    /// То же место на `distance` дальше вдоль улицы.
    fn forward(&self, distance: f64) -> Self {
        let at = [self.at[0] + self.direction[0] * distance, self.at[1] + self.direction[1] * distance];
        Self { at, ..*self }
    }

    fn yaw(&self) -> f64 {
        atan2(self.direction[1] * self.side, self.direction[0] * self.side)
    }

    /// За точкой тротуара не начинается другая дорога.
    fn has_sidewalk_behind(&self, space: &impl StreetSpace, [x, y]: [f64; 2]) -> bool {
        !space.is_near_road([x + self.normal[0] * 1.6, y + self.normal[1] * 1.6], 0.0)
    }
}

/// Тихая улица на земле, с названием.
fn is_walkable_street(road: &Road, narrowest: f64) -> bool {
    (1..=4).contains(&road.class) && !road.is_bridge && road.heights.is_none() && road.width >= narrowest
}

/// Проходит обе стороны каждой улицы. `first_step`: где первая остановка.
fn walk_curbs<'a>(
    roads: impl Iterator<Item = &'a Road>,
    origin: [f64; 2],
    walk: &CurbWalk,
    first_step: impl Fn(&Road, f64) -> f64,
    mut visit: impl FnMut(&CurbSpot<'a>),
) {
    for road in roads.filter(|road| is_walkable_street(road, walk.narrowest) && road.name_index != 0) {
        for side in [1.0, -1.0] {
            let mut along = first_step(road, side);
            for edge in 1..road.point_count() {
                let [x, y] = road.point(edge - 1);
                let (edge_x, edge_y) = (road.point(edge)[0] - x, road.point(edge)[1] - y);
                let edge_length = length2(edge_x, edge_y);
                if edge_length < 0.1 {
                    continue;
                }
                let direction = [edge_x / edge_length, edge_y / edge_length];
                while along < edge_length {
                    let at = [x + direction[0] * along, y + direction[1] * along];
                    if is_in_tile(origin, at) {
                        let normal = [-direction[1] * side, direction[0] * side];
                        visit(&CurbSpot { road, side, edge: (edge * 2 - 2) as f64, along, edge_length, at, direction, normal });
                    }
                    along += walk.stride;
                }
                along -= edge_length;
            }
        }
    }
}
