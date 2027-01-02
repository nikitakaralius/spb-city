//! Ограды: решётки садов, набережных и дворцов.

use shared::city::{TILE_SIZE, tile_index_at};
use shared::driving::obstacles::{Corridor, Fence, clear_fences};
use shared::geometry::Rgb;
use shared::js::{max, min, round};
use shared::math::length2;

use super::coat::{Coat, Vertex};
use super::shapes::Shapes;
use crate::tiles::{CityPlan, TileMeshBuilder};

const LATTICE: i16 = 10;
const IRON: i16 = 17;
const STONE: i16 = 2;
const PLASTER: i16 = 15;
const GILT: i16 = 11;

/// Вид оград: цвет решётки, узор, шаг столбов, высота цоколя.
struct Style {
    color: Rgb,
    pattern: f64,
    post_spacing: f64,
    plinth: f64,
}

const STYLES: [Style; 6] = [
    Style { color: [24.0, 26.0, 26.0], pattern: 0.0, post_spacing: 2.4, plinth: 0.0 },
    Style { color: [52.0, 58.0, 56.0], pattern: 0.0, post_spacing: 2.6, plinth: 0.0 },
    Style { color: [150.0, 154.0, 150.0], pattern: 3.0, post_spacing: 3.4, plinth: 0.9 },
    Style { color: [46.0, 44.0, 38.0], pattern: 0.0, post_spacing: 7.0, plinth: 0.9 },
    Style { color: [26.0, 28.0, 28.0], pattern: 0.0, post_spacing: 4.0, plinth: 0.5 },
    Style { color: [92.0, 98.0, 96.0], pattern: 0.0, post_spacing: 3.0, plinth: 0.0 },
];

/// Часть столба: половины длины и ширины, низ, верх, материал, цвет.
type PostPart = ([f64; 2], [f64; 2], i16, Rgb);

const PARK_POST: [PostPart; 4] = [
    ([0.44, 0.44], [0.0, 1.1], PLASTER, [206.0, 200.0, 184.0]),
    ([0.36, 0.36], [1.1, 2.9], PLASTER, [164.0, 116.0, 66.0]),
    ([0.46, 0.46], [2.9, 3.4], PLASTER, [216.0, 210.0, 194.0]),
    ([0.26, 0.26], [3.4, 3.9], PLASTER, [206.0, 200.0, 184.0]),
];
const GRANITE_POST: [PostPart; 3] = [
    ([0.4, 0.4], [0.0, 3.3], STONE, [160.0, 138.0, 126.0]),
    ([0.5, 0.5], [3.3, 3.55], STONE, [160.0, 138.0, 126.0]),
    ([0.26, 0.26], [3.55, 4.0], STONE, [160.0, 138.0, 126.0]),
];

/// Отрезок ограды, об который можно удариться.
#[derive(Clone, Copy, Debug, PartialEq, wincode::SchemaRead, wincode::SchemaWrite)]
pub struct FenceSegment {
    pub from: [f64; 2],
    pub to: [f64; 2],
    pub top: f64,
}

/// Ограды города, снятые с проезжей части.
#[derive(Clone, Debug)]
pub struct Fences {
    fences: Vec<Fence>,
}

/// Разбирает таблицу: число записано двумя знаками, по 85 значений на знак.
fn unpack() -> Vec<Fence> {
    let digits: Vec<i32> = {
        let alphabet: Vec<u8> = (35..127_u8).filter(|code| !b"\\`$\"'&<>".contains(code)).collect();
        let table = include_bytes!("../../data/fences.txt");
        table.iter().map(|code| alphabet.iter().position(|known| known == code).expect("знак из таблицы") as i32).collect()
    };
    let mut numbers = digits.as_chunks::<2>().0.iter().map(|[high, low]| high * 85 + low - 3612);
    let mut fences = vec![];
    while let Some(header) = numbers.next() {
        let mut number = || numbers.next().expect("таблица не обрывается");
        let height = f64::from(number()) / 10.0;
        let [mut x, mut y] = [number() * 10, number() * 10];
        let points = (0..header % 100).map(|_| {
            x += number();
            y += number();
            [f64::from(x) / 10.0, f64::from(y) / 10.0]
        });
        fences.push(Fence { points: points.collect(), style: (header / 100) as u32, height });
    }
    fences
}

/// Пролёт между двумя точками, в координатах плитки.
struct Span {
    from: [f64; 2],
    direction: [f64; 2],
}

impl Fences {
    pub fn new(plan: &CityPlan) -> Self {
        Self { fences: clear_fences(&unpack(), tile_index_at, |tile| Corridor::new(plan.roads_in(tile))) }
    }

    /// Строит ограды плитки и отдаёт отрезки для столкновений.
    pub fn build(&self, mesh: &mut TileMeshBuilder, [left, bottom]: [f64; 2]) -> Vec<FenceSegment> {
        let mut segments = vec![];
        for fence in &self.fences {
            let style = &STYLES[fence.style as usize];
            let height = min(3.0, fence.height);
            let base = if style.plinth > 0.0 { style.plinth } else { 0.05 };
            let mut passed = 0.0;
            for (i, pair) in fence.points.windows(2).enumerate() {
                let [[x1, y1], [x2, y2]] = [pair[0], pair[1]].map(|[x, y]| [x - left, y - bottom]);
                let length = length2(x2 - x1, y2 - y1);
                let run = [passed, passed + length];
                passed = run[1];
                let middle = [(x1 + x2) / 2.0, (y1 + y2) / 2.0];
                if length < 0.05 || middle.iter().any(|v| !(0.0..TILE_SIZE).contains(v)) {
                    continue;
                }
                if fence.height > 0.4 {
                    segments.push(FenceSegment { from: pair[0], to: pair[1], top: base + height });
                }
                let span = Span { from: [x1, y1], direction: [(x2 - x1) / length, (y2 - y1) / length] };
                span.add_lattice(mesh, style, [x2, y2], run, [base, height]);
                if style.plinth > 0.0 {
                    let plinth = ([length / 2.0, 0.2], [0.0, style.plinth], STONE, [150.0, 128.0, 118.0]);
                    span.add_post(mesh, length / 2.0, plinth);
                }
                let count = max(1.0, round(length / style.post_spacing));
                for k in u32::from(i > 0)..=count as u32 {
                    span.add_styled_post(mesh, length * f64::from(k) / count, fence.style, height, k % 2 == 0);
                }
            }
        }
        segments
    }
}

impl Span {
    fn add_lattice(&self, mesh: &mut TileMeshBuilder, style: &Style, to: [f64; 2], run: [f64; 2], [base, height]: [f64; 2]) {
        let pattern = if height < 0.8 { 1.0 } else { style.pattern } * 64.0 + round(height * 20.0);
        let coat = Coat { color: style.color, material: LATTICE };
        let corners = [(self.from, run[0], 0.0), (to, run[1], 0.0), (to, run[1], height), (self.from, run[0], height)];
        for side in [1.0, -1.0] {
            let normal = [self.direction[1] * side, 0.0, self.direction[0] * side];
            let [a, b, c, d] =
                corners.map(|(at, u, v)| mesh.put(Vertex { alpha: pattern, ..Vertex::new(at, base + v, normal, coat).with_uv(u, v) }));
            mesh.quad(if side > 0.0 { [a, b, c, d] } else { [b, a, d, c] });
        }
    }

    fn add_styled_post(&self, mesh: &mut TileMeshBuilder, along: f64, style: u32, height: f64, is_even: bool) {
        let color = STYLES[style as usize].color;
        let mut add = |part: PostPart| self.add_post(mesh, along, part);
        match style {
            2 => PARK_POST.into_iter().for_each(add),
            3 => GRANITE_POST.into_iter().for_each(add),
            4 => {
                add(([0.14, 0.14], [0.0, 4.0], IRON, color));
                add(([0.1, 0.1], [4.0, 4.4], GILT, [226.0, 168.0, 62.0]));
            }
            5 => {
                add(([0.11, 0.11], [0.0, height + 0.15], IRON, color));
                add(([0.27, 0.13], [0.55, 1.1], IRON, color));
            }
            _ if height > 0.8 || is_even => add(([0.035, 0.035], [0.0, height + 0.06], IRON, color)),
            _ => {}
        }
    }

    fn add_post(&self, mesh: &mut TileMeshBuilder, along: f64, (half, [bottom, top], material, color): PostPart) {
        let coat = Coat { color, material };
        let [dx, dy] = self.direction;
        let corners = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]].map(|[end, side]| {
            let (along, aside) = (along + half[0] * end, half[1] * side);
            [self.from[0] + dx * along - dy * aside, self.from[1] + dy * along + dx * aside]
        });
        for side in 0..4 {
            let (from, to) = (corners[side], corners[(side + 1) % 4]);
            let (ex, ey) = (to[0] - from[0], to[1] - from[1]);
            let length = length2(ex, ey);
            let normal = [ey / length, 0.0, ex / length];
            let vertex = |at: [f64; 2], z: f64, u: f64| Vertex::new(at, z, normal, coat).with_uv(u, z);
            mesh.face([vertex(from, bottom, 0.0), vertex(to, bottom, length), vertex(to, top, length), vertex(from, top, 0.0)]);
        }
        mesh.face(corners.map(|corner| Vertex::new(corner, top, [0.0, 1.0, 0.0], coat).with_uv(corner[0], corner[1])));
    }
}
