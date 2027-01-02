use crate::landmarks::facade_kit::Facade;
use shared::geometry::{LatheOptions, MeshBuilder, Rgb, WallSlab, add_wall_slab};
use shared::js::{cos, round, sin};

pub const DARK_GLASS_COLOR: Rgb = [40.0, 46.0, 54.0];
pub const STUCCO_WHITE: Rgb = [236.0, 233.0, 222.0];
pub const BRONZE_DARK: Rgb = [46.0, 46.0, 42.0];
pub const GRANITE_RED: Rgb = [142.0, 116.0, 104.0];
pub const WROUGHT_IRON_COLOR: Rgb = [34.0, 36.0, 36.0];
pub fn add_railing_panel(mesh: &mut MeshBuilder, from_x: f64, to_x: f64, base_y: f64, z: f64, rail_height: f64, color: Rgb) {
    let vertex = |mesh: &mut MeshBuilder, x: f64, y: f64, facing: f64| {
        mesh.add_vertex_with_alpha([x, base_y + y, z], [0.0, 0.0, facing], 10.0, color, [x - from_x, y], round(rail_height * 20.0))
    };
    let corners = [
        vertex(mesh, from_x, 0.0, 1.0),
        vertex(mesh, to_x, 0.0, 1.0),
        vertex(mesh, to_x, rail_height, 1.0),
        vertex(mesh, from_x, rail_height, 1.0),
    ];
    mesh.add_quad(corners);
    let corners = [
        vertex(mesh, to_x, 0.0, -1.0),
        vertex(mesh, from_x, 0.0, -1.0),
        vertex(mesh, from_x, rail_height, -1.0),
        vertex(mesh, to_x, rail_height, -1.0),
    ];
    mesh.add_quad(corners);
}

/// Фонарный торшер с ярусами изогнутых рожков.
pub fn add_lamp_candelabrum(mesh: &mut MeshBuilder, x: f64, z: f64, post_height: f64, tiers: &[[f64; 4]], post_color: Rgb, scale: f64) {
    let add_lantern = |mesh: &mut MeshBuilder, lx: f64, ly: f64, lz: f64| {
        mesh.lathe(lx, ly, lz, &[[0.1 * scale, 0.0], [0.27 * scale, 0.62 * scale]], 19.0, [240.0, 226.0, 190.0], LatheOptions::segments(6))
            .lathe(
                lx,
                ly + 0.62 * scale,
                lz,
                &[
                    [0.36 * scale, 0.0],
                    [0.3 * scale, 0.12 * scale],
                    [0.12 * scale, 0.36 * scale],
                    [0.1 * scale, 0.5 * scale],
                    [0.01, 0.72 * scale],
                ],
                23.0,
                post_color,
                LatheOptions::segments(6),
            );
    };
    mesh.lathe(
        x,
        0.0,
        z,
        &[
            [0.62 * scale, 0.0],
            [0.62 * scale, 0.35],
            [0.42 * scale, 0.55],
            [0.3 * scale, 1.2],
            [0.36 * scale, 1.35],
            [0.2 * scale, 1.6],
            [0.15 * scale, post_height * 0.55],
            [0.24 * scale, post_height * 0.57],
            [0.13 * scale, post_height * 0.6],
            [0.1 * scale, post_height - 0.15],
            [0.2 * scale, post_height],
        ],
        23.0,
        post_color,
        LatheOptions::segments(8),
    );
    add_lantern(mesh, x, post_height, z);
    for &[arm_y, arm_reach, arm_count, start_angle] in tiers {
        for i in 0..arm_count as u32 {
            let angle = start_angle + (f64::from(i) * 6.2832) / arm_count;
            let cos_a = cos(angle);
            let sin_a = sin(angle);
            mesh.bar(
                [x, arm_y - 0.45 * scale, z],
                [x + cos_a * arm_reach * 0.6, arm_y - 0.5 * scale, z + sin_a * arm_reach * 0.6],
                0.07 * scale,
                23.0,
                post_color,
            )
            .bar(
                [x + cos_a * arm_reach * 0.6, arm_y - 0.5 * scale, z + sin_a * arm_reach * 0.6],
                [x + cos_a * arm_reach, arm_y, z + sin_a * arm_reach],
                0.06 * scale,
                23.0,
                post_color,
            );
            add_lantern(mesh, x + cos_a * arm_reach, arm_y, z + sin_a * arm_reach);
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn add_pilasters(
    mesh: &mut MeshBuilder,
    facade: &Facade,
    pilaster_width: f64,
    base_y: f64,
    pilaster_height: f64,
    wall_z: f64,
    color: Rgb,
    has_ends: bool,
) {
    let bay_offsets = &facade.bays;
    let add_at = |mesh: &mut MeshBuilder, offset: f64| {
        facade.go(mesh, offset);
        add_wall_slab(mesh, WallSlab::new(0.0, base_y, pilaster_width, pilaster_height, wall_z, wall_z + 0.22, color));
    };
    for i in 1..bay_offsets.len() {
        if bay_offsets[i] - bay_offsets[i - 1] < 6.0 {
            add_at(mesh, (bay_offsets[i] + bay_offsets[i - 1]) / 2.0);
        }
    }
    if has_ends {
        add_at(mesh, pilaster_width / 2.0 + 0.05);
        add_at(mesh, facade.total_length() - pilaster_width / 2.0 - 0.05);
    }
}

pub const IVORY_WHITE: Rgb = [224.0, 222.0, 212.0];
pub const SPIRE_GOLD: Rgb = [255.0, 190.0, 70.0];
pub const WINDOW_SLATE: Rgb = [44.0, 50.0, 58.0];
