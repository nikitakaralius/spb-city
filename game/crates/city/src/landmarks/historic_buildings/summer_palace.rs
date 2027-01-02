use crate::landmarks::facade_kit::{FacadeBelt, FacadeSpec, FloorRow, build_facade};
use shared::geometry::{Medallion, MeshBuilder, Rgb, SlabFaces, WallSlab, add_medallion, add_wall_slab};
use shared::js;

use super::kit::{DARK_GLASS, GILDING_COLOR};

const YELLOW_COLOR: Rgb = [226.0, 196.0, 128.0];

const CREAM_COLOR: Rgb = [232.0, 226.0, 208.0];

const TERRACOTTA: Rgb = [176.0, 96.0, 78.0];

/// Четыре фасада с барельефами и рустованными углами
fn add_facades(mesh: &mut MeshBuilder) {
    let corners = [[1117.0, 916.4], [1120.8, 900.8], [1145.8, 906.8], [1142.0, 922.6]];
    let wall_style = FacadeSpec {
        wall_height: 8.3,
        depth: 0.25,
        wall_color: YELLOW_COLOR,
        trim: CREAM_COLOR,
        back: 6.0,
        panes: Some([3.0, 4.0]),
        window_frame_width: 0.3,
        plinth: Some((0.6, [164.0, 150.0, 142.0])),
        floor_rows: &[FloorRow::new(1.3, 1.35, 2.0), FloorRow::new(5.2, 1.35, 2.1)],
        belts: &[FacadeBelt::new(7.6, 0.25, 0.2), FacadeBelt::new(7.9, 0.4, 0.55)],
        bay_width: 2.9,
        ..FacadeSpec::default()
    };
    for i in 0..4 {
        let wall = build_facade(mesh, &[corners[i], corners[(i + 1) % 4]], &wall_style);
        let bays = js::round((wall.total_length() - 1.0) / 2.9);
        for i in 0..bays as usize {
            wall.go(mesh, 0.5 + (i as f64 + 0.5) * (wall.total_length() - 1.0) / bays);
            add_wall_slab(mesh, WallSlab::new(0.0, 3.95, 1.8, 0.75, 0.25, 0.38, TERRACOTTA).showing(SlabFaces::SIDES | SlabFaces::TOP));
            add_medallion(mesh, [0.0, 4.3, 0.38], [0.5, 0.22], Medallion::Oval(CREAM_COLOR), 0.06, 8);
        }
        for quoin_x in [0.42, wall.total_length() - 0.42] {
            wall.go(mesh, quoin_x);
            for i in 0..7 {
                add_wall_slab(
                    mesh,
                    WallSlab::new(
                        0.0,
                        0.6 + i as f64,
                        if i % 2 != 0 { 0.55 } else { 0.85 },
                        0.9,
                        0.25,
                        0.36,
                        if i % 2 != 0 { YELLOW_COLOR } else { TERRACOTTA },
                    )
                    .showing(SlabFaces::SIDES | SlabFaces::TOP),
                );
            }
        }
    }
}

/// Вальмовая крыша с трубами и флюгером
fn add_roof(mesh: &mut MeshBuilder) {
    let center = [1131.4, 911.6];
    mesh.at(center[0], center[1], 13.5);
    let roof_grey = [96.0, 102.0, 108.0];
    let half_width = 13.5;
    let half_depth = 8.7;
    let eave_y = 8.3;
    let ridge_y = 13.6;
    let ridge_half = 6.0;
    let roof_vertex =
        |mesh: &mut MeshBuilder, [x, y, z]: [f64; 3], normal: [f64; 3]| mesh.add_vertex([x, y, z], normal, 3.0, roof_grey, [x + z, y]);
    let add_roof_slope = |mesh: &mut MeshBuilder, corners: [[f64; 3]; 4], normal: [f64; 3]| {
        let quad = corners.map(|point| roof_vertex(mesh, point, normal));
        mesh.add_quad(quad);
    };
    add_roof_slope(
        mesh,
        [[-half_width, eave_y, half_depth], [half_width, eave_y, half_depth], [ridge_half, ridge_y, 0.0], [-ridge_half, ridge_y, 0.0]],
        [0.0, 0.85, 0.5],
    );
    add_roof_slope(
        mesh,
        [[half_width, eave_y, -half_depth], [-half_width, eave_y, -half_depth], [-ridge_half, ridge_y, 0.0], [ridge_half, ridge_y, 0.0]],
        [0.0, 0.85, -0.5],
    );
    add_roof_slope(
        mesh,
        [[half_width, eave_y, half_depth], [half_width, eave_y, -half_depth], [ridge_half, ridge_y, 0.0], [ridge_half, ridge_y, 0.0]],
        [0.55, 0.8, 0.0],
    );
    add_roof_slope(
        mesh,
        [[-half_width, eave_y, -half_depth], [-half_width, eave_y, half_depth], [-ridge_half, ridge_y, 0.0], [-ridge_half, ridge_y, 0.0]],
        [-0.55, 0.8, 0.0],
    );
    mesh.block(0.0, 8.1, 0.0, 2.0 * half_width, 0.2, 2.0 * half_depth, 15.0, CREAM_COLOR);
    for side in [1.0, -1.0] {
        mesh.block(side * 3.4, 12.4, 0.0, 2.2, 2.4, 1.0, 15.0, CREAM_COLOR).block(side * 3.4, 14.8, 0.0, 2.5, 0.25, 1.3, 15.0, CREAM_COLOR);
    }
    mesh.block(0.0, 9.6, half_depth - 2.6, 1.5, 1.5, 1.6, 15.0, CREAM_COLOR)
        .block(0.0, 9.9, half_depth - 1.78, 0.8, 0.9, 0.06, 18.0, DARK_GLASS)
        .bar([0.0, 13.6, 0.0], [0.0, 17.0, 0.0], 0.06, 17.0, roof_grey)
        .block(0.5, 16.0, 0.0, 1.0, 0.5, 0.05, 11.0, GILDING_COLOR)
        .solid(0.0, 0.0, 25.6, 16.0);
}

/// Летний дворец Петра
pub fn add_summer_palace(mesh: &mut MeshBuilder) {
    add_facades(mesh);
    add_roof(mesh);
}
