use super::kit::SHOP_GLASS;
use crate::landmarks::facade_kit::{WindowStyle, add_roof_statue, add_window, arch_outline};
use shared::geometry::{
    LatheOptions, Medallion, MeshBuilder, Polygon, Rgb, SlabFaces, WallSlab, add_flat_polygon, add_medallion, add_wall_slab,
};
use shared::js::{self, cos, pow, sin};
use shared::math::length2;
use std::f64::consts::PI;

const PATINA_BRONZE: Rgb = [88.0, 106.0, 82.0];
/// Стена с арочным проёмом и откосами.
#[allow(clippy::too_many_arguments)]
fn add_arched_wall(
    builder: &mut MeshBuilder,
    x: f64,
    wall_width: f64,
    wall_height: f64,
    arch_width: f64,
    arch_top: f64,
    arch_rise: f64,
    front_z: f64,
    depth: f64,
    color: Rgb,
    material: f64,
) {
    let vertex = |builder: &mut MeshBuilder, vx: f64, vy: f64, vz: f64, normal_x: f64, normal_y: f64, normal_z: f64| {
        builder.add_vertex([vx, vy, vz], [normal_x, normal_y, normal_z], material, color, [vx + vy * 0.0, vy])
    };
    let mut outline = vec![[x + arch_width / 2.0, 0.0]];
    for i in 0..=10 {
        let angle = (f64::from(i) / 10.0) * PI;
        outline.push([x + (cos(angle) * arch_width) / 2.0, arch_top - arch_rise + sin(angle) * arch_rise]);
    }
    outline.push([x - arch_width / 2.0, 0.0]);
    for side in [1.0, -1.0] {
        add_wall_slab(
            builder,
            WallSlab::new(
                x + (side * (arch_width / 2.0 + wall_width / 2.0)) / 2.0,
                0.0,
                (wall_width - arch_width) / 2.0,
                wall_height,
                front_z - 0.01,
                front_z,
                color,
            )
            .of(material)
            .showing(SlabFaces::SIDES),
        );
    }
    for i in 1..(outline.len() - 2) {
        let [x0, y0] = outline[i];
        let [x1, y1] = outline[i + 1];
        let corners = [
            vertex(builder, x1, y1, front_z, 0.0, 0.0, 1.0),
            vertex(builder, x0, y0, front_z, 0.0, 0.0, 1.0),
            vertex(builder, x0, wall_height, front_z, 0.0, 0.0, 1.0),
            vertex(builder, x1, wall_height, front_z, 0.0, 0.0, 1.0),
        ];
        builder.add_quad(corners);
    }
    for i in 0..(outline.len() - 1) {
        let [x0, y0] = outline[i];
        let [x1, y1] = outline[i + 1];
        let edge_length = js::or(length2(x1 - x0, y1 - y0), 1.0);
        let nx = -(y1 - y0) / edge_length;
        let ny = (x1 - x0) / edge_length;
        let corners = [
            vertex(builder, x0, y0, front_z, nx, ny, 0.0),
            vertex(builder, x1, y1, front_z, nx, ny, 0.0),
            vertex(builder, x1, y1, front_z - depth, nx, ny, 0.0),
            vertex(builder, x0, y0, front_z - depth, nx, ny, 0.0),
        ];
        builder.add_quad(corners);
    }
}

/// Похоже на Елисеевский: огромные арочные витрины, скульптуры.
pub fn build_eliseyev_emporium(builder: &mut MeshBuilder) {
    const STONE_COLOR: Rgb = [134.0, 122.0, 114.0];
    const TRIM_COLOR: Rgb = [152.0, 136.0, 124.0];
    const BASE_YAW: f64 = -14.0;
    let place_at = |builder: &mut MeshBuilder, dx: f64, dz: f64, turn: f64| {
        builder.at(1212.6, -542.4, BASE_YAW);
        let origin = builder.to_scene(dx, dz);
        builder.at(origin[0], -origin[1], BASE_YAW + turn);
    };
    builder.at(1212.6, -542.4, BASE_YAW).block(10.3, 0.0, -13.0, 22.6, 21.4, 28.0, 15.0, STONE_COLOR);
    let add_front = |builder: &mut MeshBuilder, front_width: f64, bays: &[[f64; 5]]| {
        for &[x, pier_span, arch_width, arch_top, arch_rise] in bays {
            add_arched_wall(builder, x, pier_span, 16.4, arch_width, arch_top, arch_rise, 1.5, 1.4, STONE_COLOR, 2.0);
            add_flat_polygon(
                builder,
                Polygon::new(&arch_outline(x, 0.5, arch_width, arch_top - 0.5, arch_rise, 10), 0.12, SHOP_GLASS)
                    .of(18.0)
                    .tiled([arch_width * 0.8, 9.0]),
            );
            let mullion_count = if arch_width > 8.0 { 8 } else { 3 };
            for i in 1..mullion_count {
                let x2 = x - arch_width / 2.0 + (arch_width * f64::from(i)) / f64::from(mullion_count);
                add_wall_slab(
                    builder,
                    WallSlab::new(
                        x2,
                        0.5,
                        0.16,
                        arch_top - 0.8 - arch_rise * (1.0 - (1.0 - pow((2.0 * (x2 - x)) / arch_width, 2.0)).sqrt()),
                        0.1,
                        0.34,
                        PATINA_BRONZE,
                    )
                    .of(23.0)
                    .showing(SlabFaces::SIDES),
                );
            }
            add_wall_slab(builder, WallSlab::new(x, 6.0, arch_width, 0.5, 0.1, 1.7, PATINA_BRONZE).of(23.0));
            add_wall_slab(
                builder,
                WallSlab::new(x, 4.3, arch_width, 1.5, 0.1, 0.2, [126.0, 158.0, 178.0]).of(18.0).showing(SlabFaces::SIDES),
            );
            add_wall_slab(
                builder,
                WallSlab::new(x, 6.5, arch_width, 0.75, 1.5, 1.56, PATINA_BRONZE).of(23.0).showing(SlabFaces::SIDES | SlabFaces::TOP),
            );
            for y in [2.6, 9.4, 12.0] {
                add_wall_slab(
                    builder,
                    WallSlab::new(x, y, arch_width - 0.1, 0.12, 0.1, 0.3, PATINA_BRONZE).of(23.0).showing(SlabFaces::SIDES),
                );
            }
            add_medallion(
                builder,
                [x, arch_top + 0.45, 1.55],
                [if arch_width > 8.0 { 1.0 } else { 0.6 }, 0.6],
                Medallion::Oval(PATINA_BRONZE),
                0.4,
                8,
            );
        }
        add_wall_slab(
            builder,
            WallSlab::new(0.0, 0.0, front_width + 0.4, 0.9, 0.0, 1.65, [112.0, 96.0, 88.0]).of(2.0).showing(SlabFaces::SIDES),
        );
        add_wall_slab(builder, WallSlab::new(0.0, 16.4, front_width + 3.2, 0.55, 0.0, 2.4, TRIM_COLOR));
        for i in 0..(front_width / 1.7).ceil() as u32 {
            add_wall_slab(
                builder,
                WallSlab::new(-front_width / 2.0 + 0.85 + f64::from(i) * 1.7, 15.7, 0.4, 0.7, 1.5, 2.2, [92.0, 66.0, 52.0]),
            );
        }
        add_wall_slab(builder, WallSlab::new(0.0, 16.95, front_width + 3.0, 3.6, 0.0, 1.4, STONE_COLOR).of(2.0));
        for &[x, bay_width, ..] in bays {
            let window_count = if bay_width > 8.0 { 8 } else { 3 };
            let spacing = (bay_width - (if bay_width > 8.0 { 6.0 } else { 1.6 })) / f64::from(window_count);
            for i in 0..window_count {
                add_window(
                    builder,
                    x + (f64::from(i) - (f64::from(window_count) - 1.0) / 2.0) * spacing,
                    17.5,
                    spacing * 0.62,
                    2.3,
                    1.4,
                    WindowStyle { panes: [1.0, 2.0], frame_color: TRIM_COLOR, frame_width: 0.14, depth: 0.1, ..WindowStyle::default() },
                );
            }
        }
        add_wall_slab(builder, WallSlab::new(0.0, 20.5, front_width + 4.0, 0.6, 0.0, 2.3, TRIM_COLOR));
        add_wall_slab(builder, WallSlab::new(0.0, 21.1, front_width + 4.6, 0.3, 0.0, 2.7, TRIM_COLOR));
        add_wall_slab(builder, WallSlab::new(0.0, 21.4, front_width + 2.6, 0.9, 0.0, 1.3, STONE_COLOR));
        for i in 0..(front_width / 1.5).ceil() as u32 {
            add_medallion(
                builder,
                [-front_width / 2.0 + 0.75 + f64::from(i) * 1.5, 22.6, 1.1],
                [0.8, 0.65],
                Medallion::Oval(PATINA_BRONZE),
                0.3,
                7,
            );
        }
    };
    place_at(builder, 10.3, 1.0, 0.0);
    add_front(builder, 22.6, &[[0.0, 22.6, 13.0, 14.6, 4.6]]);
    place_at(builder, -1.0, -13.0, -90.0);
    add_front(builder, 28.0, &[[-9.3, 9.4, 5.4, 13.6, 0.9], [0.0, 9.2, 5.4, 13.6, 0.9], [9.3, 9.4, 5.4, 13.6, 0.9]]);
    for [dx, dz, turn] in [[1.4, 1.0, 0.0], [19.2, 1.0, 0.0], [-1.0, -1.4, -90.0], [-1.0, -24.6, -90.0]] {
        place_at(builder, dx, dz, turn);
        add_wall_slab(builder, WallSlab::new(0.0, 5.4, 2.8, 1.1, 1.4, 3.0, TRIM_COLOR).of(2.0));
        add_medallion(builder, [0.0, 4.4, 1.6], [0.6, 1.0], Medallion::Oval(PATINA_BRONZE), 0.5, 7);
        add_roof_statue(builder, 0.0, 6.5, 2.2, 2.7, PATINA_BRONZE, u32::from(dx > 9.0));
        add_roof_statue(builder, 0.7, 6.5, 2.5, 1.5, PATINA_BRONZE, 1);
        add_wall_slab(builder, WallSlab::new(0.0, 11.6, 1.0, 3.6, 1.5, 1.62, [86.0, 70.0, 62.0]).showing(SlabFaces::SIDES));
    }
    builder.at(1212.6, -542.4, BASE_YAW);
    for [x, z] in [[-0.2, 0.4], [20.7, 0.4], [-0.2, -26.0], [20.7, -26.0]] {
        builder
            .block(x, 21.4, z, 3.6, 2.4, 3.6, 15.0, STONE_COLOR)
            .block(x, 23.8, z, 3.0, 0.4, 3.0, 15.0, TRIM_COLOR)
            .ball(x, 25.1, z, [1.25, 1.0, 1.25], 23.0, PATINA_BRONZE, 8)
            .lathe(x, 25.8, z, &[[0.7, 0.0], [0.5, 2.4], [0.8, 2.7], [0.6, 3.1]], 15.0, STONE_COLOR, LatheOptions::segments(6))
            .ball(x, 29.4, z, [0.62, 0.8, 0.62], 23.0, PATINA_BRONZE, 7);
    }
    {
        const ROOF_COLOR: Rgb = [116.0, 166.0, 112.0];
        const FRONT_Z: f64 = -1.2;
        const BACK_Z: f64 = -24.8;
        const FROM_X: f64 = 1.6;
        const TO_X: f64 = 19.0;
        let roof_vertex = |builder: &mut MeshBuilder, vx: f64, vy: f64, vz: f64, normal_x: f64, normal_y: f64, normal_z: f64| {
            builder.add_vertex([vx, vy, vz], [normal_x, normal_y, normal_z], 17.0, ROOF_COLOR, [vx, vz])
        };
        let corners = [
            roof_vertex(builder, FROM_X, 22.0, FRONT_Z, 0.0, 0.6, 0.8),
            roof_vertex(builder, TO_X, 22.0, FRONT_Z, 0.0, 0.6, 0.8),
            roof_vertex(builder, TO_X - 2.0, 25.0, FRONT_Z - 2.0, 0.0, 0.6, 0.8),
            roof_vertex(builder, FROM_X + 2.0, 25.0, FRONT_Z - 2.0, 0.0, 0.6, 0.8),
        ];
        builder.add_quad(corners);
        let corners = [
            roof_vertex(builder, FROM_X, 22.0, BACK_Z, -0.8, 0.6, 0.0),
            roof_vertex(builder, FROM_X, 22.0, FRONT_Z, -0.8, 0.6, 0.0),
            roof_vertex(builder, FROM_X + 2.0, 25.0, FRONT_Z - 2.0, -0.8, 0.6, 0.0),
            roof_vertex(builder, FROM_X + 2.0, 25.0, BACK_Z + 2.0, -0.8, 0.6, 0.0),
        ];
        builder.add_quad(corners);
        let corners = [
            roof_vertex(builder, TO_X, 22.0, FRONT_Z, 0.8, 0.6, 0.0),
            roof_vertex(builder, TO_X, 22.0, BACK_Z, 0.8, 0.6, 0.0),
            roof_vertex(builder, TO_X - 2.0, 25.0, BACK_Z + 2.0, 0.8, 0.6, 0.0),
            roof_vertex(builder, TO_X - 2.0, 25.0, FRONT_Z - 2.0, 0.8, 0.6, 0.0),
        ];
        builder.add_quad(corners);
        let corners = [
            roof_vertex(builder, FROM_X + 2.0, 25.0, FRONT_Z - 2.0, 0.0, 1.0, 0.0),
            roof_vertex(builder, TO_X - 2.0, 25.0, FRONT_Z - 2.0, 0.0, 1.0, 0.0),
            roof_vertex(builder, TO_X - 2.0, 25.0, BACK_Z + 2.0, 0.0, 1.0, 0.0),
            roof_vertex(builder, FROM_X + 2.0, 25.0, BACK_Z + 2.0, 0.0, 1.0, 0.0),
        ];
        builder.add_quad(corners);
    }
    builder.at(1212.6, -542.4, BASE_YAW).solid(10.3, 1.0, 21.6, 2.6);
}
