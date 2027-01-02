use std::collections::HashMap;

use shared::city::Road;
use shared::js::{max, min, or};
use shared::math::length2;
use world::physics::ground::{CityGround, WallSegment};

/// Короче этого остаток стены не ставят.
const SHORTEST_PIECE: f64 = 0.5;

struct Crossing {
    from: [f64; 2],
    to: [f64; 2],
    half_width: f64,
}

/// Отрезки дорог, по которым ездят машины.
fn crossings<'a>(roads: impl IntoIterator<Item = &'a Road>) -> Vec<Crossing> {
    let drivable = roads.into_iter().filter(|road| road.class <= 3 && road.width >= 4.0);
    let pieces = |road: &'a Road| {
        let half_width = road.width / 2.0 + 0.4;
        (1..road.point_count()).map(move |i| Crossing { from: road.point(i - 1), to: road.point(i), half_width })
    };
    drivable.flat_map(pieces).collect()
}

/// Где на стене дорога проходит насквозь: от и до в метрах.
fn gap_at(wall: &WallSegment, [dx, dy]: [f64; 2], length: f64, road: &Crossing) -> Option<[f64; 2]> {
    let ([wx, wy], [vx, vy]) = (wall.from, wall.to);
    let ([ax, ay], [bx, by]) = (road.from, road.to);
    let is_apart = max(ax, bx) < min(wx, vx) || min(ax, bx) > max(wx, vx) || max(ay, by) < min(wy, vy) || min(ay, by) > max(wy, vy);
    if is_apart {
        return None;
    }
    let side_a = dx * (ay - wy) - dy * (ax - wx);
    let side_b = dx * (by - wy) - dy * (bx - wx);
    let (road_dx, road_dy) = (bx - ax, by - ay);
    let side_start = road_dx * (wy - ay) - road_dy * (wx - ax);
    let side_end = road_dx * (vy - ay) - road_dy * (vx - ax);
    if side_a * side_b >= 0.0 || side_start * side_end >= 0.0 {
        return None;
    }
    let along = side_start / (side_start - side_end) * length;
    let crossness = (dx * road_dy - dy * road_dx).abs() / (length * or(length2(road_dx, road_dy), 1.0));
    let half = road.half_width / max(0.3, crossness);
    Some([along - half, along + half])
}

/// Режет стены там, где сквозь них идёт проезжая дорога: арки и ворота.
pub fn cut_walls_at_roads<'a>(walls: &[WallSegment], roads: impl IntoIterator<Item = &'a Road>) -> Vec<WallSegment> {
    let crossings = crossings(roads);
    let mut pieces = Vec::with_capacity(walls.len());
    for wall in walls {
        let [dx, dy] = [wall.to[0] - wall.from[0], wall.to[1] - wall.from[1]];
        let length = or(length2(dx, dy), 1.0);
        let mut gaps: Vec<[f64; 2]> = crossings.iter().filter_map(|road| gap_at(wall, [dx, dy], length, road)).collect();
        if gaps.is_empty() {
            pieces.push(*wall);
            continue;
        }
        gaps.sort_by(|a, b| a[0].total_cmp(&b[0]));
        let mut keep = |from: f64, to: f64| {
            if to - from > SHORTEST_PIECE {
                let at = |along: f64| [wall.from[0] + dx * along / length, wall.from[1] + dy * along / length];
                pieces.push(WallSegment { from: at(from), to: at(to), ..*wall });
            }
        };
        let mut cursor = 0.0;
        for [start, end] in gaps {
            keep(cursor, start);
            cursor = max(cursor, end);
        }
        keep(cursor, length);
    }
    pieces
}

/// Стены плиток с проездами. Плитка режется один раз, пока её стены не сменятся.
#[derive(Clone, Debug, Default)]
pub struct RoadGaps {
    tiles: HashMap<Option<usize>, (u64, Vec<WallSegment>)>,
}

impl RoadGaps {
    /// `near`: точка в этой плитке, вокруг неё берутся дороги.
    pub fn walls(&mut self, ground: &CityGround, tile: Option<usize>, near: [f64; 2]) -> &[WallSegment] {
        let revision = ground.walls.revision(tile);
        let known = self.tiles.entry(tile).or_insert((u64::MAX, Vec::new()));
        if known.0 != revision {
            let roads = ground.roads_near(near[0], near[1], 1);
            *known = (revision, cut_walls_at_roads(ground.wall_segments(tile), roads.iter().map(|&road| &ground.city.roads[road])));
        }
        &known.1
    }
}
