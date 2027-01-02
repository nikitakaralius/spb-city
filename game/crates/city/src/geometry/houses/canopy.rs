use shared::geometry::Rgb;
use shared::js::round;
use shared::math::length2;
use shared::people::pick_at;

use super::outline::{doubled_area, edges, length_of};
use super::{Boxed, House, OutlineMetrics, Ring, add_box};
use crate::geometry::is_inside_rings;
use crate::tiles::{CityPlan, RoadSegment, TileMeshBuilder, nearest_road, road_segments};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CanopyKind {
    FuelStation,
    Platform,
    Plain,
}

/// Навес на стойках.
#[derive(Clone, Debug)]
pub struct Canopy {
    pub kind: CanopyKind,
    pub bottom: f64,
    pub top: f64,
    pub color: Rgb,
    /// Чем отделан край, `None`: как у самого дома.
    pub wall_style: Option<u8>,
    pub post_half_width: f64,
    pub post_spacing: f64,
    /// Отступ стоек от края.
    pub inset: f64,
    /// Дороги, дорожки и рельсы: на них стойки не ставятся.
    pub obstacles: Vec<RoadSegment>,
}

fn segments_of(points: impl Iterator<Item = [f64; 2]> + Clone, half_width: f64, class: u8) -> impl Iterator<Item = RoadSegment> {
    points.clone().zip(points.skip(1)).map(move |(from, to)| RoadSegment { from, to, half_width, class })
}

/// Широкие дорожки плитки: `half_width` по виду дорожки.
pub(super) fn path_segments(plan: &CityPlan, tile: usize, half_width: impl Fn(u8) -> f64) -> Vec<RoadSegment> {
    let wide = plan.paths.in_tile(tile).filter(|path| path.kind > 1);
    wide.flat_map(|path| segments_of(path.points().collect::<Vec<_>>().into_iter(), half_width(path.kind), 3)).collect()
}

fn is_fuel_brand(name: &str) -> bool {
    const BRANDS: [&str; 11] =
        ["лукойл", "газпром", "роснефть", "neste", "shell", "татнефть", "птк", "азс", "teboil", "линос", "circle"];
    let name = name.to_lowercase();
    BRANDS.iter().any(|brand| name.contains(brand))
}

/// Какой навес построить вместо стен.
pub fn describe_canopy(plan: &CityPlan, house: House<'_>, rings: &[Ring], tile: usize, metrics: &OutlineMetrics) -> Canopy {
    let track_points = |line: &[f32]| line.as_chunks::<2>().0.iter().map(|point| point.map(f64::from)).collect::<Vec<_>>().into_iter();
    let tracks: Vec<RoadSegment> = plan.rail_in(tile).flat_map(|line| segments_of(track_points(line), 1.1, 0)).collect();
    let is_low = house.base() < 3.6;
    let probes = edges(&rings[0]).flat_map(|(a, b)| [0.0, 0.33, 0.67].map(|t| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]));
    let track_distance = probes.filter_map(|[x, y]| nearest_road(&tracks, x, y, 9.0)).fold(99.0, |best: f64, road| best.min(road.distance));
    let mut obstacles = path_segments(plan, tile, |kind| if kind == 3 { 2.0 } else { 1.5 });
    obstacles.extend(road_segments(plan.roads_in(tile)));

    let area = metrics.area;
    let has_fuel_brand = || {
        let mut points = plan.points_of_interest.in_tile(tile);
        points.any(|point| length2(point.x - metrics.x, point.y - metrics.y) < 45.0 && is_fuel_brand(&point.name))
    };
    let looks_like_fuel = || {
        area > 150.0
            && area < 620.0
            && metrics.width > 5.4
            && metrics.half_length < metrics.half_width * 3.4
            && nearest_road(&obstacles, metrics.x, metrics.y, metrics.half_width + 3.0).is_some()
    };
    let is_fuel_station =
        is_low && track_distance > 9.0 && ((area > 90.0 && area < 900.0 && has_fuel_brand()) || looks_like_fuel());
    let kind = if is_fuel_station {
        CanopyKind::FuelStation
    } else if track_distance <= 9.0 && area > 90.0 {
        CanopyKind::Platform
    } else {
        CanopyKind::Plain
    };
    let roll = house.roll(1.0);
    let tagged = house.tagged_wall_color();
    obstacles.extend(tracks);
    match kind {
        CanopyKind::FuelStation => {
            const COLORS: [Rgb; 5] =
                [[236.0, 238.0, 238.0], [186.0, 60.0, 50.0], [52.0, 96.0, 144.0], [226.0, 186.0, 70.0], [52.0, 120.0, 90.0]];
            Canopy {
                kind,
                bottom: 4.7,
                top: 5.6,
                color: tagged.unwrap_or_else(|| *pick_at(&COLORS, roll)),
                wall_style: Some(7),
                post_half_width: 0.2,
                post_spacing: 7.5,
                inset: (metrics.width * 0.36).clamp(1.6, 3.2),
                obstacles,
            }
        }
        CanopyKind::Platform => Canopy {
            kind,
            bottom: if is_low { 3.9 } else { house.base() },
            top: if is_low { 4.2 } else { house.top() },
            color: tagged.unwrap_or([120.0, 130.0, 138.0]),
            wall_style: None,
            post_half_width: 0.13,
            post_spacing: 9.0,
            inset: (metrics.width * 0.5).max(0.5),
            obstacles,
        },
        CanopyKind::Plain => {
            const COLORS: [Rgb; 4] = [[108.0, 114.0, 118.0], [86.0, 96.0, 104.0], [150.0, 152.0, 150.0], [104.0, 84.0, 68.0]];
            let is_small = area < 45.0;
            let (bottom, top) = match is_small {
                _ if !is_low => (house.base(), house.top()),
                true => (2.5, 2.66),
                false => (2.95, 3.15),
            };
            Canopy {
                kind,
                bottom,
                top,
                color: tagged.unwrap_or_else(|| *pick_at(&COLORS, roll)),
                wall_style: None,
                post_half_width: if is_small { 0.05 } else { 0.1 },
                post_spacing: if is_small { 4.0 } else { 8.0 },
                inset: 0.3,
                obstacles,
            }
        }
    }
}

/// Стойки навеса и колонки заправки.
pub fn add_canopy_supports(mesh: &mut TileMeshBuilder, rings: &[Ring], canopy: &Canopy, metrics: &OutlineMetrics, origin: [f64; 2]) {
    let is_fuel_station = canopy.kind == CanopyKind::FuelStation;
    // если у дорог места нет, стойки ставятся хоть как-нибудь
    let mut posts = post_places(rings, canopy, Some(0.35), vec![]);
    if posts.len() < 2 {
        posts = post_places(rings, canopy, None, posts);
    }
    let color = if is_fuel_station { [214.0, 216.0, 216.0] } else { [128.0, 132.0, 136.0] };
    let half_width = canopy.post_half_width;
    for [x, y] in posts {
        let center = [x - origin[0], y - origin[1]];
        let post = Boxed {
            center,
            base: 0.0,
            angle: metrics.angle,
            half_length: half_width,
            half_width,
            height: canopy.bottom + 0.03,
            color,
            material: 9,
        };
        add_box(mesh, post);
        if is_fuel_station && nearest_road(&canopy.obstacles, x, y, 0.9).is_none() {
            add_box(mesh, Boxed { half_length: 2.1, half_width: 0.55, height: 0.2, color: [170.0, 168.0, 160.0], ..post });
            for side in [-1.0, 1.0] {
                add_box(
                    mesh,
                    Boxed {
                        center: [center[0] + metrics.cos * side * 1.25, center[1] + metrics.sin * side * 1.25],
                        base: 0.2,
                        half_length: 0.36,
                        half_width: 0.24,
                        height: 1.5,
                        color: [204.0, 206.0, 206.0],
                        ..post
                    },
                );
            }
        }
    }
}

/// Добавляет к стойкам новые вдоль краёв. `clearance`: сколько метров должно быть до дороги.
fn post_places(rings: &[Ring], canopy: &Canopy, clearance: Option<f64>, mut posts: Vec<[f64; 2]>) -> Vec<[f64; 2]> {
    let outline = &rings[0];
    let orientation = if doubled_area(outline) > 0.0 { 1.0 } else { -1.0 };
    let min_step = if canopy.kind == CanopyKind::FuelStation { 5.4 } else { (canopy.post_spacing * 0.5).min(3.0) };
    for (a, b) in edges(outline) {
        let length = length_of((a, b));
        if length < (canopy.inset * 1.6).max(1.2) {
            continue;
        }
        let (dx, dy) = ((b[0] - a[0]) / length, (b[1] - a[1]) / length);
        let inset = canopy.inset.min(length * 0.45);
        let steps = round((length - 2.0 * inset) / canopy.post_spacing).max(1.0);
        for k in 0..=steps as usize {
            if posts.len() >= 70 {
                break;
            }
            let along = inset + ((length - 2.0 * inset) * k as f64) / steps;
            let x = a[0] + dx * along - dy * orientation * canopy.inset;
            let y = a[1] + dy * along + dx * orientation * canopy.inset;
            let is_taken = posts.iter().any(|post| length2(post[0] - x, post[1] - y) < min_step);
            let is_on_road = clearance.is_some_and(|clearance| nearest_road(&canopy.obstacles, x, y, clearance).is_some());
            if is_inside_rings(rings, [x, y]) && !is_taken && !is_on_road {
                posts.push([x, y]);
            }
        }
    }
    posts
}
