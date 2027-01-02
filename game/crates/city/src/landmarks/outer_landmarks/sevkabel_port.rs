use std::f64::consts::PI;

use shared::geometry::{LatheOptions, MeshBuilder, Rgb};
use shared::js;
use shared::math::length2;

const GLASS_COLOR: Rgb = [34.0, 40.0, 44.0];

fn place_port(mesh: &mut MeshBuilder) {
    mesh.at(-4177.2, -1659.8, -37.2);
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum BayPart {
    /// От земли и цвета стены.
    Pier,
    Window,
    Lintel,
}

/// Части пролёта: сдвиг вдоль стены, низ, ширина, вынос, высота.
fn arch_bay(bay_width: f64) -> Vec<(BayPart, [f64; 5])> {
    let opening = bay_width - 6.4;
    let mut parts = vec![
        (BayPart::Pier, [-bay_width / 2.0 + 2.3, 1.2, 0.9, 1.0, 21.6]),
        (BayPart::Pier, [bay_width / 2.0 - 2.3, 1.2, 0.9, 1.0, 21.6]),
        (BayPart::Window, [0.0, 1.1, opening, 0.18, 8.6]),
        (BayPart::Window, [0.0, 11.6, opening, 0.18, 4.2]),
    ];
    parts.extend((0..6).map(|i| {
        let u = -1.0 + (f64::from(i) + 0.5) / 3.0;
        (BayPart::Window, [u * opening / 2.0, 15.8, opening / 6.0 + 0.02, 0.18, (1.0 - u * u).sqrt() * 1.9])
    }));
    parts.push((BayPart::Lintel, [0.0, 9.7, bay_width - 5.2, 0.6, 1.3]));
    parts
}

/// Севкабель Порт: арочный корпус. Двор строит `add_sevkabel_yard`.
pub fn add_sevkabel_port(mesh: &mut MeshBuilder) {
    let wall_color = [186.0, 180.0, 166.0];
    let wall_shade = [158.0, 152.0, 140.0];
    place_port(mesh);
    mesh.block(0.0, 0.0, 0.0, 156.3, 19.6, 50.0, 15.0, wall_color)
        .block(0.0, 19.6, 0.0, 155.3, 0.3, 49.0, 3.0, [92.0, 96.0, 98.0])
        .solid(0.0, 0.0, 156.3, 50.0);
    let look = |part| match part {
        BayPart::Pier => (15.0, wall_color, 255.0),
        BayPart::Window => (18.0, GLASS_COLOR, 191.0),
        BayPart::Lintel => (15.0, wall_shade, 255.0),
    };
    let base = |part, base_y| if part == BayPart::Pier { 0.0 } else { base_y };
    for side in [1.0, -1.0] {
        for bay in 0..12 {
            for (part, [offset, base_y, width, depth, height]) in arch_bay(13.02) {
                let (material, color, alpha) = look(part);
                let x = -71.6 + f64::from(bay) * 13.02 + offset;
                let z = side * (25.0 + depth / 2.0 - 0.05);
                mesh.block_with_alpha(x, base(part, base_y), z, width, height, depth, material, color, alpha);
            }
        }
    }
    for side in [1.0, -1.0] {
        for bay_z in [-8.0, 8.0] {
            for (part, [offset, base_y, width, depth, height]) in arch_bay(16.0) {
                let (material, color, alpha) = look(part);
                let x = side * (78.15 + depth / 2.0 - 0.05);
                mesh.block_with_alpha(x, base(part, base_y), bay_z + offset, depth, height, width, material, color, alpha);
            }
        }
    }
    for post_x in [78.6, 81.4] {
        for post_z in [41.0, 45.0] {
            mesh.block(post_x, 0.0, post_z, 0.5, 21.5, 0.5, 2.0, wall_shade);
        }
    }
}

/// Двор порта с набережной: настил, скамейки, качели, столы, гирлянды.
pub fn add_sevkabel_yard(mesh: &mut MeshBuilder) {
    let wood_color = [142.0, 120.0, 96.0];
    let iron_color = [44.0, 46.0, 48.0];
    place_port(mesh);
    mesh.block(0.0, 0.02, 31.2, 158.0, 0.16, 9.0, 15.0, wood_color);
    for i in 0..11 {
        let bench_x = -60.0 + i as f64 * 12.4;
        let bench_z = 36.6;
        if bench_x >= -50.0 {
            mesh.block(bench_x, 0.1, bench_z, 7.0, 0.42, 0.9, 15.0, wood_color).block(
                bench_x,
                0.1,
                bench_z + 0.75,
                7.0,
                0.8,
                0.6,
                15.0,
                wood_color,
            );
        }
    }
    let fence_line = [[110.0, 51.0], [60.0, 50.0], [0.0, 49.8], [-20.0, 47.4], [-40.0, 43.4], [-60.0, 40.4], [-75.0, 36.6]];
    for i in 0..fence_line.len() - 1 {
        let [ax, az] = fence_line[i];
        let [bx, bz] = fence_line[i + 1];
        let posts = (length2(bx - ax, bz - az) / 2.4).ceil();
        mesh.bar([ax, 1.12, az], [bx, 1.12, bz], 0.08, 15.0, wood_color);
        for rail_y in [0.45, 0.78] {
            mesh.bar([ax, rail_y, az], [bx, rail_y, bz], 0.022, 17.0, iron_color);
        }
        for k in 0..posts as usize {
            let t = k as f64 / posts;
            mesh.bar(
                [ax + (bx - ax) * t, 0.05, az + (bz - az) * t],
                [ax + (bx - ax) * t, 1.1, az + (bz - az) * t],
                0.035,
                17.0,
                iron_color,
            );
        }
    }
    for swing_x in [12.0, 24.0, 36.0] {
        for leg_offset in [-1.9, 1.9] {
            mesh.bar([swing_x + leg_offset, 0.0, 43.6], [swing_x + leg_offset, 3.0, 44.6], 0.09, 15.0, wood_color).bar(
                [swing_x + leg_offset, 0.0, 45.6],
                [swing_x + leg_offset, 3.0, 44.6],
                0.09,
                15.0,
                wood_color,
            );
            mesh.solid(swing_x + leg_offset, 44.6, 0.3, 2.0);
        }
        mesh.bar([swing_x - 2.1, 3.0, 44.6], [swing_x + 2.1, 3.0, 44.6], 0.1, 15.0, wood_color);
        mesh.block(swing_x, 0.55, 44.6, 2.2, 0.08, 0.6, 15.0, wood_color).block(swing_x, 0.65, 44.3, 2.2, 0.5, 0.07, 15.0, wood_color);
        for rope_side in [-1.0, 1.0] {
            mesh.bar([swing_x + rope_side, 0.6, 44.6], [swing_x + rope_side, 2.95, 44.6], 0.02, 17.0, iron_color);
        }
    }
    for [table_x, table_z] in [[88.0, 6.0], [93.0, 13.0], [97.0, 9.0], [88.0, 24.0], [95.0, 22.0]] {
        mesh.lathe(
            table_x,
            0.0,
            table_z,
            &[[0.62, 0.0], [0.62, 0.08], [0.24, 0.08], [0.24, 0.92], [0.72, 0.92], [0.72, 1.02], [0.01, 1.03]],
            15.0,
            wood_color,
            LatheOptions::segments(12),
        )
        .solid(table_x, table_z, 0.9, 0.9);
        for stool_offset in [-1.2, 1.2] {
            mesh.block(table_x + stool_offset, 0.0, table_z, 0.42, 0.46, 1.3, 15.0, wood_color);
        }
    }
    {
        let (container_x, container_z, container_color) = (92.0, 17.5, [132.0, 46.0, 36.0]);
        mesh.block(container_x, 0.0, container_z, 6.1, 2.6, 2.44, 17.0, container_color)
            .block(container_x, 1.0, container_z + -1.24, 3.4, 1.2, 0.06, 18.0, GLASS_COLOR)
            .block(container_x, 2.25, container_z + -1.7, 4.0, 0.07, 1.0, 17.0, container_color)
            .solid(container_x, container_z, 6.1, 2.44);
    }
    let garland_poles = [[84.0, 30.0], [84.0, 5.0], [102.0, 5.0], [102.0, 28.0]];
    for (pole_index, [pole_x, pole_z]) in garland_poles.into_iter().enumerate() {
        mesh.bar([pole_x, 0.0, pole_z], [pole_x, 4.6, pole_z], 0.06, 17.0, iron_color);
        let [opposite_x, opposite_z] = garland_poles[(pole_index + 2) % 4];
        let segments = 16.0;
        let mut previous = None;
        for k in 0..=segments as usize {
            let t = k as f64 / segments;
            let point = [pole_x + (opposite_x - pole_x) * t, 4.5 - js::sin(t * PI) * 0.9, pole_z + (opposite_z - pole_z) * t];
            if let Some(previous) = previous {
                mesh.bar(previous, point, 0.012, 17.0, iron_color);
            }
            if k != 0 && (k as f64) < segments {
                mesh.ball(point[0], point[1] - 0.12, point[2], [0.07, 0.09, 0.07], 19.0, [255.0, 206.0, 130.0], 5);
            }
            previous = Some(point);
        }
    }
}
