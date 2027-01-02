use super::super::kit::{GILDED_COLOR, ORNAMENT_WHITE, add_mosaic_icon};
use super::kit::{WHITE, add_winged_ornament};
use crate::landmarks::facade_kit::{WindowStyle, add_pediment, add_urn, add_window, arch_outline};
use shared::geometry::{MeshBuilder, Polygon, WallSlab, add_flat_polygon, add_wall_slab};
use shared::js::{cos, sin};
use shared::landmarks::statues::add_capital;

/// Пилястры и карнизы.
fn add_pilasters(builder: &mut MeshBuilder) {
    for x in [-12.2, -8.6, -4.6, 4.6, 8.6, 12.2] {
        add_wall_slab(builder, WallSlab::new(x, 1.0, 1.3, 18.0, 8.0, 8.0 + 0.45, WHITE));
        add_wall_slab(builder, WallSlab::new(x, 18.35, 1.75, 0.6, 8.0, 8.0 + 0.62, WHITE));
        add_capital(builder, [x, 16.7, 8.0 + 0.12], 0.62, 1.7, 15.0, WHITE, true);
        add_wall_slab(builder, WallSlab::new(x, 1.0, 1.6, 0.55, 8.0, 8.0 + 0.6, WHITE));
        add_wall_slab(builder, WallSlab::new(x, 1.55, 1.45, 0.25, 8.0, 8.0 + 0.53, WHITE));
    }
    add_wall_slab(builder, WallSlab::new(0.0, 0.0, 26.4, 1.0, 8.0 - 0.1, 8.0 + 0.6, [176.0, 166.0, 150.0]).of(2.0));
    add_wall_slab(builder, WallSlab::new(0.0, 10.6, 26.4, 0.5, 8.0, 8.0 + 0.4, WHITE));
    add_wall_slab(builder, WallSlab::new(0.0, 11.1, 26.6, 0.18, 8.0, 8.0 + 0.55, WHITE));
    add_wall_slab(builder, WallSlab::new(0.0, 18.95, 26.6, 0.35, 8.0, 8.0 + 0.62, WHITE));
    add_wall_slab(builder, WallSlab::new(0.0, 19.3, 26.4, 0.7, 8.0, 8.0 + 0.5, WHITE));
    for i in 0..44 {
        add_wall_slab(builder, WallSlab::new((f64::from(i) - 21.5) * 0.6, 19.72, 0.3, 0.28, 8.0 + 0.4, 8.0 + 0.75, WHITE));
    }
    add_wall_slab(builder, WallSlab::new(0.0, 20.02, 27.4, 0.3, 8.0 - 0.2, 8.0 + 1.05, WHITE));
    add_wall_slab(builder, WallSlab::new(0.0, 20.32, 27.8, 0.4, 8.0 - 0.2, 8.0 + 1.25, WHITE));
}

/// Окна и мозаика над входом.
fn add_windows_and_mosaic(builder: &mut MeshBuilder) {
    for x in [-10.4, 10.4, -6.6, 6.6] {
        add_window(
            builder,
            x,
            3.0,
            1.5,
            5.0,
            8.0,
            WindowStyle { arch_rise: 0.75, frame_color: WHITE, panes: [2.0, 5.0], segments: 10, has_sill: true, ..WindowStyle::default() },
        );
        add_winged_ornament(builder, x, 8.95, 8.0 + 0.12, 1.0, WHITE, 15.0);
        add_window(
            builder,
            x,
            12.4,
            1.5,
            3.6,
            8.0,
            WindowStyle { frame_color: WHITE, panes: [2.0, 4.0], has_sill: true, ..WindowStyle::default() },
        );
        add_pediment(builder, x, 16.45, 2.5, 0.55, 8.0, 8.0 + 0.5, WHITE, x.abs() > 8.0);
    }
    add_flat_polygon(builder, Polygon::new(&arch_outline(0.0, 11.4, 5.6, 6.6, 2.8, 14), 8.0 + 0.14, WHITE));
    add_flat_polygon(builder, Polygon::new(&arch_outline(0.0, 11.65, 5.1, 6.1, 2.55, 14), 8.0 + 0.2, [70.0, 100.0, 150.0]).of(36.0));
    for [x, half_span] in [[0.0, 3.7], [-1.35, 3.0], [1.35, 3.0]] {
        add_mosaic_icon(
            builder,
            x,
            11.75,
            half_span * 0.42,
            half_span * 1.25,
            8.0 + 0.26,
            if x != 0.0 { if x < 0.0 { [60.0, 100.0, 70.0] } else { [150.0, 60.0, 50.0] } } else { [60.0, 90.0, 170.0] },
            ORNAMENT_WHITE,
        );
    }
    add_winged_ornament(builder, 0.0, 18.5, 8.0 + 0.5, 1.3, WHITE, 15.0);
}

/// Филёнчатая дверь в арке.
fn add_door(builder: &mut MeshBuilder) {
    add_flat_polygon(builder, Polygon::new(&arch_outline(0.0, 0.4, 3.6, 6.6, 1.8, 14), 8.0 + 0.3, WHITE));
    add_flat_polygon(builder, Polygon::new(&arch_outline(0.0, 0.4, 2.8, 6.0, 1.4, 14), 8.0 + 0.35, [74.0, 50.0, 34.0]));
    for side in [1.0, -1.0] {
        for [y, panel_height] in [[0.7, 1.1], [2.0, 1.5], [3.7, 1.0]] {
            for [inset, depth] in [[0.0, 0.44], [0.12, 0.5]] {
                add_wall_slab(
                    builder,
                    WallSlab::new(
                        side * 0.68,
                        y + inset,
                        1.05 - inset * 2.0,
                        panel_height - inset * 2.0,
                        8.0 + 0.34,
                        8.0 + depth,
                        if inset != 0.0 { [96.0, 66.0, 44.0] } else { [112.0, 78.0, 52.0] },
                    ),
                );
            }
        }
        builder.ball(side * 0.12, 2.9, 8.0 + 0.5, [0.07, 0.1, 0.08], 11.0, GILDED_COLOR, 7);
    }
    add_wall_slab(builder, WallSlab::new(0.0, 4.95, 2.8, 0.16, 8.0 + 0.34, 8.0 + 0.55, [112.0, 78.0, 52.0]));
    add_winged_ornament(builder, 0.0, 5.7, 8.0 + 0.45, 0.95, GILDED_COLOR, 11.0);
}

/// Крыльцо: колонны и фронтон.
fn add_porch(builder: &mut MeshBuilder) {
    for side in [1.0, -1.0] {
        for x in [2.5, 3.5] {
            builder.column(side * x, 0.4, 8.0 + 1.3, 0.32, 7.2, 15.0, WHITE);
        }
    }
    add_wall_slab(builder, WallSlab::new(0.0, 7.6, 8.4, 0.5, 8.0, 8.0 + 1.9, WHITE));
    add_wall_slab(builder, WallSlab::new(0.0, 8.1, 8.7, 0.2, 8.0, 8.0 + 2.1, WHITE));
    add_wall_slab(builder, WallSlab::new(0.0, 8.3, 9.0, 0.14, 8.0, 8.0 + 2.3, WHITE));
    add_pediment(builder, 0.0, 8.42, 9.0, 1.75, 8.0, 8.0 + 2.05, WHITE, false);
    for side in [1.0, -1.0] {
        let pediment_vertex = |builder: &mut MeshBuilder, vx: f64, vy: f64, vz: f64| {
            builder.add_vertex([vx * side, vy, 8.0 + vz], [0.35 * side, 0.9, 0.0], 15.0, WHITE, [vx, vz])
        };
        let slope_quad = [
            pediment_vertex(builder, 4.6, 8.42, 2.35),
            pediment_vertex(builder, 4.6, 8.42, 0.0),
            pediment_vertex(builder, 0.0, 10.35, 0.0),
            pediment_vertex(builder, 0.0, 10.35, 2.35),
        ];
        let face_vertex = |builder: &mut MeshBuilder, fx: f64, fy: f64| {
            builder.add_vertex([fx * side, fy, 8.0 + 2.35], [0.0, 0.0, 1.0], 15.0, WHITE, [fx, fy])
        };
        let face_quad = [
            face_vertex(builder, 4.6, 8.42),
            face_vertex(builder, 0.0, 10.35),
            face_vertex(builder, 0.0, 10.05),
            face_vertex(builder, 3.9, 8.42),
        ];
        if side > 0.0 {
            builder.add_quad(slope_quad);
            builder.add_quad(face_quad);
        } else {
            builder.add_quad([slope_quad[1], slope_quad[0], slope_quad[3], slope_quad[2]]);
            builder.add_quad([face_quad[1], face_quad[0], face_quad[3], face_quad[2]]);
        }
    }
    add_winged_ornament(builder, 0.0, 9.1, 8.0 + 2.1, 1.1, WHITE, 15.0);
}

/// Волюты с вазами по бокам от башни.
fn add_volutes(builder: &mut MeshBuilder) {
    for side in [1.0, -1.0] {
        let mut profile = Vec::new();
        for i in 0..=8 {
            let t = f64::from(i) / 8.0;
            profile.push([side * (6.5 + 6.0 * (1.0 - sin(t * 1.5708))), 21.0 + 10.0 * (1.0 - cos(t * 1.5708))]);
        }
        for wall_z in [7.4] {
            let scroll_vertex = |builder: &mut MeshBuilder, point: [f64; 2], vz: f64, normal_x: f64, normal_y: f64, normal_z: f64| {
                builder.add_vertex([point[0], point[1], vz], [normal_x, normal_y, normal_z], 15.0, WHITE, [point[0], point[1]])
            };
            for i in 0..8 {
                let start = profile[i];
                let end = profile[i + 1];
                let inner_start = [side * 6.4, start[1]];
                let inner_end = [side * 6.4, end[1]];
                let front = [
                    scroll_vertex(builder, inner_start, wall_z, 0.0, 0.0, 1.0),
                    scroll_vertex(builder, start, wall_z, 0.0, 0.0, 1.0),
                    scroll_vertex(builder, end, wall_z, 0.0, 0.0, 1.0),
                    scroll_vertex(builder, inner_end, wall_z, 0.0, 0.0, 1.0),
                ];
                let back = [
                    scroll_vertex(builder, inner_start, wall_z - 3.0, 0.0, 0.0, -1.0),
                    scroll_vertex(builder, start, wall_z - 3.0, 0.0, 0.0, -1.0),
                    scroll_vertex(builder, end, wall_z - 3.0, 0.0, 0.0, -1.0),
                    scroll_vertex(builder, inner_end, wall_z - 3.0, 0.0, 0.0, -1.0),
                ];
                let edge = [
                    scroll_vertex(builder, start, wall_z, side * 0.8, 0.6, 0.0),
                    scroll_vertex(builder, start, wall_z - 3.0, side * 0.8, 0.6, 0.0),
                    scroll_vertex(builder, end, wall_z - 3.0, side * 0.8, 0.6, 0.0),
                    scroll_vertex(builder, end, wall_z, side * 0.8, 0.6, 0.0),
                ];
                if side > 0.0 {
                    builder.add_quad(front);
                    builder.add_quad([back[1], back[0], back[3], back[2]]);
                    builder.add_quad(edge);
                } else {
                    builder.add_quad([front[1], front[0], front[3], front[2]]);
                    builder.add_quad(back);
                    builder.add_quad([edge[1], edge[0], edge[3], edge[2]]);
                }
            }
        }
        add_urn(builder, side * 11.6, 21.0, 6.4, 2.2, WHITE);
    }
}

/// Западный фасад с главным входом.
pub fn add_west_front(builder: &mut MeshBuilder) {
    add_pilasters(builder);
    add_windows_and_mosaic(builder);
    add_door(builder);
    add_porch(builder);
    add_volutes(builder);
}
