use shared::city::{TILE_SIZE, WaterPolygon, has_embankment_stairs};
use shared::geometry::Rgb;
use shared::js::atan2;
use shared::math::length2;

use crate::geometry::clip::{CLIP_SCALE, Operation, Path, Point, Polygon, clip_to_polygons, to_path};
use crate::geometry::{TileBox, add_box, fill_polygon};
use crate::props::is_near_moika_road;
use crate::tiles::{CityPlan, TileMeshBuilder, tile_origin};

const ASPHALT: i16 = 0;
const GRANITE: i16 = 2;
const GRASS: i16 = 8;
const LATTICE: i16 = 10;
const LAND: i16 = 12;
const GRANITE_COLOR: Rgb = [168.0, 140.0, 130.0];
const UP: [f64; 3] = [0.0, 1.0, 0.0];

/// Вид набережной из карты.
mod kind {
    pub const NONE: u8 = 0;
    pub const SLOPE: u8 = 1;
    pub const GRANITE: u8 = 2;
    /// Гранит с чугунной решёткой.
    pub const LATTICE: u8 = 3;
    /// Без парапета.
    pub const BARE: u8 = 4;
    /// Низкий парапет.
    pub const LOW: u8 = 5;
}

/// Парапет, на который игрок не может зайти.
#[derive(Clone, Copy, Debug, PartialEq, wincode::SchemaRead, wincode::SchemaWrite)]
pub struct Parapet {
    pub from: [f64; 2],
    pub to: [f64; 2],
    pub thickness: f64,
    pub height: f64,
    /// Куда от него вода.
    pub normal: [f64; 2],
}

/// Спуск к воде.
#[derive(Clone, Copy, Debug, PartialEq, wincode::SchemaRead, wincode::SchemaWrite)]
pub struct WaterStairs {
    pub at: [f64; 2],
    pub normal: [f64; 2],
}

/// Суша плитки: квадрат минус вода.
pub(super) fn add_land(mesh: &mut TileMeshBuilder, ponds: &[WaterPolygon], origin: [f64; 2]) {
    let side = (TILE_SIZE * CLIP_SCALE) as i64;
    let square: Path = [[0, 0], [side, 0], [side, side], [0, side]].map(|[x, y]| Point::new(x, y)).to_vec();
    let polygons = if ponds.is_empty() {
        vec![Polygon { outer: square, holes: vec![] }]
    } else {
        let water: Vec<Path> = ponds.iter().map(|pond| to_path(corners(pond), origin)).collect();
        clip_to_polygons(Operation::Difference, &[square], &water)
    };
    for polygon in &polygons {
        fill_polygon(mesh, polygon, |mesh, x, y| mesh.add_vertex([x, 0.0, -y], LAND, UP, [128.0; 3], [x, y]));
    }
}

fn corners(pond: &WaterPolygon) -> impl Iterator<Item = [f64; 2]> {
    pond.outline.as_chunks::<2>().0.iter().map(|point| point.map(f64::from))
}

/// Берег одного водоёма, обход точек по кругу.
struct Shore<'a> {
    points: Vec<[f64; 2]>,
    kinds: &'a [u8],
}

impl Shore<'_> {
    fn point(&self, number: usize) -> [f64; 2] {
        self.points[number % self.points.len()]
    }

    /// Нет ли у края парапета. Номер может быть на единицу меньше нуля или больше числа точек.
    fn is_open(&self, number: isize) -> bool {
        let kind = self.kinds.get(number.rem_euclid(self.points.len() as isize) as usize);
        matches!(kind, None | Some(&(kind::NONE | kind::BARE)))
    }

    /// Куски набережной короче семи метров между открытыми берегами: парапет на них не строят.
    fn short_runs(&self, [left, bottom]: [f64; 2]) -> Vec<bool> {
        let is_on_tile_border =
            |[x, y]: [f64; 2]| x - left < 0.3 || y - bottom < 0.3 || left + TILE_SIZE - x < 0.3 || bottom + TILE_SIZE - y < 0.3;
        let count = self.points.len();
        let mut is_short = vec![false; count];
        for i in 0..count {
            if self.is_open(i as isize) || !self.is_open(i as isize - 1) || is_on_tile_border(self.point(i)) {
                continue;
            }
            let (mut end, mut length) = (i, 0.0);
            while !self.is_open(end as isize) && end < i + count && length < 7.0 {
                let (a, b) = (self.point(end), self.point(end + 1));
                length += length2(b[0] - a[0], b[1] - a[1]);
                end += 1;
            }
            if length < 7.0 && !is_on_tile_border(self.point(end)) {
                (i..end).for_each(|edge| is_short[edge % count] = true);
            }
        }
        is_short
    }

    /// Куски края между мостами: начало и конец вдоль него.
    fn pieces_between_bridges(&self, plan: &CityPlan, tile: usize, number: usize, length: f64) -> Vec<[f64; 2]> {
        let (start, end) = (self.point(number), self.point(number + 1));
        let [dir_x, dir_y] = [(end[0] - start[0]) / length, (end[1] - start[1]) / length];
        let mut cuts: Vec<[f64; 2]> = vec![];
        for road in plan.roads_in(tile).filter(|road| road.class <= 4) {
            for i in 1..road.point_count() {
                let (from, to) = (road.point(i - 1), road.point(i));
                let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
                let cross = dir_x * dy - dir_y * dx;
                let sine = cross.abs() / (length2(dx, dy) + 1e-9);
                if sine < 0.35 {
                    continue;
                }
                let (x, y) = (from[0] - start[0], from[1] - start[1]);
                let along = (x * dy - y * dx) / cross;
                let t = (x * dir_y - y * dir_x) / cross;
                let half_cut = (road.width / 2.0 + 0.5) / sine;
                if !(0.0..=1.0).contains(&t) || along < -half_cut || along > length + half_cut {
                    continue;
                }
                let deck = road.height(i - 1) + (road.height(i) - road.height(i - 1)) * t;
                if (-1.0..=1.2).contains(&deck) {
                    cuts.push([along - half_cut, along + half_cut]);
                }
            }
        }
        if cuts.is_empty() {
            return vec![[0.0, length]];
        }
        cuts.sort_by(|a, b| a[0].total_cmp(&b[0]));
        let mut pieces = vec![];
        let mut cursor = 0.0;
        let mut was_cut = self.is_open(number as isize - 1);
        for [from, to] in cuts {
            let gap = from - cursor;
            if gap > 0.6 && !(was_cut && gap < 7.0) {
                pieces.push([cursor, from]);
            }
            if to > cursor {
                cursor = to;
                was_cut = true;
            }
        }
        let rest = length - cursor;
        if rest > 0.6 && !(self.is_open(number as isize + 1) && rest < 7.0) {
            pieces.push([cursor, length]);
        }
        pieces
    }

    /// Вид набережной у края с правками по местам. `None`: строить нечего.
    fn bank_kind(&self, number: usize) -> Option<u8> {
        let count = self.points.len();
        let kind = *self.kinds.get(number)?;
        if kind == kind::NONE {
            return None;
        }
        let (at, next) = (self.point(number), self.point(number + 1));
        let (after, before) = (self.point(number + 2), self.point(number + count - 1));
        let is_spike = length2(after[0] - at[0], after[1] - at[1]) < 0.3 || length2(before[0] - next[0], before[1] - next[1]) < 0.3;
        if is_spike {
            return None;
        }
        let [x, y] = at;
        let is_slope = kind == kind::SLOPE;
        if is_slope && length2(x + 1403.0, y + 1190.0) < 48.0 {
            return Some(kind::LOW);
        }
        let is_center = y < 420.0 && y > -1500.0 && x > -700.0 && x < if y < 150.0 { 1700.0 } else { 650.0 };
        Some(if is_slope && is_center { kind::LATTICE } else { kind })
    }
}

/// Берега плитки: откосы, гранитные стенки, парапеты, решётки и спуски к воде.
pub(super) struct Banks<'a> {
    pub plan: &'a CityPlan,
    pub tile: usize,
    pub mesh: &'a mut TileMeshBuilder,
    pub parapets: Vec<Parapet>,
    pub stairs: Vec<WaterStairs>,
}

/// Край берега. Концы от угла плитки.
struct Bank {
    kind: u8,
    from: [f64; 2],
    to: [f64; 2],
    length: f64,
    /// К воде.
    normal: [f64; 2],
}

impl Bank {
    fn at(&self, along: f64) -> [f64; 2] {
        [0, 1].map(|axis| self.from[axis] + ((self.to[axis] - self.from[axis]) * along) / self.length)
    }

    fn shifted(&self, at: [f64; 2], out: f64) -> [f64; 2] {
        [0, 1].map(|axis| at[axis] + self.normal[axis] * out)
    }

    fn to_water(&self) -> [f64; 3] {
        [self.normal[0], 0.0, -self.normal[1]]
    }
}

/// Угол грани: место, высота и развёртка.
type Corner = ([f64; 2], f64, [f64; 2]);

impl Banks<'_> {
    pub fn build(&mut self, ponds: &[WaterPolygon]) {
        let origin = tile_origin(self.tile);
        for pond in ponds {
            let shore = Shore { points: corners(pond).collect(), kinds: &pond.bank_kinds };
            let is_short = shore.short_runs(origin);
            for (number, &is_short) in is_short.iter().enumerate() {
                let Some(kind) = shore.bank_kind(number) else { continue };
                let [from, to] = [number, number + 1].map(|i| shore.point(i)).map(|[x, y]| [x - origin[0], y - origin[1]]);
                let length = length2(to[0] - from[0], to[1] - from[1]);
                if length < 0.1 {
                    continue;
                }
                let normal = [-(to[1] - from[1]) / length, (to[0] - from[0]) / length];
                let bank = Bank { kind, from, to, length, normal };
                if kind == kind::SLOPE {
                    self.add_grass_slope(&bank, &shore, number);
                    continue;
                }
                let has_parapet = kind != kind::BARE && !is_short;
                let pieces = if has_parapet { shore.pieces_between_bridges(self.plan, self.tile, number, length) } else { vec![] };
                let mut cursor = 0.0;
                for &[from, to] in &pieces {
                    self.add_wall(&bank, [cursor, from], 0.0);
                    self.add_wall(&bank, [from, to], 0.2);
                    cursor = to;
                }
                self.add_wall(&bank, [cursor, length], 0.0);
                if !has_parapet {
                    continue;
                }
                if kind == kind::GRANITE && has_embankment_stairs(&pond.outline, number, self.plan.roads_in(self.tile)) {
                    self.add_water_stairs(&bank);
                } else {
                    for [from, to] in pieces {
                        self.add_parapet(&bank, [bank.at(from), bank.at(to)], to - from);
                    }
                }
            }
        }
    }

    fn face(&mut self, corners: [Corner; 4], material: i16, normal: [f64; 3], color: Rgb) -> [u32; 4] {
        let quad = corners.map(|([x, y], height, uv)| self.mesh.add_vertex([x, height, -y], material, normal, color, uv));
        let [a, b, c, d] = quad;
        self.mesh.add_quad(a, b, c, d);
        quad
    }

    /// Травяной откос до воды и стык со следующим откосом.
    fn add_grass_slope(&mut self, bank: &Bank, shore: &Shore<'_>, number: usize) {
        const TOP: Rgb = [92.0, 104.0, 60.0];
        const FOOT: Rgb = [92.0, 90.0, 66.0];
        const REACH: f64 = 3.2;
        let lean = |[nx, ny]: [f64; 2]| [nx * 0.6, 0.8, -ny * 0.6];
        let normal = lean(bank.normal);
        let mut vertex = |[x, y]: [f64; 2], height: f64, normal: [f64; 3], color: Rgb, uv: [f64; 2]| {
            self.mesh.add_vertex([x, height, -y], GRASS, normal, color, uv)
        };
        let foot = bank.shifted(bank.to, REACH);
        let quad = [
            vertex(bank.from, 0.12, normal, TOP, [0.0, 0.0]),
            vertex(bank.to, 0.12, normal, TOP, [bank.length, 0.0]),
            vertex(foot, -3.0, normal, FOOT, [bank.length, 3.0]),
            vertex(bank.shifted(bank.from, REACH), -3.0, normal, FOOT, [0.0, 3.0]),
        ];
        let mut quads = vec![quad];
        if shore.kinds.get((number + 1) % shore.points.len()) == Some(&kind::SLOPE) {
            let origin = tile_origin(self.tile);
            let third = shore.point(number + 2);
            let (dx, dy) = (third[0] - origin[0] - bank.to[0], third[1] - origin[1] - bank.to[1]);
            let length = length2(dx, dy);
            if length > 0.1 {
                let next = [-dy / length, dx / length];
                let corner = vertex(bank.to, 0.12, normal, TOP, [0.0, 0.0]);
                let near = vertex(foot, -3.0, normal, FOOT, [0.0, 3.0]);
                let far = [bank.to[0] + next[0] * REACH, bank.to[1] + next[1] * REACH];
                let far = vertex(far, -3.0, lean(next), FOOT, [REACH, 3.0]);
                quads.push([corner, near, far, corner]);
            }
        }
        for [a, b, c, d] in quads {
            self.mesh.add_quad(a, b, c, d);
            self.mesh.repeat_last_quad_reversed();
        }
    }

    /// Гранитная стенка до дна. Если она на уровне земли, у воды ещё полоса асфальта.
    fn add_wall(&mut self, bank: &Bank, [from, to]: [f64; 2], top: f64) {
        if to - from < 0.05 {
            return;
        }
        let (start, end) = (bank.at(from), bank.at(to));
        let corners = [(end, -4.0, [to, -4.0]), (start, -4.0, [from, -4.0]), (start, top, [from, top]), (end, top, [to, top])];
        self.face(corners, GRANITE, bank.to_water(), GRANITE_COLOR);
        self.mesh.repeat_last_quad_reversed();
        if top == 0.0 {
            let [end_out, start_out] = [end, start].map(|at| bank.shifted(at, 1.1));
            let strip = [(start, [from, 0.0]), (end, [to, 0.0]), (end_out, [to, 1.1]), (start_out, [from, 1.1])];
            self.face(strip.map(|(at, uv)| (at, 0.01, uv)), ASPHALT, UP, [70.0, 71.0, 74.0]);
        }
    }

    /// Парапет вдоль берега, у третьего вида набережной с чугунной решёткой.
    fn add_parapet(&mut self, bank: &Bank, [from, to]: [[f64; 2]; 2], span: f64) {
        let origin = tile_origin(self.tile);
        let (thickness, height) = if bank.kind == kind::GRANITE { (0.42, 1.05) } else { (0.5, 0.35) };
        let on_map = |[x, y]: [f64; 2]| [x + origin[0], y + origin[1]];
        let has_lattice = bank.kind == kind::LATTICE;
        self.parapets.push(Parapet {
            from: on_map(from),
            to: on_map(to),
            thickness,
            height: if has_lattice { 1.2 } else { height },
            normal: bank.normal,
        });
        let [extend_x, extend_y] = [0, 1].map(|axis| ((to[axis] - from[axis]) / span) * 0.2);
        let start = [from[0] - extend_x, from[1] - extend_y];
        let end = [to[0] + extend_x, to[1] + extend_y];
        let to_street = [-bank.normal[0], 0.0, bank.normal[1]];
        let [back_start, back_end] = [start, end].map(|at| bank.shifted(at, -thickness));
        let front = [(end, 0.1, [span, 0.1]), (start, 0.1, [0.0, 0.1]), (start, height, [0.0, height]), (end, height, [span, height])];
        self.face(front, GRANITE, bank.to_water(), GRANITE_COLOR);
        let back = [
            (back_start, 0.0, [0.0, 0.0]),
            (back_end, 0.0, [span, 0.0]),
            (back_end, height, [span, height]),
            (back_start, height, [0.0, height]),
        ];
        self.face(back, GRANITE, to_street, GRANITE_COLOR);
        let top = [
            (start, height, [0.0, 0.0]),
            (back_start, height, [0.0, thickness]),
            (back_end, height, [span, thickness]),
            (end, height, [span, 0.0]),
        ];
        self.face(top, GRANITE, UP, GRANITE_COLOR);
        if has_lattice {
            let [from, to] = [from, to].map(|at| bank.shifted(at, -(thickness / 2.0)));
            let is_moika = is_near_moika_road(self.plan, self.plan.roads_in(self.tile), self.parapets[self.parapets.len() - 1].from);
            let pattern = if is_moika { 2.0 } else { 4.0 };
            let (low, high) = (height, height + 0.88);
            let rail = [
                (from, low, [0.0, pattern + 0.1]),
                (to, low, [span, pattern + 0.1]),
                (to, high, [span, pattern + 1.0]),
                (from, high, [0.0, pattern + 1.0]),
            ];
            let [a, b, c, d] = self.face(rail, LATTICE, to_street, [30.0, 40.0, 38.0]);
            self.mesh.add_quad(b, a, d, c);
        }
    }

    /// Спуск к воде посередине края, парапет разорван с двух сторон.
    fn add_water_stairs(&mut self, bank: &Bank) {
        let direction = [0, 1].map(|axis| (bank.to[axis] - bank.from[axis]) / bank.length);
        let middle = bank.length / 2.0;
        let angle = atan2(direction[1], direction[0]);
        let point = |along: f64, out: f64| [0, 1].map(|axis| bank.from[axis] + direction[axis] * along + bank.normal[axis] * out);
        self.add_parapet(bank, [bank.from, point(middle - 2.2, 0.0)], middle - 2.2);
        self.add_parapet(bank, [point(middle + 2.2, 0.0), bank.to], middle - 2.2);

        let origin = tile_origin(self.tile);
        let landing = point(middle, 2.1);
        self.stairs.push(WaterStairs { at: [landing[0] + origin[0], landing[1] + origin[1]], normal: bank.normal });
        let mut add_stone = |[along, out]: [f64; 2], base_y: f64, half: [f64; 2], height: f64| {
            let center = point(along, out);
            add_box(self.mesh, &TileBox { center, base_y, angle, half, height, color: GRANITE_COLOR, material: GRANITE });
        };
        add_stone([middle, 2.1], -4.0, [2.6, 2.1], 4.14);
        for side in [-1.0, 1.0] {
            for step in 0..9 {
                let step = f64::from(step);
                add_stone([middle + side * (2.8 + step * 0.42), 1.6], -4.0, [0.22, 1.6], 4.0 - 0.02 - step * 0.19);
            }
            add_stone([middle + side * 8.6, 2.1], -4.0, [2.4, 2.1], 2.35);
            add_stone([middle + side * 2.6, 3.95], -0.1, [0.28, 0.28], 1.25);
            add_stone([middle + side * 2.4, 0.3], 0.1, [0.3, 0.45], 1.25);
        }
        add_stone([middle, 4.0], 0.1, [2.6, 0.2], 0.95);
    }
}
