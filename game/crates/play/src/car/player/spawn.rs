use shared::city::Road;
use shared::driving::rules::Lane;
use shared::js::{atan2, cos, max, min, or, sin};
use shared::math::{clamp, length2};

use super::PlayerCar;
use super::fit::{CarSpot, can_place};
use crate::car::obstacles::CarStreet;

const MAX_ROAD_DISTANCE: f64 = 260.0;
const CURB_GAP: f64 = 1.2;
const MOST_PIECES: usize = 40;
/// Насколько вперёд и назад от ближайшей точки дороги искать место.
const SHIFTS: [f64; 7] = [0.0, 5.0, -5.0, 11.0, -11.0, 18.0, -18.0];

/// Какое место нужно.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Wanted {
    /// Не ближе этого, ноль: всё равно.
    pub min_distance: f64,
    pub is_at_curb: bool,
}

/// Прямой участок дороги рядом. Чем меньше оценка, тем он лучше.
struct Piece<'a> {
    score: f64,
    road: &'a Road,
    start: usize,
    nearest: f64,
    length: f64,
    way: [f64; 2],
}

fn height_at(road: &Road, start: usize, t: f64) -> f64 {
    road.height(start) + (road.height(start + 1) - road.height(start)) * t
}

fn rank<'a>(roads: impl Iterator<Item = &'a Road>, [x, y]: [f64; 2], ground: f64) -> Vec<Piece<'a>> {
    let mut pieces = Vec::new();
    for road in roads.filter(|road| road.class <= 3 && road.width >= 4.0) {
        for start in 0..road.point_count().saturating_sub(1) {
            let ([ax, ay], [bx, by]) = (road.point(start), road.point(start + 1));
            let (dx, dy) = (bx - ax, by - ay);
            let length = or(length2(dx, dy), 1.0);
            let t = clamp(((x - ax) * dx + (y - ay) * dy) / (length * length), 0.0, 1.0);
            let distance = length2(ax + dx * t - x, ay + dy * t - y);
            if distance > MAX_ROAD_DISTANCE {
                continue;
            }
            let step = max(0.0, (height_at(road, start, t) + 0.15 - ground).abs() - 0.6);
            let score = distance
                + if road.class == 3 { 8.0 } else { 0.0 }
                + if length < 9.0 { 6.0 } else { 0.0 }
                + step * if ground < 30.0 { 14.0 } else { 0.0 };
            pieces.push(Piece { score, road, start, nearest: t, length, way: [dx / length, dy / length] });
        }
    }
    pieces.sort_by(|a, b| a.score.total_cmp(&b.score));
    pieces
}

fn lane_middle(road: &Road) -> f64 {
    match (road.is_one_way, road.width > 9.0) {
        (true, true) => road.width / 4.0,
        (true, false) => 0.0,
        (false, _) => min(road.width / 4.0, 3.2),
    }
}

/// Куда по этой дороге ехать машине с курсом `heading`.
fn travel_direction(road: &Road, way: [f64; 2], heading: f64) -> i8 {
    let ruled = road.rules.as_ref().and_then(|rules| rules.direction).filter(|&direction| direction != 0);
    ruled.unwrap_or_else(|| {
        if road.is_one_way || way[0] * sin(heading) + way[1] * cos(heading) >= 0.0 { 1 } else { -1 }
    })
}

/// Сколько метров от оси дороги до места, вправо по ходу.
fn lane_offset(road: &Road, direction: i8, is_at_curb: bool) -> f64 {
    if is_at_curb {
        return road.width / 2.0 - CURB_GAP;
    }
    let lanes = road.rules.as_ref().and_then(|rules| rules.lanes.as_ref());
    let lane_count = lanes.map_or(0, |lanes| if direction > 0 { lanes.forward } else { lanes.backward });
    if lane_count == 0 {
        return lane_middle(road);
    }
    let lane = Lane { road, direction, lane_count }.allowed_lane(0, false);
    -f64::from(direction) * road.lane_offset(direction, f64::from(lane))
}

impl PlayerCar {
    /// Ищет на своей стороне дороги место, куда машина встаёт целиком.
    pub(super) fn find_spawn_spot(&self, street: &mut CarStreet<'_>, from: CarSpot, wanted: Wanted) -> Option<CarSpot> {
        let (city, near) = (&street.ground.city, street.ground.roads_near(from.x, from.y, 1));
        let pieces = rank(near.iter().map(|&road| &city.roads[road]), [from.x, from.y], from.ground);
        for Piece { road, start, nearest, length, way: [way_x, way_y], .. } in pieces.into_iter().take(MOST_PIECES) {
            let direction = travel_direction(road, [way_x, way_y], from.heading);
            let (travel, offset) = (f64::from(direction), lane_offset(road, direction, wanted.is_at_curb));
            let [ax, ay] = road.point(start);
            for shift in SHIFTS {
                let along = nearest * length + shift * travel;
                if along < 1.0 || along > length - 1.0 {
                    continue;
                }
                let (x, y) = (ax + way_x * along + way_y * offset * travel, ay + way_y * along - way_x * offset * travel);
                if wanted.min_distance != 0.0 && length2(x - from.x, y - from.y) < wanted.min_distance {
                    continue;
                }
                let deck = road.height(start) + ((road.height(start + 1) - road.height(start)) * along) / length;
                let Some(ground) = street.height(x, y, deck + 0.5).filter(|ground| (ground - deck - 0.15).abs() <= 0.8) else {
                    continue;
                };
                let spot = CarSpot { x, y, heading: atan2(way_x * travel, way_y * travel), ground };
                if can_place(street, self.car.garage.profile, spot) {
                    return Some(spot);
                }
            }
        }
        None
    }
}
