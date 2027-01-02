//! Елагин остров: дворец, парапет на Стрелке и кормушки для птиц.

use std::f64::consts::PI;

use super::statues::{LionOptions, LionPose, add_lion};
use super::{Clearing, LocalDetail};
use crate::geometry::{LatheOptions, LatticePanel, MeshBuilder, Rgb, SlabFaces, TubeOptions, WallSlab, add_wall_slab};
use crate::js::{self, atan2, cos, sin};

const DEGREES_PER_RADIAN: f64 = 180.0 / PI;
/// Штукатурка и гранит.
const PLASTER: f64 = 15.0;
const GRANITE: f64 = 2.0;

pub const WHITE_STONE: Rgb = [238.0, 239.0, 235.0];
pub const PLINTH_STONE: Rgb = [186.0, 178.0, 162.0];
const WINDOW_WOOD: Rgb = [156.0, 98.0, 52.0];
const STEP_STONE: Rgb = [206.0, 198.0, 182.0];
const LION_STONE: Rgb = [226.0, 226.0, 220.0];

/// Середина ротонды в осях восточного фасада.
pub const ROTUNDA: [f64; 2] = [-0.4, -3.2];

const EAST_START: [f64; 2] = [-2541.4, 4463.4];
const EAST_END: [f64; 2] = [-2539.4, 4509.6];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Facade {
    East,
    West,
    North,
    South,
}

impl Facade {
    /// Ставит начало координат в середину фасада, x вдоль него, z от стены.
    pub fn place(self, builder: &mut MeshBuilder) {
        let heading = atan2(EAST_END[1] - EAST_START[1], EAST_END[0] - EAST_START[0]) * DEGREES_PER_RADIAN;
        let side = match self {
            Self::East => {
                place_along(builder, EAST_START, EAST_END);
                return;
            }
            Self::West => {
                builder.at(-2567.2, 4487.7, heading + 180.0);
                return;
            }
            Self::North => 1.0,
            Self::South => -1.0,
        };
        Self::East.place(builder);
        let [x, z] = builder.to_scene(side * 23.1, -13.45);
        builder.at(x, -z, heading + side * 90.0);
    }
}

/// Ставит начало в середину отрезка и отвечает его длиной.
fn place_along(builder: &mut MeshBuilder, start: [f64; 2], end: [f64; 2]) -> f64 {
    let (dx, dy) = (end[0] - start[0], end[1] - start[1]);
    builder.at((start[0] + end[0]) / 2.0, (start[1] + end[1]) / 2.0, atan2(dy, dx) * DEGREES_PER_RADIAN);
    js::hypot(&[dx, dy])
}

/// Окно: середина, низ, размер и глубина от плоскости фасада.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PalaceWindow {
    pub facade: Facade,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub z: f64,
    pub is_arched: bool,
}

pub fn palace_windows() -> Vec<PalaceWindow> {
    use Facade::{East, North, South, West};
    let window = |facade, x, y, width, height, z| PalaceWindow { facade, x, y, width, height, z, is_arched: false };
    let mut windows = vec![];
    for side in [1.0, -1.0] {
        for x in [7.7, 10.2, 12.8] {
            windows.extend([window(East, side * x, 3.0, 1.35, 2.5, -2.6), window(East, side * x, 8.6, 1.35, 1.8, -2.6)]);
        }
        for x in [11.4, 13.6] {
            windows.extend([window(West, side * x, 3.0, 1.3, 2.5, 0.05), window(West, side * x, 8.6, 1.3, 1.8, 0.05)]);
        }
        for facade in [East, West] {
            windows.extend([window(facade, side * 19.0, 2.6, 1.5, 2.7, 0.02), window(facade, side * 19.0, 8.6, 1.4, 1.8, 0.02)]);
        }
        windows.extend([9.6, 7.6].map(|x| window(West, side * x, 12.9, 1.3, 2.3, -3.8)));
    }
    for x in [-7.0, -3.5, 0.0, 3.5, 7.0] {
        let arched = PalaceWindow { is_arched: true, ..window(West, x, 2.1, 1.5, 3.1, 0.05) };
        windows.extend([arched, window(West, x, 8.6, 1.3, 1.8, 0.05)]);
    }
    windows.extend([-3.0, 0.0, 3.0].map(|x| window(West, x, 12.9, 1.7, 2.3, -3.8)));
    windows.extend([1.0, -1.0].map(|side| window(East, side * 9.0, 12.9, 1.4, 2.3, -3.95)));
    for facade in [North, South] {
        for i in 0..8 {
            let x = -10.6 + f64::from(i) * 3.03;
            windows.extend([window(facade, x, 3.0, 1.25, 2.3, 0.0), window(facade, x, 8.6, 1.25, 1.8, 0.0)]);
        }
    }
    windows
}

/// Колонна: фасад, место вдоль него и вынос.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PalaceColumn {
    pub facade: Facade,
    pub x: f64,
    pub z: f64,
}

pub fn palace_columns() -> Vec<PalaceColumn> {
    let mut columns = vec![];
    for side in [1.0, -1.0] {
        for facade in [Facade::East, Facade::West] {
            columns.extend([3.55, 2.25, -2.25, -3.55].map(|offset| PalaceColumn { facade, x: side * 19.0 + offset, z: 0.95 }));
        }
    }
    columns.extend((0..6).map(|i| PalaceColumn { facade: Facade::West, x: -8.75 + f64::from(i) * 3.5, z: 2.6 }));
    columns.extend((0..8).map(|i| {
        let angle = (f64::from(i) - 3.5) * 0.42;
        PalaceColumn { facade: Facade::East, x: ROTUNDA[0] + sin(angle) * 6.55, z: ROTUNDA[1] + cos(angle) * 6.55 }
    }));
    columns
}

/// Решётку рисует сборщик деталей, он ставит её в сборщик сеток заранее.
fn add_lattice(builder: &mut MeshBuilder, panel: LatticePanel) {
    let draw = builder.lattice_panel.expect("решётка поставлена до сборки деталей");
    draw(builder, panel);
}

fn add_balustrade(builder: &mut MeshBuilder, [start, end]: [f64; 2], y: f64, z: f64, sections: Option<u32>) {
    let length = end - start;
    let sections = sections.unwrap_or_else(|| js::max(1.0, js::round(length / 2.6)) as u32);
    for i in 0..=sections {
        builder.block(start + (length * f64::from(i)) / f64::from(sections), y, z, 0.2, 0.95, 0.2, PLASTER, WHITE_STONE);
    }
    builder.block((start + end) / 2.0, y + 0.84, z, length, 0.09, 0.14, PLASTER, WHITE_STONE);
    let panel = LatticePanel { left_x: start, right_x: end, base_y: y + 0.05, z, height: 0.8, pattern: 1, color: WHITE_STONE };
    add_lattice(builder, panel);
}

/// Ваза с ручками на постаменте.
fn add_vase(builder: &mut MeshBuilder, [x, z]: [f64; 2], pedestal: f64) {
    let profile = [
        [0.42, 0.0],
        [0.42, 0.12],
        [0.16, 0.3],
        [0.17, 0.44],
        [0.34, 0.6],
        [0.56, 1.05],
        [0.64, 1.5],
        [0.63, 1.62],
        [0.74, 1.68],
        [0.74, 1.76],
        [0.5, 1.86],
        [0.3, 2.02],
        [0.12, 2.1],
        [0.15, 2.24],
        [0.04, 2.42],
        [0.0, 2.44],
    ];
    builder
        .block(x, 0.0, z, 1.5, pedestal, 1.5, GRANITE, PLINTH_STONE)
        .block(x, pedestal - 0.14, z, 1.66, 0.16, 1.66, PLASTER, WHITE_STONE)
        .lathe(x, pedestal + 0.02, z, &profile, PLASTER, WHITE_STONE, LatheOptions::segments(18));
    for side in [1.0, -1.0] {
        let handle = [[0.6, 1.62], [0.84, 1.5], [0.8, 1.2], [0.58, 1.1]].map(|[out, up]| [x + side * out, pedestal + up, z, 0.045]);
        let options = TubeOptions { segments: Some(5), steps: Some(2), ..TubeOptions::default() };
        builder.tube(&handle, PLASTER, WHITE_STONE, options);
    }
}

/// Прямой марш из пяти ступеней на западной стороне.
fn add_steps(builder: &mut MeshBuilder, start_z: f64, top_y: f64) {
    const LEFT: f64 = -6.1;
    const RIGHT: f64 = 6.1;
    const TREAD: f64 = 0.34;
    const RISER: f64 = 0.2;
    for i in 0..5 {
        let y = top_y - (f64::from(i) + 1.0) * RISER;
        let z = start_z + (f64::from(i) + 1.0) * TREAD;
        let front = [[LEFT, y + RISER, z], [RIGHT, y + RISER, z], [RIGHT, y, z], [LEFT, y, z]];
        let top = [[LEFT, y, z], [RIGHT, y, z], [RIGHT, y, z + TREAD], [LEFT, y, z + TREAD]];
        builder.face(front, [0.0, 0.0, 1.0], PLASTER, [168.0, 160.0, 146.0]).face(top, [0.0, 1.0, 0.0], PLASTER, STEP_STONE);
        for (x, side) in [(RIGHT, 1.0), (LEFT, -1.0)] {
            let cheek = [[x, 0.0, z - TREAD], [x, 0.0, z], [x, y + RISER, z], [x, y + RISER, z - TREAD]];
            builder.face(cheek, [side, 0.0, 0.0], PLASTER, PLINTH_STONE);
        }
    }
}

fn add_columns(builder: &mut MeshBuilder) {
    let profile = [
        [0.55, 0.0],
        [0.55, 0.14],
        [0.44, 0.24],
        [0.43, 0.5],
        [0.44, 3.0],
        [0.37, 7.1],
        [0.4, 7.16],
        [0.38, 7.24],
        [0.46, 7.62],
        [0.44, 7.66],
        [0.55, 8.0],
    ];
    for PalaceColumn { facade, x, z } in palace_columns() {
        facade.place(builder);
        builder
            .block(x, 2.0, z, 1.12, 0.16, 1.12, PLASTER, WHITE_STONE)
            .lathe(x, 2.16, z, &profile, PLASTER, WHITE_STONE, LatheOptions::segments(14))
            .block(x, 10.16, z, 1.06, 0.24, 1.06, PLASTER, WHITE_STONE);
    }
}

fn add_window_frames(builder: &mut MeshBuilder) {
    for PalaceWindow { facade, x, y, width, height, z, is_arched } in palace_windows() {
        facade.place(builder);
        let mut bar = |x: f64, y: f64, width: f64, height: f64, front: f64, faces: SlabFaces| {
            add_wall_slab(builder, WallSlab { faces, ..WallSlab::new(x, y, width, height, z + 0.1, z + front, WINDOW_WOOD) });
        };
        let upright = SlabFaces::SIDES | SlabFaces::TOP;
        bar(x, y, 0.09, height + if is_arched { width / 2.0 } else { 0.0 }, 0.17, upright);
        let crossbars: &[f64] = if is_arched { &[0.0, 0.45, 1.0] } else { &[0.0, 0.6] };
        for &part in crossbars {
            bar(x, y + height * part - if part == 1.0 { 0.08 } else { 0.0 }, width, 0.09, 0.16, SlabFaces::TOP);
        }
        for side in [1.0, -1.0] {
            bar(x + side * (width / 2.0 - 0.05), y, 0.1, height, 0.17, upright);
        }
    }
}

fn add_rotunda(builder: &mut MeshBuilder) {
    Facade::East.place(builder);
    // радиус остекления, низ, ширина окна, высота, где перекладина
    let rows = [[6.02, 2.05, 1.4, 4.0, 3.1], [6.02, 8.4, 1.3, 1.8, 1.1], [6.33, 13.2, 1.35, 2.4, 1.5]];
    for window in -3..4 {
        let middle = f64::from(window) * 0.42;
        for [radius, base, width, height, transom] in rows {
            let point = |offset: f64| {
                let angle = middle + offset / radius;
                [ROTUNDA[0] + sin(angle) * radius, ROTUNDA[1] + cos(angle) * radius]
            };
            for offset in [-width / 2.0, 0.0, width / 2.0] {
                let [x, z] = point(offset);
                builder.block(x, base, z, 0.1, height, 0.1, PLASTER, WINDOW_WOOD);
            }
            for y in [base, base + transom, base + height] {
                let ([x0, z0], [x1, z1]) = (point(-width / 2.0), point(width / 2.0));
                builder.bar([x0, y, z0], [x1, y, z1], 0.1, PLASTER, WINDOW_WOOD);
            }
        }
    }
    for pier in 0..8 {
        for offset in [-0.05, 0.05] {
            let angle = (f64::from(pier) - 3.5) * 0.42 + offset;
            let (x, z) = (ROTUNDA[0] + sin(angle) * 6.32, ROTUNDA[1] + cos(angle) * 6.32);
            let pilaster = [[0.24, 0.0], [0.2, 3.4], [0.28, 3.7]];
            builder.lathe(x, 12.42, z, &pilaster, PLASTER, WHITE_STONE, LatheOptions::segments(8));
        }
    }
}

fn add_attic(builder: &mut MeshBuilder) {
    Facade::West.place(builder);
    for x in [-10.4, -8.6, -6.6, -1.5, 1.5, -4.6, 4.6, 6.6, 8.6, 10.4] {
        let pilaster = [[0.26, 0.0], [0.22, 3.0], [0.3, 3.4]];
        builder.lathe(x, 13.0, -3.95, &pilaster, PLASTER, WHITE_STONE, LatheOptions::segments(8));
    }
    const RAILS: [f64; 2] = [-3.9, -22.6];
    for post in 0..9 {
        for z in RAILS {
            builder.block(-11.8 + f64::from(post) * 2.95, 17.0, z, 0.34, 1.05, 0.34, PLASTER, WHITE_STONE);
        }
    }
    for z in RAILS {
        let color = [196.0, 200.0, 202.0];
        add_lattice(builder, LatticePanel { left_x: -11.8, right_x: 11.8, base_y: 17.05, z, height: 0.8, pattern: 0, color });
    }
}

fn add_terraces(builder: &mut MeshBuilder) {
    Facade::East.place(builder);
    for (side, run) in [(1.0, [9.6, 24.6]), (-1.0, [-24.6, -9.6])] {
        add_balustrade(builder, run, 2.0, 1.6, None);
        for y in [0.05, 1.75] {
            builder.block(side * 17.0, y, 1.86, 15.4, 0.22, 0.1, GRANITE, STEP_STONE);
        }
    }
    for facade in [Facade::North, Facade::South] {
        facade.place(builder);
        add_balustrade(builder, [-14.8, 14.8], 2.0, 1.5, None);
    }
}

fn add_east_stairs(builder: &mut MeshBuilder) {
    Facade::East.place(builder);
    let mut profile = vec![[8.6, 2.02]];
    for step in 1..=11 {
        let (radius, drop) = (8.9 + f64::from(step) * 0.36, (f64::from(step) * 2.0) / 11.0);
        profile.extend([[radius, 2.02 - drop + 2.0 / 11.0], [radius, 2.02 - drop]]);
    }
    let options = LatheOptions { hard: true, start_angle: PI / 2.0 - 0.92, arc: Some(1.84), ..LatheOptions::segments(26) };
    builder.lathe(ROTUNDA[0], 0.0, ROTUNDA[1], &profile, PLASTER, [204.0, 196.0, 180.0], options);
    for side in [1.0, -1.0] {
        for [radius, angle, pedestal] in [[9.4, 1.02, 2.7], [12.4, 1.0, 1.35]] {
            add_vase(builder, [ROTUNDA[0] + side * sin(angle) * radius, ROTUNDA[1] + cos(angle) * radius], pedestal);
        }
    }
}

fn add_west_stairs(builder: &mut MeshBuilder) {
    Facade::West.place(builder);
    for (side, run) in [(1.0, [6.2, 9.8]), (-1.0, [-9.8, -6.2])] {
        add_balustrade(builder, run, 2.0, 8.0, Some(1));
        builder.block(side * 6.4, 0.0, 11.0, 0.5, 1.1, 5.8, GRANITE, PLINTH_STONE);
    }
    add_steps(builder, 8.2, 2.02);
    builder.block(0.0, 0.0, 10.6, 12.2, 1.02, 1.4, PLASTER, STEP_STONE);
    add_steps(builder, 11.3, 1.02);
    for side in [1.0, -1.0] {
        let (x, z) = (side * 6.2, 13.9);
        builder
            .block(x, 0.0, z, 1.9, 0.25, 1.15, GRANITE, PLINTH_STONE)
            .block(x, 0.25, z, 1.6, 1.05, 0.9, PLASTER, [214.0, 212.0, 204.0])
            .block(x, 1.3, z, 1.8, 0.14, 1.06, PLASTER, [222.0, 220.0, 212.0]);
        add_lion(builder, [x, 1.44, z], 0.92, PI / 2.0, PLASTER, LION_STONE, LION_WITH_BALL);
        builder.ball(x, 1.62, z + 0.5, [0.17; 3], PLASTER, LION_STONE, 14);
    }
}

const LION_WITH_BALL: LionOptions = LionOptions { pose: LionPose::Standing, has_paw_on_ball: true, has_gilt_wings: false };

/// Пологий полукруглый въезд для карет с парапетами.
fn add_ramp(builder: &mut MeshBuilder, side: f64) {
    const OUTER: f64 = 50.6;
    const INNER: f64 = 45.4;
    let point = |angle: f64, radius: f64| [side * sin(angle) * radius, 49.5 - cos(angle) * radius];
    let section = |i: u32| {
        let t = f64::from(i) / 9.0;
        (0.215 + t * 0.6, 2.0 * (1.0 - t) + 0.02)
    };
    for i in 1..=9 {
        let ((previous_angle, previous_y), (angle, y)) = (section(i - 1), section(i));
        let (outer, inner) = (point(angle, OUTER), point(angle, INNER));
        let (previous_outer, previous_inner) = (point(previous_angle, OUTER), point(previous_angle, INNER));
        let at = |[x, z]: [f64; 2], y: f64| [x, y, z];
        let road = [at(previous_outer, previous_y), at(outer, y), at(inner, y), at(previous_inner, previous_y)];
        builder.face(road, [0.0, 1.0, 0.0], PLASTER, [150.0, 146.0, 140.0]);
        let outward = [side * sin(angle), 0.0, -cos(angle)];
        for (start, end, normal) in [(previous_outer, outer, outward), (previous_inner, inner, outward.map(|v| -v))] {
            let wall = [at(start, 0.0), at(end, 0.0), at(end, y + 0.5), at(start, previous_y + 0.5)];
            builder.face(wall, normal, GRANITE, PLINTH_STONE).face(wall, normal.map(|v| -v), GRANITE, PLINTH_STONE).bar(
                at(start, previous_y + 0.52),
                at(end, y + 0.52),
                0.3,
                PLASTER,
                [214.0, 208.0, 194.0],
            );
        }
    }
    for radius in [OUTER, INNER] {
        let [x, z] = point(0.815, radius);
        builder.block(x, 0.0, z, 0.9, 0.9, 0.9, GRANITE, PLINTH_STONE).ball(x, 1.26, z, [0.4; 3], PLASTER, WHITE_STONE, 14);
    }
}

fn build_palace(builder: &mut MeshBuilder, _: [f64; 2]) {
    add_columns(builder);
    add_window_frames(builder);
    add_rotunda(builder);
    add_attic(builder);
    add_terraces(builder);
    add_east_stairs(builder);
    add_west_stairs(builder);
    for side in [1.0, -1.0] {
        add_ramp(builder, side);
    }
}

pub const SPIT_PARAPET: [[f64; 2]; 3] = [[-4428.0, 4583.4], [-4427.0, 4571.3], [-4420.8, 4554.4]];

/// Парапет и львы с шарами на Стрелке Елагина острова.
fn build_spit(builder: &mut MeshBuilder, _: [f64; 2]) {
    const ROCK: Rgb = [142.0, 124.0, 116.0];
    const COPING: Rgb = [164.0, 146.0, 138.0];
    const LION: Rgb = [206.0, 204.0, 198.0];
    for wall in SPIT_PARAPET.windows(2) {
        let length = place_along(builder, wall[0], wall[1]);
        builder.block(0.0, -1.2, 0.0, length + 0.3, 2.05, 0.5, GRANITE, ROCK);
        builder.block(0.0, 0.85, 0.0, length + 0.4, 0.14, 0.62, PLASTER, COPING);
    }
    for (start, end, side) in [([-4427.8, 4581.6], [-4427.2, 4574.0], 1.0), ([-4421.3, 4556.0], [-4424.0, 4563.0], -1.0)] {
        let [x, y]: [f64; 2] = start;
        let [end_x, end_y]: [f64; 2] = end;
        builder
            .at(x, y, atan2(end_y - y, end_x - x) * DEGREES_PER_RADIAN)
            .block(0.0, -0.6, 0.0, 2.7, 2.5, 1.35, GRANITE, ROCK)
            .block(0.0, 1.9, 0.0, 2.85, 0.16, 1.5, PLASTER, COPING)
            .block(0.0, 2.06, 0.0, 2.3, 0.1, 0.95, PLASTER, LION);
        add_lion(builder, [-0.1, 2.16, 0.0], 1.18, 0.0, PLASTER, LION, LION_WITH_BALL);
        builder
            .ball(0.62, 2.35, side * 0.13, [0.2; 3], PLASTER, LION, 14)
            .block(-2.1, 0.1, 0.0, 1.5, 0.36, 0.7, GRANITE, ROCK)
            .block(-2.1, 0.46, 0.0, 1.6, 0.1, 0.8, PLASTER, COPING);
    }
}

pub const BIRD_FEEDERS: [[f64; 2]; 7] =
    [[-2641.5, 4424.0], [-2476.5, 4313.0], [-2833.0, 4537.0], [-3436.0, 4749.0], [-4367.0, 4563.0], [-877.0, 8354.0], [1747.0, 8097.0]];

/// Деревянная кормушка на столбе: сруб, двускатная крыша, круглые окошки.
fn build_bird_feeder(builder: &mut MeshBuilder, [x, y]: [f64; 2]) {
    const WOOD: Rgb = [150.0, 104.0, 62.0];
    const LIGHT_WOOD: Rgb = [164.0, 116.0, 72.0];
    const DARK_WOOD: Rgb = [92.0, 64.0, 40.0];
    const HOLE: Rgb = [28.0, 22.0, 18.0];
    builder
        .at(x, y, (x * 7.0 + y * 3.0) % 360.0)
        .block(0.0, -0.2, 0.0, 0.1, 1.75, 0.1, PLASTER, DARK_WOOD)
        .block(0.0, 1.5, 0.0, 0.62, 0.04, 0.46, PLASTER, WOOD);
    for log in 0..5 {
        let y = 1.58 + f64::from(log) * 0.07;
        let color = if log % 2 == 1 { WOOD } else { LIGHT_WOOD };
        for side in [1.0, -1.0] {
            builder.bar([-0.26, y, side * 0.16], [0.26, y, side * 0.16], 0.075, PLASTER, color);
            builder.bar([side * 0.2, y, -0.2], [side * 0.2, y, 0.2], 0.075, PLASTER, WOOD);
        }
    }
    for side in [1.0, -1.0] {
        let slope =
            |eave: f64, ridge: f64| [[side * 0.36, eave, 0.27], [side * 0.36, eave, -0.27], [0.0, ridge, -0.27], [0.0, ridge, 0.27]];
        let gable = [[-0.22, 1.88], [0.22, 1.88], [0.0, 2.08], [0.0, 2.08]].map(|[x, y]| [x, y, side * 0.2]);
        builder
            .face(slope(1.86, 2.12), [side, 1.0, 0.0], PLASTER, DARK_WOOD)
            .face(slope(1.84, 2.1), [-side, -1.0, 0.0], PLASTER, WOOD)
            .face(gable, [0.0, 0.0, side], PLASTER, WOOD);
    }
    for face in [1.0, -1.0] {
        for i in 0..8 {
            let start = (f64::from(i) * PI) / 4.0;
            let end = start + PI / 4.0;
            let rim = |angle: f64| [cos(angle) * 0.085, 1.72 + sin(angle) * 0.085];
            let [center, from, to] = [[0.0, 1.72], rim(start), rim(end)]
                .map(|[x, y]| builder.add_vertex([x, y, face * 0.202], [0.0, 0.0, face], PLASTER, HOLE, [x, y]));
            builder.add_indices(&if face > 0.0 { [center, from, to] } else { [center, to, from] });
        }
    }
}

pub fn details() -> Vec<LocalDetail> {
    let visible_from = [110.0, 200.0, 280.0];
    let mut details = vec![
        LocalDetail { x: -2553.0, y: 4487.0, radius: 32.0, visible_from, build: build_palace },
        LocalDetail { x: -4422.0, y: 4569.0, radius: 16.0, visible_from, build: build_spit },
    ];
    let feeder = |[x, y]: [f64; 2]| LocalDetail { x, y, radius: 1.0, visible_from: [30.0, 45.0, 60.0], build: build_bird_feeder };
    details.extend(BIRD_FEEDERS.map(feeder));
    details
}

pub fn clearings() -> Vec<Clearing> {
    let mut clearings = vec![
        Clearing::new(-2553.0, 4487.0, 27.0),
        Clearing::new(-2575.0, 4487.0, 20.0),
        Clearing::new(-2575.0, 4510.0, 9.0),
        Clearing::new(-2575.0, 4466.0, 9.0),
        Clearing::new(-2790.0, 4505.0, 42.0),
        Clearing::new(-2742.0, 4516.0, 58.0),
        Clearing::new(-2690.0, 4516.0, 54.0),
        Clearing::new(-2636.0, 4492.0, 42.0),
        Clearing::new(-2606.0, 4486.0, 26.0),
        Clearing::new(-2510.0, 4487.0, 24.0),
        Clearing::new(-2476.0, 4489.0, 28.0),
        Clearing::new(-2440.0, 4492.0, 28.0),
        Clearing { wire_radius: Some(15.0), ..Clearing::new(-4422.0, 4568.0, 15.0) },
        Clearing::new(-4413.0, 4582.0, 8.0),
    ];
    clearings.extend(BIRD_FEEDERS.map(|[x, y]| Clearing::new(x, y, 0.7)));
    clearings
}

/// Мощёная площадка на Стрелке.
pub fn spit_paved_area() -> Vec<[f64; 2]> {
    let rest = [
        [-4413.2, 4551.1],
        [-4403.4, 4557.8],
        [-4406.8, 4562.0],
        [-4410.9, 4569.1],
        [-4413.0, 4574.5],
        [-4414.7, 4581.1],
        [-4414.2, 4586.0],
    ];
    SPIT_PARAPET.into_iter().chain(rest).collect()
}
