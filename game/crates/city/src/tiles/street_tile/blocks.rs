use shared::geometry::Rgb;
use shared::js::or;
use shared::math::length2;

use super::site::Site;
use crate::geometry::clip::{CLIP_SCALE, Ends, Operation, Path, Point, Polygon, clip_paths, clip_to_polygons, offset_paths, to_path};
use crate::geometry::fill_polygon;
use crate::tiles::TileMeshBuilder;
use crate::tiles::ground_mask::points_of;

const UP: [f64; 3] = [0.0, 1.0, 0.0];
const SIDEWALK: i16 = 1;
const CURB: i16 = 2;
const ROADWAY: i16 = 0;
const CURB_COLOR: Rgb = [158.0, 146.0, 140.0];
const TILE_UNITS: i64 = 50000;

fn square(low: i64, high: i64) -> Path {
    [[low, low], [high, low], [high, high], [low, high]].map(|[x, y]| Point::new(x, y)).to_vec()
}

/// Узкая щель между трамваем и дорогами: её кусок и так часть города, а не обочина.
fn roadside_gaps(site: &Site<'_>) -> Vec<Path> {
    struct Lane {
        from: [f64; 2],
        step: [f64; 2],
        half: f64,
    }
    let mut lanes = vec![];
    for road in site.plan.roads_in(site.tile).filter(|road| (1..=3).contains(&road.class)) {
        for i in 1..road.point_count() {
            let (from, to) = (road.point(i - 1), road.point(i));
            lanes.push(Lane { from, step: [to[0] - from[0], to[1] - from[1]], half: road.width / 2.0 });
        }
    }
    // запас до дорог слева и справа от середины куска, `None`: путь идёт по самой дороге
    let clearance = |middle: [f64; 2], direction: [f64; 2]| {
        let mut sides = [99.0; 2];
        for Lane { from, step: [dx, dy], half } in &lanes {
            let length_squared = or(dx * dx + dy * dy, 1.0);
            let t = ((middle[0] - from[0]) * dx + (middle[1] - from[1]) * dy) / length_squared;
            if !(0.0..=1.0).contains(&t) {
                continue;
            }
            let (off_x, off_y) = (from[0] + dx * t - middle[0], from[1] + dy * t - middle[1]);
            let distance = length2(off_x, off_y) - half;
            if distance < 1.6 {
                return None;
            }
            let side = usize::from(-off_x * direction[1] + off_y * direction[0] > 0.0);
            let is_parallel = (dx * direction[0] + dy * direction[1]).abs() / length_squared.sqrt() > 0.94;
            if is_parallel && distance < sides[side] {
                sides[side] = distance;
            }
        }
        Some(sides)
    };
    let mut gaps = vec![];
    if lanes.is_empty() {
        return gaps;
    }
    for line in site.plan.tram_in(site.tile) {
        for (from, to) in points_of(line).zip(points_of(line).skip(1)) {
            let side = super::site::Side::between(from, to);
            if side.length < 1.0 {
                continue;
            }
            let pieces = (side.length / 20.0).ceil();
            for k in (0..pieces as u32).map(f64::from) {
                let (start, end) = ((side.length * k) / pieces, (side.length * (k + 1.0)) / pieces);
                let middle = [0, 1].map(|axis| from[axis] + (side.direction[axis] * (start + end)) / 2.0);
                if clearance(middle, side.direction).is_some_and(|sides| sides.iter().all(|&side| side < 14.0)) {
                    gaps.push(to_path([side.point(start), side.point(end)], site.origin));
                }
            }
        }
    }
    gaps
}

/// Кварталы плитки: всё, что осталось между дорогами, без узких щелей.
pub(super) fn cut(site: &Site<'_>, roads: &[Path]) -> Vec<Path> {
    const MARGIN: i64 = 1500;
    /// Сужает и раздувает обратно: то, что уже двух таких расстояний, пропадает.
    fn without_slits(paths: &[Path], distance: f64) -> Vec<Path> {
        offset_paths(&offset_paths(paths, -distance, Ends::Closed), distance, Ends::Closed)
    }
    let roadway = if roads.is_empty() { vec![] } else { clip_paths(Operation::Union, roads, &[]) };
    let raw = clip_paths(Operation::Difference, &[square(-MARGIN, TILE_UNITS + MARGIN)], &roadway);
    let mut blocks = without_slits(&raw, 1.6);
    let gaps = roadside_gaps(site);
    if !gaps.is_empty() {
        let around_tracks = clip_paths(Operation::Intersection, &raw, &offset_paths(&gaps, 6.0, Ends::Round));
        blocks = clip_paths(Operation::Union, &blocks, &without_slits(&around_tracks, 0.5));
    }
    clip_paths(Operation::Intersection, &blocks, &[square(0, TILE_UNITS)])
}

fn is_near_border(value: i64) -> bool {
    value <= 2 || value >= TILE_UNITS - 2
}

/// Островок меньше семи метров, целиком лежащий в плитке.
fn is_speck(outline: &[Point]) -> bool {
    let next = outline.iter().cycle().skip(1);
    let doubled_area = outline.iter().zip(next).fold(0.0, |sum, (a, b)| sum + (a.x * b.y - b.x * a.y) as f64);
    !outline.iter().any(|point| is_near_border(point.x) || is_near_border(point.y)) && doubled_area.abs() < 14.0 * CLIP_SCALE * CLIP_SCALE
}

/// Земля кварталов с бордюром по краю и асфальт под всей плиткой, кроме воды.
pub(super) fn add_ground(mesh: &mut TileMeshBuilder, site: &Site<'_>, blocks: &[Path]) {
    let water = site.plan.city.water.get(&site.tile).map_or(&[][..], Vec::as_slice);
    let ponds: Vec<Path> = water.iter().map(|pond| to_path(points_of(&pond.outline), site.origin)).collect();
    for block in clip_to_polygons(Operation::Difference, blocks, &ponds) {
        if is_speck(&block.outer) {
            continue;
        }
        fill_polygon(mesh, &block, |mesh, x, y| mesh.add_vertex([x, 0.15, -y], SIDEWALK, UP, [128.0; 3], [x, y]));
        for contour in [&block.outer].into_iter().chain(&block.holes) {
            add_curb(mesh, contour);
        }
    }
    let frame = square(0, TILE_UNITS);
    let roadway = if ponds.is_empty() {
        vec![Polygon { outer: frame, holes: vec![] }]
    } else {
        clip_to_polygons(Operation::Difference, &[frame], &ponds)
    };
    for polygon in roadway {
        fill_polygon(mesh, &polygon, |mesh, x, y| mesh.add_vertex([x, 0.0, -y], ROADWAY, UP, [70.0, 71.0, 74.0], [x, y]));
    }
}

/// Бордюр: стенка и полоса сверху. По краю плитки его нет.
fn add_curb(mesh: &mut TileMeshBuilder, contour: &[Point]) {
    const TOP: f64 = 0.16;
    for (i, &a) in contour.iter().enumerate() {
        let b = contour[(i + 1) % contour.len()];
        if (a.x == b.x && is_near_border(a.x)) || (a.y == b.y && is_near_border(a.y)) {
            continue;
        }
        let (dx, dy) = ((b.x - a.x) as f64 / CLIP_SCALE, (b.y - a.y) as f64 / CLIP_SCALE);
        let length = length2(dx, dy);
        if length < 0.02 {
            continue;
        }
        let normal = [dy / length, 0.0, dx / length];
        let inward = [normal[0] * 0.3, -normal[2] * 0.3];
        let ([ax, ay], [bx, by]) = (a.to_meters(), b.to_meters());
        let mut vertex =
            |x: f64, height: f64, y: f64, normal: [f64; 3], uv: [f64; 2]| mesh.add_vertex([x, height, -y], CURB, normal, CURB_COLOR, uv);
        let side = [
            vertex(ax, 0.0, ay, normal, [0.0, 0.0]),
            vertex(bx, 0.0, by, normal, [length, 0.0]),
            vertex(bx, 0.15, by, normal, [length, 0.15]),
            vertex(ax, 0.15, ay, normal, [0.0, 0.15]),
        ];
        let top = [
            vertex(ax, TOP, ay, UP, [0.0, 0.0]),
            vertex(bx, TOP, by, UP, [length, 0.0]),
            vertex(bx - inward[0], TOP, by - inward[1], UP, [length, 0.2]),
            vertex(ax - inward[0], TOP, ay - inward[1], UP, [0.0, 0.2]),
        ];
        for [a, b, c, d] in [side, top] {
            mesh.add_quad(a, b, c, d);
        }
    }
}
