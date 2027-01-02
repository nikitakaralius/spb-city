//! Вода, зелень, дорожки, заведения и точки на улицах.

use indexmap::IndexMap;

use super::fix_tables::FIXES;
use super::pack::{Pack, Pen};
use crate::math::length2;

/// Многоугольник воды, у каждого ребра свой вид берега.
#[derive(Clone, Debug)]
pub struct WaterPolygon {
    /// Остров, а не вода.
    pub is_hole: bool,
    /// Точки подряд: x, y, x, y.
    pub outline: Vec<f32>,
    pub bank_kinds: Vec<u8>,
}

/// Ось реки или канала.
#[derive(Clone, Debug)]
pub struct WaterLine {
    pub name_index: usize,
    pub points: Vec<f64>,
}

/// Точка на улице: вид, место и число при ней.
#[derive(Clone, Copy, Debug)]
pub struct StreetNode {
    pub kind: u8,
    pub x: f64,
    pub y: f64,
    pub value: u32,
}

/// Место с названием.
#[derive(Clone, Debug)]
pub struct PointOfInterest {
    pub x: f64,
    pub y: f64,
    pub name: String,
}

/// Зелень или площадь.
#[derive(Clone, Debug)]
pub struct GreenPolygon {
    pub kind: u8,
    pub is_hole: bool,
    pub outline: Vec<f32>,
}

/// Пешеходная дорожка.
#[derive(Clone, Debug)]
pub struct Path {
    pub kind: u8,
    pub points: Vec<f32>,
}

pub(super) fn read_water(pack: &Pack<'_>) -> IndexMap<usize, Vec<WaterPolygon>> {
    let mut stream = pack.stream("g_wt");
    let mut points = pack.stream("g_wp");
    let mut pen = Pen::default();
    let mut tile = 0;
    let read_tile = |_| {
        tile += stream.size();
        let count = stream.size();
        let mut polygons = Vec::with_capacity(count);
        for _ in 0..count {
            let packed = stream.size();
            let (mut outline, mut bank_kinds) = (Vec::new(), Vec::new());
            for _ in 0..packed >> 1 {
                outline.extend(pen.step(&mut points).map(|v| (v / 4.0) as f32));
                bank_kinds.push(stream.unsigned() as u8);
            }
            let is_removed = FIXES
                .removed_water_rings
                .iter()
                .any(|start| outline.len() > 1 && f64::from(outline[0]) == start[0] && f64::from(outline[1]) == start[1]);
            if !is_removed {
                polygons.push(WaterPolygon { is_hole: packed & 1 == 1, outline, bank_kinds });
            }
        }
        (tile, polygons)
    };
    (0..pack.header.water_tiles).map(read_tile).collect()
}

pub(super) fn read_water_lines(pack: &Pack<'_>) -> Vec<WaterLine> {
    let mut stream = pack.stream("g_wl");
    let mut pen = Pen::default();
    let read = |_| {
        let name_index = stream.size();
        let size = stream.size();
        WaterLine { name_index, points: (0..size).flat_map(|_| pen.step(&mut stream).map(|v| v * 4.0)).collect() }
    };
    (0..pack.header.water_lines).map(read).collect()
}

/// Места, расчищенные под памятники: деревья и ларьки отсюда убраны.
fn is_cleared_spot(x: f64, y: f64) -> bool {
    length2(x + 895.5, y + 7820.0) < 2.0
        || (x > -524.0 && x < -520.0 && y > 3101.0 && y < 3105.0)
        || (x > -2670.0 && x < -2575.0 && y > 4478.0 && y < 4562.0)
        || (x < -4415.0 && x > -4432.0 && y > 4550.0 && y < 4586.0)
}

pub(super) fn read_street_nodes(pack: &Pack<'_>) -> Vec<StreetNode> {
    let mut stream = pack.stream("g_nd");
    let mut pen = Pen::default();
    let read = |_| {
        let packed = stream.unsigned();
        let [x, y] = pen.step(&mut stream).map(|v| v / 2.0);
        StreetNode { kind: (packed & 7) as u8, x, y, value: (packed >> 3) as u32 }
    };
    let nodes = (0..pack.header.street_nodes).map(read);
    nodes.filter(|node| !(node.kind > 4 && is_cleared_spot(node.x, node.y))).collect()
}

pub(super) fn read_points_of_interest(pack: &Pack<'_>) -> Vec<PointOfInterest> {
    let mut stream = pack.stream("poi");
    let names = pack.lines("pnames");
    let mut pen = Pen::default();
    let read = |_| {
        let name = names.get(stream.size()).cloned().unwrap_or_default();
        let [x, y] = pen.step(&mut stream);
        PointOfInterest { x, y, name }
    };
    (0..pack.header.points_of_interest).map(read).collect()
}

pub(super) fn read_greens(pack: &Pack<'_>) -> IndexMap<usize, Vec<GreenPolygon>> {
    let mut stream = pack.stream("g_gt");
    let mut points = pack.stream("g_gp");
    let mut pen = Pen::default();
    let mut tile = 0;
    let read_tile = |_| {
        tile += stream.size();
        let count = stream.size();
        let mut read_polygon = |_| {
            let packed = stream.size();
            let outline = (0..packed >> 4).flat_map(|_| pen.step(&mut points).map(|v| (v / 2.0) as f32)).collect();
            GreenPolygon { kind: (packed & 7) as u8, is_hole: packed & 8 != 0, outline }
        };
        (tile, (0..count).map(&mut read_polygon).collect())
    };
    (0..pack.header.green_tiles).map(read_tile).collect()
}

pub(super) fn read_paths(pack: &Pack<'_>) -> Vec<Path> {
    let mut stream = pack.stream("g_pt");
    let mut points = pack.stream("g_pp");
    let mut pen = Pen::default();
    let read = |_| {
        let packed = stream.size();
        let points = (0..packed >> 2).flat_map(|_| pen.step(&mut points).map(|v| (v / 2.0) as f32)).collect();
        Path { kind: (packed & 3) as u8, points }
    };
    (0..pack.header.paths).map(read).collect()
}
