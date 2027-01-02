use std::f64::consts::PI;

use crate::landmarks::city_landmarks::colors::PLASTER_WHITE;
use shared::geometry::{ArchOptions, LatheOptions, MeshBuilder};
use shared::js::{cos, max, pow, sin};

/// Балтийский вокзал
pub fn add_baltiysky_station(mesh: &mut MeshBuilder) {
    mesh.at(-946.85, -3524.8, 177.2);
    let station_cream = [232.0, 214.0, 166.0];
    let station_roof = [96.0, 108.0, 104.0];
    let station_glass = [52.0, 60.0, 70.0];
    for tower_x in [21.4, -21.4] {
        mesh.block(tower_x, 8.6, -13.0, 13.4, 6.4, 27.0, 15.0, station_cream)
            .block(tower_x, 8.2, -13.0, 14.0, 0.6, 27.6, 15.0, PLASTER_WHITE)
            .block(tower_x, 15.0, -13.0, 14.4, 0.9, 28.0, 15.0, PLASTER_WHITE)
            .lathe(
                tower_x,
                15.9,
                -13.0,
                &[[1.0, 0.0], [0.62, 3.0]],
                3.0,
                station_roof,
                LatheOptions { scale_x: 9.6, scale_z: 18.8, start_angle: PI / 4.0, flat: true, ..LatheOptions::segments(4) },
            )
            .block(tower_x, 18.8, -13.0, 8.4, 0.15, 16.4, 3.0, station_roof);
        for offset in [-4.0, 0.0, 4.0] {
            mesh.block(tower_x + offset, 10.0, 0.6, 1.7, 3.8, 0.2, 18.0, station_glass)
                .block(tower_x + offset, 9.6, 0.7, 2.3, 0.3, 0.3, 15.0, PLASTER_WHITE)
                .block(tower_x + offset, 14.0, 0.7, 2.3, 0.35, 0.3, 15.0, PLASTER_WHITE);
        }
        for i in (0..5).map(f64::from) {
            mesh.block(tower_x + 6.8, 10.0, -23.0 + i * 5.0, 0.2, 3.8, 1.6, 18.0, station_glass).block(
                tower_x - 6.8,
                10.0,
                -23.0 + i * 5.0,
                0.2,
                3.8,
                1.6,
                18.0,
                station_glass,
            );
        }
    }
    mesh.arch(0.0, 0.0, -1.2, [29.6, 18.4, 2.6], [24.0, 16.0], 15.0, station_cream, ArchOptions::default())
        .block(0.0, 18.4, -1.2, 30.4, 0.7, 3.4, 15.0, PLASTER_WHITE)
        .block(0.0, 19.1, -1.2, 20.0, 1.7, 2.4, 15.0, station_cream)
        .block(0.0, 20.8, -1.2, 21.0, 0.6, 3.2, 15.0, PLASTER_WHITE)
        .block(0.0, 21.4, -1.2, 9.0, 1.4, 2.2, 15.0, station_cream)
        .block(0.0, 22.8, -1.2, 9.8, 0.5, 3.0, 15.0, PLASTER_WHITE);
    for side in [1.0, -1.0] {
        mesh.block(side * 13.4, 0.0, 0.3, 2.2, 18.4, 0.7, 15.0, PLASTER_WHITE);
    }
    for i in (0..24).map(f64::from) {
        let x = -11.5 + i;
        let vault_height = 4.0 + max(0.0, 144.0 - x * x).sqrt();
        mesh.block(x, 0.0, -1.7, 1.02, vault_height - 0.05, 0.12, 18.0, [74.0, 92.0, 108.0]);
    }
    for i in (1..12).map(f64::from) {
        let angle = (i / 12.0) * PI;
        mesh.bar(
            [cos(angle) * 3.4, 4.0 + sin(angle) * 3.4, -1.45],
            [cos(angle) * 12.0, 4.0 + sin(angle) * 12.0, -1.45],
            0.11,
            15.0,
            PLASTER_WHITE,
        );
    }
    for radius in [3.4, 7.6, 11.9] {
        for i in (0..24).map(f64::from) {
            let angle = (i / 24.0) * PI;
            let next_angle = ((i + 1.0) / 24.0) * PI;
            mesh.bar(
                [cos(angle) * radius, 4.0 + sin(angle) * radius, -1.45],
                [cos(next_angle) * radius, 4.0 + sin(next_angle) * radius, -1.45],
                0.12,
                15.0,
                PLASTER_WHITE,
            );
        }
    }
    mesh.block(0.0, 3.8, -1.3, 24.0, 0.6, 0.5, 15.0, PLASTER_WHITE);
    for i in (-3..=3).map(f64::from) {
        mesh.block(i * 3.4, 0.0, -1.4, 0.35, 4.0, 0.4, 15.0, PLASTER_WHITE);
    }
    for i in (-4..=4).map(f64::from) {
        let half_chord = (1.0 - pow(i / 4.6, 2.0)).sqrt() * 1.5;
        mesh.block(0.0, 8.2 + i * 0.33, -1.25, half_chord * 2.0, 0.34, 0.14, 19.0, [240.0, 234.0, 214.0]);
    }
    for i in (0..20).map(f64::from) {
        let angle = (i / 20.0) * 6.2832;
        let next_angle = ((i + 1.0) / 20.0) * 6.2832;
        mesh.bar(
            [cos(angle) * 1.6, 8.35 + sin(angle) * 1.6, -1.12],
            [cos(next_angle) * 1.6, 8.35 + sin(next_angle) * 1.6, -1.12],
            0.13,
            23.0,
            [60.0, 58.0, 54.0],
        );
    }
    mesh.bar([0.0, 8.35, -1.1], [-0.6, 9.0, -1.1], 0.09, 17.0, [30.0, 30.0, 32.0]).bar(
        [0.0, 8.35, -1.1],
        [0.8, 9.2, -1.1],
        0.06,
        17.0,
        [30.0, 30.0, 32.0],
    );
    for i in 0..16 {
        let angle = (f64::from(i) / 16.0) * PI;
        let next_angle = ((f64::from(i) + 1.0) / 16.0) * PI;
        let from = [cos(angle) * 14.0, 8.6 + sin(angle) * 8.4];
        let to = [cos(next_angle) * 14.0, 8.6 + sin(next_angle) * 8.4];
        let mid_angle = (angle + next_angle) / 2.0;
        let vault_vertex = |mesh: &mut MeshBuilder, spot: [f64; 2], z: f64| {
            mesh.add_vertex(
                [spot[0], spot[1], z],
                [cos(mid_angle), sin(mid_angle), 0.0],
                if i > 3 && i < 12 { 18.0 } else { 3.0 },
                if i > 3 && i < 12 { [92.0, 112.0, 124.0] } else { station_roof },
                [if spot == from { 0.0 } else { 1.0 }, z],
            )
        };
        let quad =
            [vault_vertex(mesh, from, -2.4), vault_vertex(mesh, from, -26.0), vault_vertex(mesh, to, -26.0), vault_vertex(mesh, to, -2.4)];
        mesh.add_quad(quad);
        let quad =
            [vault_vertex(mesh, to, -2.4), vault_vertex(mesh, to, -26.0), vault_vertex(mesh, from, -26.0), vault_vertex(mesh, from, -2.4)];
        mesh.add_quad(quad);
    }
    for i in (0..6).map(f64::from) {
        for j in (0..16).map(f64::from) {
            let angle = (j / 16.0) * PI;
            let next_angle = ((j + 1.0) / 16.0) * PI;
            let z = -2.6 - i * 4.6;
            mesh.bar(
                [cos(angle) * 14.05, 8.6 + sin(angle) * 8.45, z],
                [cos(next_angle) * 14.05, 8.6 + sin(next_angle) * 8.45, z],
                0.13,
                15.0,
                PLASTER_WHITE,
            );
        }
    }
    mesh.solid(0.0, -1.2, 29.6, 2.6);
}
