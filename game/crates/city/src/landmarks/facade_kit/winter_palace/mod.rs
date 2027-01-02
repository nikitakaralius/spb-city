//! Фасады Зимнего дворца: арки, колонны, окна, статуи на крыше.

mod columns_and_windows;
mod gates;
mod layout;
mod roof_line;
mod walls;

use shared::geometry::{LatheOptions, MeshBuilder, Rgb};
use shared::landmarks::statues::{RoofFigure, add_roof_figure};

use layout::FacadeLayout;

const WALL_GREEN: Rgb = [92.0, 143.0, 122.0];
const PLINTH_COLOR: Rgb = [206.0, 200.0, 188.0];
const WALL_DEPTH: f64 = 0.36;
const PEDESTAL_HEIGHT: f64 = 1.5;
const FIRST_FLOOR_TOP: f64 = 8.0;
const UPPER_COLUMN_BASE: f64 = 10.6;
const CORNICE_BASE: f64 = 19.9;
const ROOF_BASE: f64 = 22.1;
const IRON_MATERIAL: f64 = 23.0;

/// Ваза на парапете.
pub fn add_urn(builder: &mut MeshBuilder, x: f64, y: f64, z: f64, scale: f64, color: Rgb) {
    let profile = [
        [0.3 * scale, 0.0],
        [0.13 * scale, 0.3 * scale],
        [0.44 * scale, 0.75 * scale],
        [0.5 * scale, 1.1 * scale],
        [0.3 * scale, 1.3 * scale],
        [0.38 * scale, 1.5 * scale],
        [0.16 * scale, 1.72 * scale],
        [0.01, 2.0 * scale],
    ];
    builder.lathe(x, y, z, &profile, 15.0, color, LatheOptions::segments(7));
}

/// Статуя на парапете. Поза: чётная и нечётная повёрнуты в разные стороны, дальше с поднятой рукой и с копьём.
pub fn add_roof_statue(builder: &mut MeshBuilder, x: f64, y: f64, z: f64, height: f64, color: Rgb, pose: u32) {
    add_roof_figure(builder, [x, y, z], height, 15.0, color, RoofFigure { variant: pose, ..RoofFigure::default() });
}

/// Не пускает игрока за колонны.
fn add_colliders(builder: &mut MeshBuilder, facade: &FacadeLayout) {
    let (Some(first), Some(last)) = (facade.columns.first(), facade.columns.last()) else { return };
    let spans =
        if facade.is_main_front { vec![(-facade.half_length, -12.6), (-7.0, facade.half_length)] } else { vec![(first - 0.6, last + 0.6)] };
    for (from, to) in spans {
        let (start, end) = (builder.to_scene(from, 1.5), builder.to_scene(to, 1.5));
        builder.solids.push([start[0], -start[1], end[0], -end[1]]);
    }
}

/// Все фасады Зимнего. `edges` это стены по кругу: x, y, x, y.
pub fn build_winter_palace_facades(builder: &mut MeshBuilder, edges: &[[f64; 4]]) {
    let mut figures = 0;
    for index in 0..edges.len() {
        let Some(facade) = FacadeLayout::new(edges, index) else { continue };
        builder.at(facade.middle[0], facade.middle[1], facade.degrees);
        walls::add_walls(builder, &facade);
        gates::add_gates(builder, &facade);
        walls::add_cornices(builder, &facade);
        columns_and_windows::add_columns(builder, &facade);
        columns_and_windows::add_windows(builder, &facade);
        if facade.is_main_front {
            columns_and_windows::add_gate_windows(builder);
        }
        roof_line::add_small_pediments(builder, &facade);
        if facade.is_main_front {
            roof_line::add_clock_pediment(builder);
        }
        figures = roof_line::add_parapet(builder, &facade, figures);
        add_colliders(builder, &facade);
    }
}
