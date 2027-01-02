use std::f64::consts::PI;

use crate::landmarks::align_to_edge;
use crate::landmarks::facade_kit::arch_outline;
use shared::geometry::{ArchOptions, MeshBuilder, Polygon, SlabFaces, WallSlab, add_flat_polygon, add_wall_slab};
use shared::js;

use super::kit::{DARK_GLASS, add_round_panel};

/// Арка Новой Голландии и кирпичные корпуса по бокам
pub fn add_new_holland_arch(mesh: &mut MeshBuilder) {
    let brick = [132.0, 82.0, 68.0];
    let stone = [128.0, 120.0, 112.0];
    let dark_brick = [104.0, 62.0, 52.0];
    mesh.at(-1403.2, -1190.6, -17.9);
    mesh.arch(
        0.0,
        -2.4,
        -2.0,
        [16.6, 24.8, 13.0],
        [8.4, 18.6],
        15.0,
        brick,
        ArchOptions { inner: Some([118.0, 68.0, 56.0]), ..ArchOptions::default() },
    );
    for [offset, side] in [[4.5, 1.0], [-8.5, -1.0]] {
        let heading = -17.9 + (if side > 0.0 { 0.0 } else { 180.0 });
        mesh.at(-1403.2, -1190.6, -17.9);
        let point = mesh.to_scene(0.0, offset);
        mesh.at(point[0], -point[1], heading);
        for i in 0..=14 {
            let angle = i as f64 / 15.0 * PI;
            let next_angle = (i as f64 + 1.0) / 15.0 * PI;
            let inner_radius = 4.25;
            let outer_radius = 5.05;
            let spring_y = 12.0;
            add_flat_polygon(
                mesh,
                Polygon::new(
                    &[
                        [js::cos(angle) * inner_radius, spring_y + js::sin(angle) * inner_radius],
                        [js::cos(angle) * outer_radius, spring_y + js::sin(angle) * outer_radius],
                        [js::cos(next_angle) * outer_radius, spring_y + js::sin(next_angle) * outer_radius],
                        [js::cos(next_angle) * inner_radius, spring_y + js::sin(next_angle) * inner_radius],
                    ],
                    0.12,
                    [170.0, 152.0, 118.0],
                ),
            );
        }
        add_wall_slab(mesh, WallSlab::new(0.0, 16.1, 0.9, 1.3, 0.0, 0.4, [170.0, 152.0, 118.0]));
        for side in [1.0, -1.0] {
            for x in [6.0, 10.2] {
                mesh.column(side * x, -0.2, 1.5, 0.95, 17.0, 16.0, stone);
            }
            add_wall_slab(mesh, WallSlab::new(side * 8.1, -2.6, 6.6, 2.4, -2.0, 2.8, [150.0, 140.0, 130.0]).of(2.0));
            if side != 0.0 {
                add_wall_slab(mesh, WallSlab::new(side * 9.4, -0.2, 8.8, 20.6, -4.6, 0.1, brick));
            }
            add_round_panel(mesh, [side * 8.1, 13.0, 0.14], 1.05, stone);
            add_round_panel(mesh, [side * 8.1, 13.0, 0.18], 0.8, dark_brick);
            add_flat_polygon(mesh, Polygon::new(&arch_outline(side * 8.1, 4.0, 1.7, 4.0, 0.85, 6), 0.14, dark_brick));
            add_wall_slab(mesh, WallSlab::new(side * 8.1, 9.4, 3.0, 0.35, 0.0, 0.4, stone));
            mesh.column(side * 4.9, -0.2, 0.6, 0.4, 11.4, 16.0, stone);
            add_wall_slab(mesh, WallSlab::new(side * 4.75, 11.2, 1.7, 0.7, -0.4, 1.3, stone).of(2.0));
            add_wall_slab(mesh, WallSlab::new(side * 8.1, 16.8, 6.9, 0.8, -1.5, 2.7, stone).of(2.0));
            add_wall_slab(mesh, WallSlab::new(side * 8.1, 17.6, 6.6, 2.4, -1.5, 2.5, brick));
            for x in [-2.4, 0.0, 2.4] {
                add_wall_slab(mesh, WallSlab::new(side * 8.1 + x, 17.6, 1.0, 2.4, 2.4, 2.62, stone));
            }
            add_wall_slab(mesh, WallSlab::new(side * 8.1, 20.0, 8.0, 0.8, -1.5, 3.4, stone).of(2.0));
            add_wall_slab(mesh, WallSlab::new(side * 8.1, 20.8, 6.8, 1.5, -1.5, 2.6, brick));
            add_wall_slab(mesh, WallSlab::new(side * 8.1, 22.3, 7.2, 0.4, -1.5, 2.9, stone).of(2.0));
        }
        if side > 0.0 {
            add_wall_slab(mesh, WallSlab::new(15.2, -0.2, 3.2, 20.6, -4.6, -0.05, brick));
        }
        add_wall_slab(mesh, WallSlab::new(0.0, 17.6, 9.6, 0.3, -0.5, 0.5, stone).of(2.0));
        for x in [-3.6, -1.2, 1.2, 3.6] {
            add_wall_slab(mesh, WallSlab::new(x, 17.9, 0.9, 2.1, 0.0, 0.3, stone));
        }
        add_wall_slab(mesh, WallSlab::new(0.0, 20.0, 9.6, 0.8, -0.5, 1.3, stone).of(2.0));
    }
    for [from, to] in [[[-1524.0, -1136.6], [-1415.4, -1187.4]], [[-1387.4, -1196.6], [-1264.8, -1215.4]]] {
        let wall_length = align_to_edge(mesh, from, to);
        let count = js::round(wall_length / 8.6);
        let bay_width = wall_length / count;
        add_wall_slab(mesh, WallSlab::new(0.0, 0.0, wall_length, 19.6, -0.1, 0.3, brick));
        add_wall_slab(mesh, WallSlab::new(0.0, 0.0, wall_length, 1.1, 0.2, 0.5, [150.0, 140.0, 130.0]).of(2.0));
        add_wall_slab(mesh, WallSlab::new(0.0, 18.6, wall_length, 0.5, 0.2, 0.7, dark_brick));
        add_wall_slab(mesh, WallSlab::new(0.0, 19.5, wall_length + 0.4, 0.6, -0.3, 1.0, brick));
        for i in 0..count as usize {
            let x = (i as f64 + 0.5 - count / 2.0) * bay_width;
            add_flat_polygon(mesh, Polygon::new(&arch_outline(x, 1.4, 6.0, 14.8, 3.0, 8), 0.34, dark_brick));
            add_flat_polygon(mesh, Polygon::new(&arch_outline(x, 1.4, 5.2, 14.4, 2.6, 8), 0.38, DARK_GLASS).of(18.0).tiled([5.0, 12.0]));
            for y in [5.4, 10.2] {
                add_wall_slab(mesh, WallSlab::new(x, y, 5.2, 0.9, 0.36, 0.46, brick));
            }
            for side in [1.0, -1.0] {
                add_wall_slab(mesh, WallSlab::new(x + side * 0.95, 1.4, 0.5, 12.2, 0.36, 0.44, brick).showing(SlabFaces::SIDES));
            }
            add_wall_slab(
                mesh,
                WallSlab::new(x - bay_width / 2.0, 1.1, 1.0, 17.5, 0.25, 0.42, [124.0, 76.0, 63.0]).showing(SlabFaces::SIDES),
            );
        }
    }
}
