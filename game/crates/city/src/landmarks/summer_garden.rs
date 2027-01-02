//! Летний сад: изгороди, фонтаны, статуи, скамейки и запреты для деревьев.

use shared::city::hash01;
use shared::geometry::{LatheOptions, MeshBuilder, Rgb, TubeOptions};
use shared::js::{atan2, cos, max, or, round, sin};
use shared::landmarks::statues::{ArmPose, BustOptions, FigureOptions, add_bust, add_statue};
use shared::math::length2;
use shared::places::summer_garden::{FOUNTAINS, decode_delta_paths, trellises};
use std::f64::consts::PI;
use std::sync::LazyLock;

type Path = Vec<[f64; 2]>;

#[derive(serde::Deserialize)]
struct LayoutData {
    outline: Path,
    hedge_beds: Vec<i32>,
    statues: Path,
    busts: Path,
    benches: Path,
}

struct Layout {
    outline: Path,
    /// Боскеты за изгородями, замкнутые.
    hedge_beds: Vec<Path>,
    statues: Path,
    busts: Path,
    benches: Path,
}

fn layout() -> &'static Layout {
    static LAYOUT: LazyLock<Layout> = LazyLock::new(|| {
        let data: LayoutData =
            serde_json::from_str(include_str!("../../data/summer-garden-layout.json")).expect("таблица собрана скриптом");
        Layout {
            outline: data.outline,
            hedge_beds: decode_delta_paths(&data.hedge_beds),
            statues: data.statues,
            busts: data.busts,
            benches: data.benches,
        }
    });
    &LAYOUT
}

/// Границы сада: слева, снизу, справа, сверху.
const BOUNDS: [f64; 4] = [925.0, 325.0, 1230.0, 960.0];

fn is_inside(polygon: &[[f64; 2]], x: f64, y: f64) -> bool {
    let mut is_inside = false;
    let mut previous = polygon[polygon.len() - 1];
    for &point in polygon {
        if (point[1] > y) != (previous[1] > y) && x < ((previous[0] - point[0]) * (y - point[1])) / (previous[1] - point[1]) + point[0] {
            is_inside = !is_inside;
        }
        previous = point;
    }
    is_inside
}

fn is_closed(path: &[[f64; 2]]) -> bool {
    let (first, last) = (path[0], path[path.len() - 1]);
    length2(first[0] - last[0], first[1] - last[1]) < 1.0
}

pub fn is_in_summer_garden(x: f64, y: f64) -> bool {
    x > BOUNDS[0] && x < BOUNDS[2] && y > BOUNDS[1] && y < BOUNDS[3] && is_inside(&layout().outline, x, y)
}

/// Квадрат с углом в точке задевает границы сада.
pub fn overlaps_summer_garden(x: f64, y: f64, size: f64) -> bool {
    x < BOUNDS[2] && x + size > BOUNDS[0] && y < BOUNDS[3] && y + size > BOUNDS[1]
}

/// Сдвигает случайное число дерева, чтобы в саду не росли деревья неподходящего вида.
pub fn avoid_tree_variant(mut seed: f64) -> f64 {
    for _ in 0..9 {
        if (seed * 13.7) % 1.0 < 0.8 {
            break;
        }
        seed = (seed + 0.0173) % 1.0;
    }
    seed
}

/// Чем залить маску земли: цвет и контуры, по порядку.
pub fn garden_mask_layers() -> [(Rgb, Vec<&'static [[f64; 2]]>); 3] {
    let garden = layout();
    [
        ([0.0, 0.0, 255.0], vec![&garden.outline]),
        ([255.0, 0.0, 0.0], garden.hedge_beds.iter().map(Vec::as_slice).collect()),
        ([255.0, 0.0, 0.0], trellises().iter().filter(|path| is_closed(path)).map(Vec::as_slice).collect()),
    ]
}

pub fn is_near_hedge_or_fountain(x: f64, y: f64, clearance: f64) -> bool {
    trellises().iter().flat_map(|path| path.windows(2)).any(|edge| {
        let (from, to) = (edge[0], edge[1]);
        let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
        let t = (((x - from[0]) * dx + (y - from[1]) * dy) / or(dx * dx + dy * dy, 1.0)).clamp(0.0, 1.0);
        length2(from[0] + dx * t - x, from[1] + dy * t - y) < clearance
    }) || FOUNTAINS.iter().any(|fountain| length2(fountain[0] - x, fountain[1] - y) < fountain[2] + 3.0)
}

/// Коробка стриженой изгороди. Место отсчитано от угла плитки.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HedgeBox {
    pub x: f64,
    pub y: f64,
    pub base_y: f64,
    pub angle: f64,
    pub half_length: f64,
    pub half_width: f64,
    pub height: f64,
    pub color: Rgb,
    pub material: f64,
}

/// Изгороди плитки по порядку. В сетку их кладёт сборщик плитки.
pub fn garden_hedges([origin_x, origin_y]: [f64; 2], tile_size: f64) -> Vec<HedgeBox> {
    let mut boxes = vec![];
    for edge in trellises().iter().flat_map(|path| path.windows(2)) {
        let (from, to) = (edge[0], edge[1]);
        let middle = [(from[0] + to[0]) / 2.0, (from[1] + to[1]) / 2.0];
        let length = length2(to[0] - from[0], to[1] - from[1]);
        let is_outside =
            middle[0] < origin_x || middle[1] < origin_y || middle[0] >= origin_x + tile_size || middle[1] >= origin_y + tile_size;
        if length < 0.3 || is_outside {
            continue;
        }
        let angle = atan2(to[1] - from[1], to[0] - from[0]);
        let pieces = max(1.0, round(length / 7.0));
        let height = if middle[1] > 640.0 { 2.25 } else { 1.05 };
        for k in (0..pieces as u32).map(f64::from) {
            let t = (k + 0.5) / pieces;
            let noise = hash01(middle[0] + k * 3.0, middle[1]);
            boxes.push(HedgeBox {
                x: from[0] + (to[0] - from[0]) * t - origin_x,
                y: from[1] + (to[1] - from[1]) * t - origin_y,
                base_y: 0.05,
                angle,
                half_length: length / pieces / 2.0 + 0.18,
                half_width: 0.34,
                height: height + noise * 0.05,
                color: [42.0 + noise * 9.0, 60.0 + noise * 10.0, 24.0 + noise * 5.0],
                material: 32.0,
            });
        }
    }
    boxes
}

/// Поворот спиной к ближним изгородям, в радианах. Если их нет, случайный.
fn facing_from_hedges(x: f64, y: f64) -> f64 {
    let (mut away_x, mut away_y) = (0.0, 0.0);
    for i in (0..12).map(f64::from) {
        let (cos_a, sin_a) = (cos(i * 0.5236), sin(i * 0.5236));
        for distance in [2.0, 4.0] {
            let (px, py) = (x + cos_a * distance, y + sin_a * distance);
            let is_bed = layout().hedge_beds.iter().any(|bed| is_inside(bed, px, py))
                || trellises().iter().any(|path| is_closed(path) && is_inside(path, px, py));
            if is_bed {
                away_x -= cos_a;
                away_y -= sin_a;
            }
        }
    }
    if length2(away_x, away_y) > 0.5 { atan2(away_x, -away_y) } else { hash01(x, y) * 6.28 }
}

/// Скамейка сада: место, поворот в радианах и случайное число.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GardenBench {
    pub x: f64,
    pub y: f64,
    pub turn: f64,
    pub noise: f64,
}

pub fn garden_benches(is_allowed: impl Fn(f64, f64) -> bool) -> Vec<GardenBench> {
    let allowed = layout().benches.iter().filter(|[x, y]| is_allowed(*x, *y));
    allowed.map(|&[x, y]| GardenBench { x, y, turn: facing_from_hedges(x, y), noise: hash01(x, y) }).collect()
}

/// Чаши фонтанов Летнего сада.
pub fn build_garden_fountains(builder: &mut MeshBuilder) {
    const STONE_COLOR: Rgb = [168.0, 160.0, 150.0];
    for (index, [x, y, radius]) in FOUNTAINS.into_iter().enumerate() {
        builder
            .at(x, y, 0.0)
            .lathe(
                0.0,
                0.0,
                0.0,
                &[[radius + 0.45, 0.0], [radius + 0.45, 0.5], [radius + 0.3, 0.62], [radius + 0.05, 0.62], [radius - 0.05, 0.3]],
                16.0,
                STONE_COLOR,
                LatheOptions::segments(24),
            )
            .lathe(0.0, 0.42, 0.0, &[[radius - 0.02, 0.0], [0.01, 0.02]], 18.0, [96.0, 122.0, 134.0], LatheOptions::segments(24));
        if index == 4 {
            for [tier_radius, tier_y] in [[1.9, 1.1], [1.3, 1.9], [0.75, 2.6], [0.3, 3.2]] {
                builder
                    .lathe(
                        0.0,
                        tier_y,
                        0.0,
                        &[[0.05, -0.12], [tier_radius * 0.7, -0.1], [tier_radius, 0.0], [0.05, 0.05]],
                        16.0,
                        STONE_COLOR,
                        LatheOptions::segments(18),
                    )
                    .lathe(0.0, tier_y - 0.75, 0.0, &[[0.16, 0.0], [0.12, 0.75]], 16.0, STONE_COLOR, LatheOptions::segments(10));
            }
        } else {
            builder.lathe(
                0.0,
                0.3,
                0.0,
                &[[0.7, 0.0], [0.45, 0.35], [0.3, 0.8], [1.0, 1.05], [1.05, 1.15], [0.05, 1.15]],
                16.0,
                STONE_COLOR,
                LatheOptions::segments(18),
            );
        }
        builder.solid(0.0, 0.0, radius * 2.0, radius * 2.0);
    }
}

const MARBLE_COLOR: Rgb = [204.0, 197.0, 182.0];
const PEDESTAL_COLOR: Rgb = [150.0, 142.0, 130.0];
/// Мраморные статуи и бюсты Летнего сада.
pub fn build_garden_sculptures(builder: &mut MeshBuilder) {
    for &[x, y] in &layout().statues {
        add_garden_statue(builder, x, y, hash01(x, y), facing_from_hedges(x, y) * 57.29578);
    }
    for &[x, y] in &layout().busts {
        add_garden_bust(builder, x, y, hash01(x, y), facing_from_hedges(x, y) * 57.29578);
    }
}

fn add_garden_statue(builder: &mut MeshBuilder, x: f64, y: f64, noise: f64, yaw: f64) {
    builder
        .at(x, y, yaw)
        .block(0.0, 0.1, 0.0, 1.2, 0.16, 1.2, 2.0, PEDESTAL_COLOR)
        .block(0.0, 0.26, 0.0, 0.98, 0.12, 0.98, 15.0, MARBLE_COLOR)
        .block(0.0, 0.38, 0.0, 0.84, 1.0, 0.84, 15.0, MARBLE_COLOR)
        .block(0.0, 1.38, 0.0, 0.95, 0.07, 0.95, 15.0, MARBLE_COLOR)
        .block(0.0, 1.45, 0.0, 1.06, 0.09, 1.06, 15.0, MARBLE_COLOR);
    let figure_index = ((noise * 997.0) % 6.0) as usize;
    let figure_scale = 1.12 + noise * 0.08;
    let turn = PI / 2.0 + (noise - 0.5) * 0.5;
    let pose = ([
        FigureOptions { has_robe: true, right_arm: ArmPose::Forward, ..FigureOptions::default() },
        FigureOptions { is_nude: Some(true), has_loincloth: true, has_cloak: true, left_arm: ArmPose::Forward, ..FigureOptions::default() },
        FigureOptions { has_robe: true, left_arm: ArmPose::Up, ..FigureOptions::default() },
        FigureOptions { has_robe: true, has_beard: true, right_arm: ArmPose::Forward, ..FigureOptions::default() },
        FigureOptions { is_nude: Some(true), has_loincloth: true, right_arm: ArmPose::Up, has_beard: true, ..FigureOptions::default() },
        FigureOptions { has_robe: true, has_wreath: true, ..FigureOptions::default() },
    ])[figure_index];
    add_statue(builder, [0.0, 1.54, 0.0], figure_scale, turn, 34.0, MARBLE_COLOR, pose);
    if pose.is_nude == Some(true) {
        builder.tube(
            &[[-0.2, 1.5, -0.22, 0.16], [-0.18, 1.9, -0.24, 0.12], [-0.14, 2.3, -0.2, 0.1], [-0.12, 2.5, -0.18, 0.05]],
            34.0,
            MARBLE_COLOR,
            TubeOptions { segments: Some(7), steps: Some(1), u_repeats: Some(3.0), ..TubeOptions::default() },
        );
    } else if figure_index == 3 {
        builder.lathe(
            0.42,
            1.54,
            -0.05,
            &[[0.07, 0.0], [0.05, 0.05], [0.15, 0.25], [0.17, 0.42], [0.08, 0.55], [0.11, 0.62], [0.02, 0.63]],
            15.0,
            MARBLE_COLOR,
            LatheOptions::segments(9),
        );
    }
}

fn add_garden_bust(builder: &mut MeshBuilder, x: f64, y: f64, noise: f64, yaw: f64) {
    builder
        .at(x, y, yaw)
        .block(0.0, 0.1, 0.0, 0.62, 0.14, 0.62, 2.0, PEDESTAL_COLOR)
        .block(0.0, 0.24, 0.0, 0.4, 1.12, 0.36, 15.0, MARBLE_COLOR)
        .block(0.0, 1.36, 0.0, 0.5, 0.08, 0.44, 15.0, MARBLE_COLOR);
    add_bust(
        builder,
        [0.0, 1.44, 0.0],
        1.12,
        PI / 2.0 + (noise - 0.5) * 0.5,
        34.0,
        MARBLE_COLOR,
        BustOptions { has_beard: noise < 0.35, has_wreath: noise > 0.25 && noise < 0.6 },
    );
}
