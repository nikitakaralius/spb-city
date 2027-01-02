use std::f64::consts::PI;

use shared::geometry::{LatheOptions, MeshBuilder, Rgb};

const CHURCH_RED: Rgb = [176.0, 84.0, 66.0];

const CHURCH_WHITE: Rgb = [234.0, 230.0, 222.0];

const SPIRE_SILVER: Rgb = [206.0, 210.0, 214.0];

/// Стены, крыши и колокольня
fn add_body(mesh: &mut MeshBuilder) {
    let church_roof = [92.0, 122.0, 108.0];
    let add_church_block = |mesh: &mut MeshBuilder, x: f64, z: f64, width: f64, depth: f64, height: f64| {
        mesh.block(x, 0.0, z, width + 0.3, 1.0, depth + 0.3, 2.0, [104.0, 106.0, 108.0])
            .block(x, 1.0, z, width, height - 1.0, depth, 22.0, CHURCH_RED)
            .block(x, height, z, width + 0.7, 0.45, depth + 0.7, 15.0, CHURCH_WHITE)
            .solid(x, z, width, depth);
    };
    add_church_block(mesh, 2.15, -0.3, 6.7, 18.4, 6.0);
    add_church_block(mesh, 0.7, -0.7, 15.4, 9.2, 6.0);
    mesh.beam([2.15, 6.45, -0.3], [2.15, 8.6, -0.3], [3.6, 9.4], [0.6, 5.0], 3.0, church_roof).beam(
        [0.7, 6.45, -0.7],
        [0.7, 8.6, -0.7],
        [7.9, 4.9],
        [4.0, 0.6],
        3.0,
        church_roof,
    );
    add_church_block(mesh, -8.8, -1.5, 3.4, 3.4, 11.6);
    mesh.beam([-8.8, 12.0, -1.5], [-8.8, 18.6, -1.5], [1.75, 1.75], [0.06, 0.06], 17.0, SPIRE_SILVER).cross(-8.8, 18.5, -1.5, 0.8);
    for side in [1.0, -1.0] {
        mesh.block(-8.8, 8.0, -1.5 + side * 1.72, 1.3, 2.6, 0.08, 18.0, [40.0, 40.0, 44.0]).block(
            -8.8 + side * 1.72,
            8.0,
            -1.5,
            0.08,
            2.6,
            1.3,
            18.0,
            [40.0, 40.0, 44.0],
        );
    }
}

/// Восьмигранный барабан с шатром
fn add_spire(mesh: &mut MeshBuilder) {
    mesh.lathe(
        2.15,
        8.0,
        -0.5,
        &[[2.1, 0.0], [2.1, 3.2], [2.5, 3.3], [2.5, 3.6]],
        22.0,
        CHURCH_RED,
        LatheOptions { flat: true, ..LatheOptions::segments(8) },
    )
    .lathe(2.15, 11.6, -0.5, &[[2.5, 0.0], [0.06, 7.4]], 17.0, SPIRE_SILVER, LatheOptions { flat: true, ..LatheOptions::segments(8) })
    .cross(2.15, 18.9, -0.5, 0.9);
    for i in (0..8).map(f64::from) {
        let angle = ((i + 0.5) * PI) / 4.0;
        mesh.lathe(
            2.15,
            8.7,
            -0.5,
            &[[2.02, 0.0], [2.02, 2.0]],
            18.0,
            [44.0, 48.0, 56.0],
            LatheOptions { start_angle: angle - 0.17, arc: Some(0.34), ..LatheOptions::segments(1) },
        );
    }
}

/// Стрельчатое окно с белой каймой
fn add_lancet_window(mesh: &mut MeshBuilder, x: f64, z: f64, normal_x: f64, normal_z: f64) {
    for (half_width, height, offset, material, color) in [(0.75, 3.2, 0.06, 15.0, CHURCH_WHITE), (0.5, 3.0, 0.1, 18.0, [44.0, 48.0, 56.0])]
    {
        let window_vertex = |mesh: &mut MeshBuilder, u: f64, y: f64| {
            mesh.add_vertex(
                [x + normal_z * u + normal_x * offset, y, z - normal_x * u + normal_z * offset],
                [normal_x, 0.0, normal_z],
                material,
                color,
                [u, y],
            )
        };
        let rise = if material == 18.0 { 0.12 } else { 0.0 };
        let bottom_left = window_vertex(mesh, -half_width, 1.7 + rise);
        let bottom_right = window_vertex(mesh, half_width, 1.7 + rise);
        let top_right = window_vertex(mesh, half_width, 1.7 + height * 0.66);
        let apex = window_vertex(mesh, 0.0, 1.7 + height);
        let top_left = window_vertex(mesh, -half_width, 1.7 + height * 0.66);
        mesh.add_indices(&[bottom_left, bottom_right, top_right, bottom_left, top_right, apex, bottom_left, apex, top_left]);
    }
}

/// Кирпичная церковь Иоанна Предтечи на Каменном острове
pub fn add_kamenny_island_church(mesh: &mut MeshBuilder) {
    mesh.at(-855.0, 4663.0, -26.6);
    add_body(mesh);
    add_spire(mesh);
    for side in [1.0, -1.0] {
        for x in [0.2, 4.1] {
            add_lancet_window(mesh, x, -0.3 + side * 9.2, 0.0, side);
        }
        for x in [-4.8, -2.7, 7.0] {
            add_lancet_window(mesh, x, -0.7 + side * 4.6, 0.0, side);
        }
        for z in [-3.2, -0.7, 1.8] {
            if side > 0.0 {
                add_lancet_window(mesh, 8.4, z, 1.0, 0.0);
            }
        }
        for x in [-7.2, 6.6] {
            add_lancet_window(mesh, 2.15 + side * 3.35, x, side, 0.0);
        }
    }
    add_lancet_window(mesh, -10.5, -1.5, -1.0, 0.0);
}
