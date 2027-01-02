use super::WaterViewer;
use super::canvas::Canvas;
use super::shore_quads::{SHORE_SPAN, Shore, ShoreQuads, WaterBox};
use super::surface::WaterStage;
use super::uniforms::WaterUniforms;
use gpu::scene::{Geometry, MaterialKey, Store};
use shared::city::{Buildings, CITY_MIN_X, CITY_MIN_Y, City, TILE_COLUMNS, TILE_SIZE, tile_index_at};
use shared::js;
use shared::math::{Vec4, length2};

const PIXELS: u32 = 1024;

/// След течения за опорой моста.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PierWake {
    pub start: [f64; 2],
    pub direction: [f64; 2],
    pub half_width: f64,
}

/// Что стоит в воде.
pub trait WaterBoxes {
    /// Опоры всех мостов.
    fn piers(&self) -> &[WaterBox];

    /// Спуски с набережных в плитке, без опор.
    fn stairs(&self, tile: usize) -> Vec<WaterBox>;
}

/// Где карту нарисовали в прошлый раз.
#[derive(Clone, Copy, Debug)]
struct Drawn {
    center: [f64; 2],
    is_flooded: bool,
}

/// Карта расстояний до берега вокруг игрока.
#[derive(Debug)]
pub(super) struct ShoreMap {
    canvas: Canvas,
    drawn: Option<Drawn>,
    pub pier_wakes: Vec<PierWake>,
}

fn tiles_around([x, y]: [f64; 2]) -> Vec<usize> {
    let mut tiles = Vec::new();
    for down in -2..3 {
        for right in -2..3 {
            if let Some(tile) = tile_index_at(x + f64::from(right) * 260.0, y + f64::from(down) * 260.0)
                && !tiles.contains(&tile)
            {
                tiles.push(tile);
            }
        }
    }
    tiles
}

/// Берега рек и каналов плитки без разрезов по её границам.
fn add_banks(quads: &mut ShoreQuads, city: &City, tile: usize) {
    let left = CITY_MIN_X + (tile % TILE_COLUMNS) as f64 * TILE_SIZE;
    let bottom = CITY_MIN_Y + (tile / TILE_COLUMNS) as f64 * TILE_SIZE;
    let is_cut =
        |a: f64, b: f64, start: f64| [start, start + TILE_SIZE].iter().any(|edge| (a - edge).abs() < 0.35 && (b - edge).abs() < 0.35);
    for polygon in city.water.get(&tile).into_iter().flatten() {
        let points = polygon.outline.as_chunks::<2>().0;
        for (i, &from) in points.iter().enumerate() {
            let (from, to) = (from.map(f64::from), points[(i + 1) % points.len()].map(f64::from));
            if !is_cut(from[0], to[0], left) && !is_cut(from[1], to[1], bottom) {
                quads.add_segment(from, to, Shore::Bank);
            }
        }
    }
}

/// След течения за опорой, вытянутый по её длинной стороне.
fn add_pier_wake(quads: &mut ShoreQuads, pier: &WaterBox, flow: [f64; 2]) -> PierWake {
    let (WaterBox { center: [x, y], axis, half: [along, across] }, is_wide) = (*pier, pier.half[1] >= pier.half[0]);
    let (long, short) = if is_wide { (across, along) } else { (along, across) };
    let mut direction = if is_wide { [-axis[1], axis[0]] } else { axis };
    if direction[0] * flow[0] + direction[1] * flow[1] < 0.0 {
        direction = direction.map(|part| -part);
    }
    let [dx, dy] = direction;
    let start = [x - dx * long, y - dy * long];
    let to_world = |along: f64, across: f64| [start[0] + dx * along - dy * across, start[1] + dy * along + dx * across];
    let (spread, tail) = (short + 14.0, long * 2.0 + 46.0);
    let corners = [to_world(-4.0, spread), to_world(tail, spread), to_world(tail, -spread), to_world(-4.0, -spread)];
    quads.add_quad([2.0, short + 0.3], corners, [start[0], start[1], dx, dy]);
    PierWake { start, direction, half_width: short }
}

/// В наводнение берегом становятся и стены домов.
fn add_houses(quads: &mut ShoreQuads, buildings: &Buildings, tiles: &[usize], [x, y]: [f64; 2]) {
    const REACH: f64 = 330.0;
    let point = |at: usize| [f64::from(buildings.point_x[at]), f64::from(buildings.point_y[at])];
    for building in tiles.iter().flat_map(|&tile| buildings.tiles[tile].clone()).map(|building| building as usize) {
        if buildings.base_height_quarters[building] > 8 {
            continue;
        }
        for ring in buildings.rings_of(building) {
            let (start, end) = (buildings.ring[ring] as usize, buildings.ring[ring + 1] as usize);
            let first = point(start);
            if (first[0] - x).abs() > REACH || (first[1] - y).abs() > REACH {
                continue;
            }
            for i in start..end {
                let previous = if i == start { end - 1 } else { i - 1 };
                quads.add_segment(point(previous), point(i), Shore::House);
            }
        }
    }
}

impl ShoreMap {
    pub fn new(store: &mut Store, material: MaterialKey) -> Self {
        Self { canvas: Canvas::new(store, material, PIXELS), drawn: None, pier_wakes: Vec::new() }
    }

    fn collect(&mut self, stage: &WaterStage, center: [f64; 2], is_flooded: bool) -> ShoreQuads {
        let mut quads = ShoreQuads::new(center);
        let tiles = tiles_around(center);
        for &tile in &tiles {
            add_banks(&mut quads, stage.city, tile);
            stage.boxes.stairs(tile).iter().for_each(|stairs| quads.add_box(stairs));
        }
        self.pier_wakes.clear();
        for pier in stage.boxes.piers() {
            if quads.is_near(pier.center) {
                quads.add_box(pier);
                let flow = stage.sea.map.as_ref().and_then(|map| map.stream(pier.center[0], pier.center[1]));
                self.pier_wakes.extend(flow.map(|flow| add_pier_wake(&mut quads, pier, flow)));
            }
        }
        if is_flooded {
            add_houses(&mut quads, &stage.city.buildings, &tiles, center);
        }
        quads
    }

    fn is_fresh(&self, viewer: &WaterViewer, is_flooded: bool) -> bool {
        self.drawn.is_some_and(|drawn| {
            let [x, y] = drawn.center;
            length2(viewer.x - x, viewer.y - y) < if is_flooded { 90.0 } else { 180.0 } && drawn.is_flooded == is_flooded
        })
    }

    /// Рисует карту заново, если игрок ушёл от её середины.
    pub fn step(&mut self, stage: &mut WaterStage, uniforms: &WaterUniforms, viewer: &WaterViewer) {
        let is_flooded = stage.sea.flood > 0.02;
        if self.is_fresh(viewer, is_flooded) || viewer.eye_height > 900.0 {
            return;
        }
        let center = [js::round(viewer.x), js::round(viewer.y)];
        self.drawn = Some(Drawn { center, is_flooded });
        let quads = self.collect(stage, center, is_flooded);
        uniforms.shore_place.set(Vec4::new(center[0], center[1], 1.0 / SHORE_SPAN, 1.0 / f64::from(PIXELS)));
        let has_shores = !quads.is_empty();
        self.canvas.set_geometry(stage.store, quads.into_geometry());
        let picture = self.canvas.draw(stage, has_shores);
        // нарисованное больше не нужно, а весит оно много
        self.canvas.set_geometry(stage.store, Geometry::new());
        uniforms.shore.set(Some(picture));
    }
}
