//! Съезд моста Александра Невского: настил, подпорные стены, лестницы и перила. Кладётся прямо в сетку плитки.

use crate::geometry::{TileBox, add_box};
use crate::tiles::{TileMeshBuilder, touches_bridge_approach};
use shared::city::TILE_SIZE;
use shared::geometry::Rgb;
use shared::js::{atan2, round};
use shared::landmarks::nevsky_bridge::{AXIS, HEIGHT_AT_START, STAIR_STATIONS, deck_height, deck_width, from_local};
use shared::math::{clamp01, length2};

const STONE: Rgb = [158.0, 148.0, 136.0];
const ASPHALT: Rgb = [70.0, 71.0, 74.0];
const SIDEWALK: Rgb = [150.0, 146.0, 138.0];
const STAIR_RAIL: Rgb = [52.0, 56.0, 58.0];
const FENCE_METAL: Rgb = [176.0, 180.0, 182.0];

const LEFT: [f64; 3] = [-AXIS[1], 0.0, -AXIS[0]];
const RIGHT: [f64; 3] = [AXIS[1], 0.0, AXIS[0]];

const FENCE_LINES: [[f64; 4]; 4] = [
    [4732.0, -1302.0, 4782.0, -1286.0],
    [4736.5, -1316.8, 4786.0, -1301.6],
    [4770.0, -1407.0, 4818.0, -1383.4],
    [4777.0, -1421.8, 4824.0, -1398.2],
];

/// Добавляет в плитку с углом `origin` её часть съезда.
pub fn build_bridge_approach(mesh: &mut TileMeshBuilder, origin: [f64; 2]) {
    if !touches_bridge_approach(origin) {
        return;
    }
    let mut approach = Approach { mesh, origin, angle: atan2(AXIS[1], AXIS[0]) };
    let mut along = 0.0;
    while along < 178.0 {
        let next = along + if along < 150.0 { 6.0 } else { 4.0 };
        if approach.has_in_tile((along + next) / 2.0, 8.0) {
            approach.add_section(along, next);
        }
        along = next;
    }
    approach.add_abutment();
    approach.add_underpass_lamps();
    for (across, side) in [(-10.5, -1.0), (28.0, 1.0)] {
        approach.add_stairs(across, side);
    }
    for line in FENCE_LINES {
        approach.add_fence(line);
    }
}

/// Точка на поперечнике моста: сколько вдоль, поперёк и вверх.
type Spot = [f64; 3];

#[derive(Clone, Copy)]
struct Surface {
    material: i16,
    normal: [f64; 3],
    color: Rgb,
}

impl Surface {
    fn stone(normal: [f64; 3]) -> Self {
        Self { material: 2, normal, color: STONE }
    }
}

/// Кусок настила: начало, конец и уклон.
struct Section {
    from: f64,
    to: f64,
    normal: [f64; 3],
}

struct Approach<'a> {
    mesh: &'a mut TileMeshBuilder,
    origin: [f64; 2],
    angle: f64,
}

/// Поперёк моста от края настила наружу.
fn side_across(side: f64, along: f64, offset: f64) -> f64 {
    if side < 0.0 { -5.5 - offset } else { deck_width(along) + 5.5 + offset }
}

impl Approach<'_> {
    fn is_in_tile(&self, [x, y]: [f64; 2]) -> bool {
        let [left, bottom] = self.origin;
        x >= left && x < left + TILE_SIZE && y >= bottom && y < bottom + TILE_SIZE
    }

    fn has_in_tile(&self, along: f64, across: f64) -> bool {
        self.is_in_tile(from_local(along, across))
    }

    fn vertex(&mut self, [along, across, z]: Spot, surface: Surface, uv: [f64; 2]) -> u32 {
        let [x, y] = from_local(along, across);
        let at = [x - self.origin[0], z, -(y - self.origin[1])];
        self.mesh.add_vertex(at, surface.material, surface.normal, surface.color, uv)
    }

    fn add_block(&mut self, [along, across, bottom]: Spot, half: [f64; 2], height: f64, color: Rgb, material: i16) {
        let [x, y] = from_local(along, across);
        if self.is_in_tile([x, y]) {
            let center = [x - self.origin[0], y - self.origin[1]];
            add_box(self.mesh, &TileBox { center, base_y: bottom, angle: self.angle, half, height, color, material });
        }
    }

    /// Полоса настила между двумя поперечниками. `from` и `to`: ближний и дальний край.
    fn add_deck_strip(&mut self, section: &Section, from: [f64; 2], to: [f64; 2], lift: f64, material: i16, color: Rgb) {
        let surface = Surface { material, normal: section.normal, color };
        let [bottom, top] = [section.from, section.to].map(|along| deck_height(along) + lift);
        let [a, b, c, d] =
            [[section.from, from[0], bottom], [section.to, to[0], top], [section.to, to[1], top], [section.from, from[1], bottom]]
                .map(|spot| self.vertex(spot, surface, [spot[0], spot[1]]));
        self.mesh.add_quad(a, b, c, d);
    }

    /// Стенка вдоль края. `bottom` без числа: до земли, иначе от настила.
    fn add_side_wall(&mut self, side: f64, offset: f64, [bottom, top]: [Option<f64>; 2], is_outward: bool, [from, to]: [f64; 2]) {
        let faces_right = (side < 0.0) == is_outward;
        let surface = Surface::stone(if faces_right { RIGHT } else { LEFT });
        let height = |along: f64, rise: Option<f64>| rise.map_or(-0.1, |rise| deck_height(along) + rise);
        let [a, b, c, d] = [(from, bottom), (to, bottom), (to, top), (from, top)].map(|(along, rise)| {
            let z = height(along, rise);
            self.vertex([along, side_across(side, along, offset), z], surface, [along, z])
        });
        if faces_right {
            self.mesh.add_quad(a, b, c, d);
        } else {
            self.mesh.add_quad(b, a, d, c);
        }
    }

    /// Ребро стенки сверху.
    fn ledge(&mut self, side: f64, section: &Section, [from, to]: [f64; 2], offset: f64, rise: f64) -> [u32; 2] {
        let surface = Surface::stone(section.normal);
        [from, to].map(|along| {
            let spot = [along, side_across(side, along, offset), deck_height(along) + rise];
            self.vertex(spot, surface, [along, offset])
        })
    }

    /// Верх стенки между двумя рёбрами.
    fn cover(&mut self, side: f64, inner: [u32; 2], outer: [u32; 2]) {
        let [[a, b], [c, d]] = if side < 0.0 { [outer, inner] } else { [inner, outer] };
        self.mesh.add_quad(a, b, d, c);
    }

    fn add_section(&mut self, from: f64, to: f64) {
        let slope = (deck_height(to) - deck_height(from)) / (to - from);
        let length = length2(1.0, slope);
        let section = &Section { from, to, normal: [(-AXIS[0] * slope) / length, 1.0 / length, (AXIS[1] * slope) / length] };
        let carriageway = |along: f64| [5.42, deck_width(along) - 5.42];
        self.add_deck_strip(section, carriageway(from), carriageway(to), 0.045, 0, ASPHALT);
        for side in [-1.0, 1.0] {
            let sidewalk = |along: f64| {
                let (inner, outer) = (side_across(side, along, 0.0), side_across(side, along, 3.1));
                if side < 0.0 { [outer, inner] } else { [inner, outer] }
            };
            self.add_deck_strip(section, sidewalk(from), sidewalk(to), 0.2, 1, SIDEWALK);
            self.add_side_wall(side, 0.0, [Some(0.04), Some(0.2)], false, [from, to]);
            if from < 156.0 {
                self.add_parapet(side, section);
            }
        }
    }

    /// Подпорная стена с парапетом. Там, где лестница, в парапете проход.
    fn add_parapet(&mut self, side: f64, section: &Section) {
        let (from, to) = (section.from, section.to);
        self.add_side_wall(side, 3.5, [None, Some(0.16)], true, [from, to]);
        let runs = if from == 30.0 { &[[from, STAIR_STATIONS[1]], [STAIR_STATIONS[2], to]][..] } else { &[[from, to]] };
        for &run in runs {
            self.add_side_wall(side, 3.5, [Some(0.16), Some(1.02)], true, run);
            self.add_side_wall(side, 3.1, [Some(0.2), Some(1.02)], false, run);
            let inner = self.ledge(side, section, run, 3.04, 1.02);
            let outer = self.ledge(side, section, run, 3.6, 1.02);
            self.cover(side, inner, outer);
        }
        let wall = self.ledge(side, section, [from, to], 3.5, 0.16);
        let lip = self.ledge(side, section, [from, to], 3.68, 0.16);
        self.cover(side, wall, lip);
        self.add_side_wall(side, 3.68, [Some(-0.12), Some(0.16)], true, [from, to]);
        if deck_height(from) > 0.5 {
            self.add_block([from, side_across(side, from, 3.45), -0.1], [0.3, 0.24], deck_height(from) + 1.3, STONE, 2);
        }
    }

    /// Торец у начала пролётов.
    fn add_abutment(&mut self) {
        if !self.has_in_tile(0.0, 9.0) {
            return;
        }
        let height = HEIGHT_AT_START - 0.35;
        let surface = Surface::stone([-AXIS[0], 0.0, AXIS[1]]);
        let mut across = -9.0;
        while across < 26.4 {
            let [a, b, c, d] = [[across + 5.9, -0.1], [across, -0.1], [across, height], [across + 5.9, height]]
                .map(|[across, z]| self.vertex([0.04, across, z], surface, [across, z]));
            self.mesh.add_quad(a, b, c, d);
            across += 5.9;
        }
    }

    fn add_underpass_lamps(&mut self) {
        for along in [46.0, 58.0, 83.0] {
            for across in [-9.02, deck_width(along) + 9.02] {
                self.add_block([along, across, 0.05], [0.65, 0.05], 2.1, [74.0, 82.0, 84.0], 9);
            }
        }
    }

    fn add_stairs(&mut self, across: f64, side: f64) {
        const STEPS: u32 = 30;
        let [bottom, top, end] = STAIR_STATIONS;
        let landing = deck_height(32.0) + 0.2;
        let tread = (top - bottom - 3.2) / f64::from(STEPS);
        self.add_block([(top + end) / 2.0, across, -0.1], [(end - top) / 2.0, 1.45], landing + 0.1, STONE, 2);
        let mut along = top;
        for step in 1..STEPS {
            let size = if step % 10 == 0 { tread + 1.6 } else { tread };
            let height = landing * (1.0 - f64::from(step) / f64::from(STEPS)) + 0.1;
            self.add_block([along - size / 2.0, across, -0.1], [size / 2.0, 1.2], height, [166.0, 158.0, 148.0], 2);
            along -= size;
        }
        let rail_across = across + side * 1.12;
        let rail_base = |along: f64| if along > top { landing } else { landing * clamp01((along - bottom) / (top - bottom)) };
        let mut baluster = bottom + 0.2;
        while baluster < end {
            self.add_block([baluster, rail_across, rail_base(baluster) - 0.1], [0.03, 0.03], 1.1, STAIR_RAIL, 9);
            baluster += 1.63;
        }
        if self.has_in_tile(24.0, rail_across) {
            for lift in [0.5, 0.98] {
                for run in [[bottom + 0.2, top], [top, end - 0.05]] {
                    let ends = run.map(|along| [along, rail_base(along) + lift]);
                    self.add_rail_face(rail_across, ends, 0.0, RIGHT);
                    self.mesh.repeat_last_quad_reversed();
                    self.add_rail_face(rail_across, ends, 0.0, RIGHT);
                    self.add_rail_face(rail_across, ends, 0.06, [0.0, 1.0, 0.0]);
                }
            }
        }
        self.add_block([end - 0.04, across, landing + 0.9], [0.03, 1.15], 0.06, STAIR_RAIL, 9);
        self.add_block([end - 0.04, across, landing + 0.4], [0.03, 1.15], 0.05, STAIR_RAIL, 9);
    }

    /// Грань поручня от левого края: стоячая или лежачая шириной `width`.
    fn add_rail_face(&mut self, rail_across: f64, [from, to]: [[f64; 2]; 2], width: f64, normal: [f64; 3]) {
        let surface = Surface { material: 9, normal, color: STAIR_RAIL };
        let (near, far) = (rail_across - 0.03, rail_across + if width > 0.0 { 0.03 } else { -0.03 });
        let rise = if width > 0.0 { 0.0 } else { 0.06 };
        let [a, b, c, d] = [
            ([from[0], near, from[1]], [0.0, 0.0]),
            ([to[0], near, to[1]], [1.0, 0.0]),
            ([to[0], far, to[1] + rise], [1.0, 1.0]),
            ([from[0], far, from[1] + rise], [0.0, 1.0]),
        ]
        .map(|(spot, uv)| self.vertex(spot, surface, uv));
        self.mesh.add_quad(a, b, c, d);
    }

    /// Трубчатая ограда вдоль тротуара под мостом.
    fn add_fence(&mut self, [x0, y0, x1, y1]: [f64; 4]) {
        let length = length2(x1 - x0, y1 - y0);
        let posts = round(length / 2.5);
        let angle = atan2(y1 - y0, x1 - x0);
        let [left, bottom] = self.origin;
        for k in (0..=posts as u32).map(f64::from) {
            let (x, y) = (x0 + ((x1 - x0) * k) / posts, y0 + ((y1 - y0) * k) / posts);
            if !self.is_in_tile([x, y]) {
                continue;
            }
            let post = TileBox {
                center: [x - left, y - bottom],
                base_y: 0.1,
                angle,
                half: [0.035, 0.035],
                height: 1.0,
                color: FENCE_METAL,
                material: 9,
            };
            add_box(self.mesh, &post);
            if k < posts {
                let center = [x + (x1 - x0) / posts / 2.0 - left, y + (y1 - y0) / posts / 2.0 - bottom];
                for base_y in [0.45, 0.75, 1.05] {
                    add_box(self.mesh, &TileBox { center, base_y, half: [length / posts / 2.0, 0.025], height: 0.05, ..post });
                }
            }
        }
    }
}
