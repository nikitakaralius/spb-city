//! Где поставить игрока: свободное место, взгляд на простор, места для сценок и станции.

use shared::city::{City, StreetNode, project_lon_lat};
use shared::js::{cos, min, sin};
use shared::math::{clamp, length2};
use std::f64::consts::PI;

use super::around::Around;
use super::{Player, VIEWPOINTS};
use crate::physics::ground::{CityGround, WallSegment};

const METRO_ENTRANCE: u8 = 4;
/// Станции, которых нет на карте.
const MISSING_STATIONS: [(&str, [f64; 2]); 2] = [("Фрунзенская", [30.31748, 59.90628]), ("Парк Победы", [30.32182, 59.86633])];

fn is_taken(ground: &CityGround, x: f64, y: f64) -> bool {
    ground.is_inside_building(x, y) || ground.landmark_walls.contains(x, y)
}

/// Место на улице рядом с точкой внутри дома. Вокруг одни дома: сама точка.
pub(super) fn step_outside(ground: &CityGround, [x, y]: [f64; 2]) -> [f64; 2] {
    if !is_taken(ground, x, y) {
        return [x, y];
    }
    let circle = |step: i32| (0..20).map(move |i| [step, i]);
    let point = |[step, i]: [i32; 2]| {
        let (radius, angle) = (f64::from(step) * 2.0, f64::from(i) * 0.31416);
        [x + cos(angle) * radius, y + sin(angle) * radius]
    };
    let is_free = |&[x, y]: &[f64; 2]| {
        let around = [[0.0, 0.0], [1.0, 0.0], [-1.0, 0.0], [0.0, 1.0], [0.0, -1.0]];
        ground.height(x, y, 30.0).is_some() && !around.iter().any(|[dx, dy]| is_taken(ground, x + dx, y + dy))
    };
    (1..80).flat_map(circle).map(point).find(is_free).unwrap_or([x, y])
}

/// Ближайшая к воде земля и её высота.
pub(super) fn find_shore(ground: &CityGround, [x, y]: [f64; 2]) -> Option<([f64; 2], f64)> {
    let circle = |step: i32| {
        (0..16).map(move |i| {
            let (radius, angle) = (f64::from(step) * 4.0, f64::from(i) * 0.3927);
            [x + cos(angle) * radius, y + sin(angle) * radius]
        })
    };
    (1..100).flat_map(circle).find_map(|[x, y]| Some(([x, y], ground.height(x, y, 30.0)?)))
}

/// Поворачивает игрока от близкой стены к простору.
pub(super) fn turn_to_open_view(player: &mut Player, ground: &CityGround) {
    let (x, y, yaw) = (player.x, player.y, player.yaw);
    let free = |angle: f64| {
        let mut distance = 2.0;
        while distance < 40.0 && !ground.is_inside_building(x + sin(angle) * distance, y + cos(angle) * distance) {
            distance += if distance < 12.0 { 2.0 } else { 5.0 };
        }
        distance
    };
    if free(yaw) >= 14.0 {
        return;
    }
    let mut best = (-1.0, yaw);
    for i in 0..24 {
        let side = if i & 1 != 0 { 1.0 } else { -1.0 };
        let turn = side * (f64::from(i) / 2.0).ceil() * PI / 12.0;
        let open = free(yaw + turn) + free(yaw + turn + 0.18) * 0.3 + free(yaw + turn - 0.18) * 0.3;
        let score = min(38.0, open) - turn.abs() * 3.0;
        best = if score > best.0 { (score, yaw + turn) } else { best };
    }
    player.yaw = best.1;
}

/// Поворачивает к той из сторон, где дальше до домов.
pub(super) fn look_at_open_side(player: &mut Player, ground: &CityGround) {
    let mut best = (0.0, 0.0);
    for turn in 0..16 {
        let yaw = f64::from(turn) * 0.3927;
        let mut distance = 3.0;
        while distance < 60.0 && !ground.is_inside_building(player.x + sin(yaw) * distance, player.y + cos(yaw) * distance) {
            distance += 4.0;
        }
        best = if distance > best.0 { (distance, yaw) } else { best };
    }
    player.yaw = best.1;
}

/// Отводит игрока от домов до двух метров.
pub(super) fn step_away_from_walls(player: &mut Player, ground: &CityGround) {
    let mut away = [0.0; 2];
    for i in 0..16 {
        let angle = f64::from(i) * 0.3927;
        for radius in [1.2, 2.4] {
            if ground.is_inside_building(player.x + sin(angle) * radius, player.y + cos(angle) * radius) {
                away = [away[0] - sin(angle) / radius, away[1] - cos(angle) / radius];
            }
        }
    }
    let length = length2(away[0], away[1]);
    if length < 0.4 {
        return;
    }
    let mut step = 2.4;
    while step > 0.5 {
        let (x, y) = (player.x + away[0] / length * step, player.y + away[1] / length * step);
        if !ground.is_inside_building(x, y) && ground.height(x, y, 30.0).is_some() {
            (player.x, player.y) = (x, y);
            return;
        }
        step -= 0.6;
    }
}

/// Наклон взгляда у видовой точки с этим местом.
pub(super) fn viewpoint_pitch(at: [f64; 2]) -> Option<f64> {
    VIEWPOINTS.iter().find(|point| point.at == at).map(|point| point.pitch).filter(|&pitch| pitch != 0.0)
}

fn squared_distance(from: [f64; 2], to: [f64; 2], [x, y]: [f64; 2]) -> f64 {
    let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
    let t = clamp(((x - from[0]) * dx + (y - from[1]) * dy) / (dx * dx + dy * dy + 1e-9), 0.0, 1.0);
    let gap = [from[0] + dx * t - x, from[1] + dy * t - y];
    gap[0] * gap[0] + gap[1] * gap[1]
}

/// Ближайшее место без стен, воды, дорог и сценок. `is_busy`: стоит ли ближе этого радиуса сценка.
pub fn find_clear_spot(around: &Around<'_>, center: [f64; 2], radius: f64, is_busy: impl Fn([f64; 2], f64) -> bool) -> Option<[f64; 2]> {
    let ground = around.ground;
    let is_open = |[x, y]: [f64; 2]| {
        (0..9).all(|probe| {
            let (reach, angle) = (if probe == 0 { 0.0 } else { radius }, f64::from(probe) * 0.7854);
            let (x, y) = (x + cos(angle) * reach, y + sin(angle) * reach);
            !is_taken(ground, x, y) && !ground.is_water(x, y)
        })
    };
    let is_by_wall =
        |at: [f64; 2]| ground.landmark_walls.segments.iter().any(|WallSegment { from, to, .. }| squared_distance(*from, *to, at) < radius * radius);
    let is_on_road = |at: [f64; 2]| {
        ground.roads_near(at[0], at[1], 1).iter().map(|&road| &ground.city.roads[road]).filter(|road| road.class <= 4).any(|road| {
            let reach = road.width / 2.0 + radius;
            (1..road.point_count()).any(|index| squared_distance(road.point(index - 1), road.point(index), at) < reach * reach)
        })
    };
    let mut distance = 0.0;
    while distance < 90.0 {
        let mut angle = 0.0;
        while angle < 6.28 {
            let at = [center[0] + cos(angle) * distance, center[1] + sin(angle) * distance];
            if is_open(at) && !is_by_wall(at) && !is_on_road(at) && !is_busy(at, radius) {
                return Some(at);
            }
            angle += if distance == 0.0 { 7.0 } else { 4.0 / distance };
        }
        distance += 4.0;
    }
    None
}

/// Станции метро города и где у них вход, по алфавиту.
pub fn metro_stations(city: &City) -> Vec<(String, [f64; 2])> {
    let mut stations: Vec<(String, [f64; 2])> = Vec::new();
    for &StreetNode { kind, x, y, value, .. } in &city.street_nodes {
        if kind != METRO_ENTRANCE || value == 0 {
            continue;
        }
        let name = crate::physics::surroundings::without_entrance_number(city.name(value as usize));
        if !stations.iter().any(|(known, _)| known == name) {
            stations.push((name.to_owned(), [x, y]));
        }
    }
    stations.sort_by_key(|(name, _)| alphabet_key(name));
    for (name, [lon, lat]) in MISSING_STATIONS {
        if !stations.iter().any(|(known, _)| known == name) {
            stations.push((name.to_owned(), project_lon_lat(lon, lat)));
        }
    }
    stations
}

/// Порядок русских названий: «ё» рядом с «е», регистр и знаки не важны.
fn alphabet_key(name: &str) -> String {
    name.to_lowercase().replace('ё', "е").replace('-', " ")
}
