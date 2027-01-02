use std::f64::consts::PI;

use shared::geometry::{LatheOptions, MeshBuilder, Rgb, WallSlab, add_wall_slab};
use shared::js::{cos, sin};
use shared::landmarks::elagin_palace::{Facade, PLINTH_STONE, PalaceWindow, ROTUNDA, WHITE_STONE, palace_columns, palace_windows};

const PALACE_WHITE: Rgb = [226.0, 226.0, 221.0];

const PALACE_GLASS: Rgb = [46.0, 52.0, 60.0];

/// Стекло слегка прозрачное, внутри у ротонды свои комнаты.
const GLASS_ALPHA: f64 = 191.0;

const PALACE_ROOF: Rgb = [196.0, 202.0, 204.0];

fn add_fanlight(mesh: &mut MeshBuilder, x: f64, y: f64, radius: f64, z: f64, color: Rgb, material: f64) {
    for i in (0..8).map(f64::from) {
        let from_angle = (i * PI) / 8.0;
        let to_angle = from_angle + PI / 8.0;
        let corners = [
            mesh.add_vertex([x, y, z], [0.0, 0.0, 1.0], material, color, [0.0, 0.0]),
            mesh.add_vertex([x + cos(from_angle) * radius, y + sin(from_angle) * radius, z], [0.0, 0.0, 1.0], material, color, [0.0, 0.0]),
            mesh.add_vertex([x + cos(to_angle) * radius, y + sin(to_angle) * radius, z], [0.0, 0.0, 1.0], material, color, [0.0, 0.0]),
        ];
        mesh.add_indices(&corners);
    }
}

#[allow(clippy::too_many_arguments)]
fn add_stucco_block(mesh: &mut MeshBuilder, x: f64, y: f64, z: f64, width: f64, height: f64, depth: f64, color: Rgb) {
    mesh.block(x, y, z, width, height, depth, 15.0, color);
}

/// Елагин дворец: корпус, купол ротонды, колонны и окна
pub fn add_elagin_palace(mesh: &mut MeshBuilder) {
    Facade::East.place(mesh);
    mesh.block(0.0, 0.0, -13.2, 49.6, 2.0, 30.0, 2.0, PLINTH_STONE);
    add_stucco_block(mesh, 0.0, 2.0, -13.8, 30.0, 10.0, 22.4, PALACE_WHITE);
    for side in [1.0, -1.0] {
        add_stucco_block(mesh, side * 19.0, 2.0, -13.45, 8.2, 10.0, 26.9, PALACE_WHITE);
        mesh.block(side * 19.0, 12.0, -13.45, 9.0, 0.45, 27.7, 15.0, WHITE_STONE).block(
            side * 19.0,
            12.4,
            -13.45,
            8.4,
            0.3,
            27.0,
            17.0,
            PALACE_ROOF,
        );
    }
    mesh.block(0.0, 12.0, -13.8, 30.0, 0.45, 24.2, 15.0, WHITE_STONE).block(0.0, 12.4, -13.8, 30.0, 0.25, 23.4, 17.0, PALACE_ROOF);
    add_stucco_block(mesh, 0.0, 12.6, -13.5, 24.6, 4.0, 19.0, PALACE_WHITE);
    mesh.block(0.0, 16.5, -13.5, 25.6, 0.4, 20.0, 15.0, WHITE_STONE).block(0.0, 16.9, -13.5, 24.6, 0.12, 19.0, 17.0, PALACE_ROOF);
    for side in [1.0, -1.0] {
        mesh.block(side * 4.4, 16.9, -19.0, 1.5, 1.7, 1.5, 15.0, WHITE_STONE);
    }
    mesh.lathe(
        ROTUNDA[0],
        2.0,
        ROTUNDA[1],
        &[
            [5.9, 0.0],
            [5.9, 8.5],
            [7.05, 8.5],
            [7.05, 9.6],
            [7.5, 9.95],
            [7.5, 10.25],
            [6.2, 10.4],
            [6.2, 14.2],
            [6.9, 14.55],
            [6.9, 14.9],
            [5.8, 15.0],
            [5.8, 16.1],
            [6.15, 16.3],
            [6.15, 16.6],
        ],
        15.0,
        WHITE_STONE,
        LatheOptions::segments(40),
    )
    .dome(ROTUNDA[0], 18.6, ROTUNDA[1], 6.05, 3.1, 3.0, [214.0, 218.0, 220.0], LatheOptions::segments(40))
    .lathe(
        ROTUNDA[0],
        21.6,
        ROTUNDA[1],
        &[[0.5, 0.0], [0.4, 0.4], [0.05, 0.5], [0.04, 2.6], [0.0, 2.7]],
        23.0,
        [120.0, 122.0, 120.0],
        LatheOptions::segments(6),
    )
    .lathe(ROTUNDA[0], 0.0, ROTUNDA[1], &[[9.1, 0.0], [9.1, 2.0], [0.0, 2.01]], 2.0, PLINTH_STONE, LatheOptions::segments(40));
    for facade in [Facade::East, Facade::West] {
        for side in [1.0, -1.0] {
            facade.place(mesh);
            mesh.block(side * 19.0, 10.4, 0.9, 9.4, 1.55, 1.9, 15.0, WHITE_STONE).pediment(
                side * 19.0,
                11.95,
                0.5,
                10.0,
                2.1,
                2.9,
                15.0,
                WHITE_STONE,
                0.0,
            );
        }
    }
    Facade::West.place(mesh);
    mesh.block(0.0, 10.4, 1.6, 19.4, 1.55, 3.6, 15.0, WHITE_STONE)
        .block(0.0, 11.95, 1.7, 20.0, 0.35, 4.0, 15.0, WHITE_STONE)
        .block(0.0, 12.3, 1.5, 19.0, 1.3, 3.0, 15.0, WHITE_STONE)
        .block(0.0, 0.0, 4.0, 20.0, 2.0, 8.4, 2.0, PLINTH_STONE);
    for column in palace_columns() {
        column.facade.place(mesh);
        mesh.block(column.x, 2.0, column.z, 0.5, 8.5, 0.5, 15.0, WHITE_STONE);
    }
    for PalaceWindow { facade, x, y, width, height, z, is_arched } in palace_windows() {
        facade.place(mesh);
        add_wall_slab(
            mesh,
            WallSlab::new(x, y - 0.18, width + 0.44, height + (if is_arched { 0.18 } else { 0.4 }), z - 0.1, z + 0.09, WHITE_STONE),
        );
        let left = x - width / 2.0;
        let right = x + width / 2.0;
        let glass = [[left, y], [right, y], [right, y + height], [left, y + height]]
            .map(|[x, y]| mesh.add_vertex_with_alpha([x, y, z + 0.11], [0.0, 0.0, 1.0], 18.0, PALACE_GLASS, [x, y], GLASS_ALPHA));
        mesh.add_quad(glass);
        if is_arched {
            add_fanlight(mesh, x, y + height, width / 2.0 + 0.24, z + 0.09, WHITE_STONE, 15.0);
            add_fanlight(mesh, x, y + height, width / 2.0, z + 0.11, PALACE_GLASS, 18.0);
        }
    }
    Facade::East.place(mesh);
    for i in (-3..4).map(f64::from) {
        let angle = i * 0.42;
        let add_curved_window = |mesh: &mut MeshBuilder, radius: f64, y: f64, width: f64, height: f64, color: Rgb, material: f64| {
            let curved_point = |mesh: &mut MeshBuilder, across: f64, point_y: f64| {
                let point_angle = angle + across / radius;
                mesh.add_vertex_with_alpha(
                    [ROTUNDA[0] + sin(point_angle) * radius, point_y, ROTUNDA[1] + cos(point_angle) * radius],
                    [sin(point_angle), 0.0, cos(point_angle)],
                    material,
                    color,
                    [across, point_y],
                    if material == 18.0 { GLASS_ALPHA } else { 255.0 },
                )
            };
            let quad = [
                curved_point(mesh, -width / 2.0, y),
                curved_point(mesh, width / 2.0, y),
                curved_point(mesh, width / 2.0, y + height),
                curved_point(mesh, -width / 2.0, y + height),
            ];
            mesh.add_quad(quad);
        };
        add_curved_window(mesh, 5.96, 2.05, 1.4, 4.0, PALACE_GLASS, 18.0);
        add_curved_window(mesh, 5.96, 8.4, 1.3, 1.8, PALACE_GLASS, 18.0);
        add_curved_window(mesh, 6.27, 13.2, 1.35, 2.4, PALACE_GLASS, 18.0);
    }
    mesh.solid(0.0, -13.2, 49.6, 30.0).round(ROTUNDA[0], ROTUNDA[1], 9.2);
    Facade::West.place(mesh);
    mesh.solid(0.0, 4.0, 20.0, 8.4);
}
