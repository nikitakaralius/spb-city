use std::f64::consts::PI;

use crate::landmarks::facade_kit::arch_outline;
use shared::geometry::{LatheOptions, MeshBuilder, Polygon, Rgb, SlabFaces, WallSlab, add_flat_polygon, add_wall_slab};
use shared::js;

const LIGHT_BRICK: Rgb = [204.0, 186.0, 160.0];

const DARK_BRICK: Rgb = [136.0, 100.0, 84.0];

const CONVENT_TRIM: Rgb = [196.0, 178.0, 152.0];

const CONVENT_PLINTH: Rgb = [150.0, 112.0, 100.0];

const CONVENT_ROOF: Rgb = [62.0, 64.0, 70.0];

const CONVENT_DOME: Rgb = [58.0, 60.0, 68.0];

const CONVENT_GLASS: Rgb = [38.0, 44.0, 52.0];

const CONVENT_GOLD: Rgb = [255.0, 190.0, 70.0];

const CONVENT_ORIGIN: [f64; 2] = [-879.4, 3493.2];

fn convent_heading() -> f64 {
    js::atan2(8.6, 30.4) * (180.0 / PI)
}

const BRICK_BAND_HEIGHT: f64 = 0.78;

fn add_striped_wall(mesh: &mut MeshBuilder, x0: f64, x1: f64, y0: f64, y1: f64, z: f64) {
    let mut y = y0;
    while y < y1 - 0.05 {
        let band = js::round(y / BRICK_BAND_HEIGHT);
        let next_y = if y1 - (band + 1.0) * BRICK_BAND_HEIGHT < 0.2 { y1 } else { (band + 1.0) * BRICK_BAND_HEIGHT };
        let color = if band as i32 & 1 == 1 { DARK_BRICK } else { LIGHT_BRICK };
        let wall_vertex =
            |mesh: &mut MeshBuilder, x: f64, height: f64| mesh.add_vertex([x, height, z], [0.0, 0.0, 1.0], 27.0, color, [x, height]);
        let quad = [wall_vertex(mesh, x0, y), wall_vertex(mesh, x1, y), wall_vertex(mesh, x1, next_y), wall_vertex(mesh, x0, next_y)];
        mesh.add_quad(quad);
        y = next_y;
    }
}

#[allow(clippy::too_many_arguments)]
fn add_striped_drum(mesh: &mut MeshBuilder, x: f64, z: f64, radius: f64, y0: f64, y1: f64, lathe: LatheOptions) {
    let mut y = y0;
    while y < y1 - 0.05 {
        let band = js::round(y / BRICK_BAND_HEIGHT);
        let next_y = if y1 - (band + 1.0) * BRICK_BAND_HEIGHT < 0.2 { y1 } else { (band + 1.0) * BRICK_BAND_HEIGHT };
        mesh.lathe(x, 0.0, z, &[[radius, y], [radius, next_y]], 27.0, if band as i32 & 1 == 1 { DARK_BRICK } else { LIGHT_BRICK }, lathe);
        y = next_y;
    }
}

fn add_convent_window(mesh: &mut MeshBuilder, x: f64, y: f64, width: f64, height: f64, z: f64) {
    mesh.mute(|mesh| {
        add_flat_polygon(
            mesh,
            Polygon::new(&arch_outline(x, y - 0.15, width + 0.36, height + 0.33, width / 2.0 + 0.18, 5), z + 0.05, CONVENT_TRIM),
        );
        add_wall_slab(mesh, WallSlab::new(x, y - 0.3, width + 0.7, 0.2, z, z + 0.16, CONVENT_TRIM));
    });
    add_flat_polygon(
        mesh,
        Polygon {
            alpha: 191.0,
            ..Polygon::new(&arch_outline(x, y, width, height, width / 2.0, 5), z + 0.09, CONVENT_GLASS).of(18.0).tiled([2.0, 3.0])
        },
    );
}

fn add_cornice(mesh: &mut MeshBuilder, x0: f64, x1: f64, y: f64, z: f64, height: f64, depth: f64) {
    add_wall_slab(mesh, WallSlab::new((x0 + x1) / 2.0, y, x1 - x0, height, z - 0.1, z + depth, CONVENT_TRIM));
}

/// Участок стены с цоколем, карнизами и окнами
fn add_convent_wall(mesh: &mut MeshBuilder, from: [f64; 2], to: [f64; 2], height: f64, window_rows: &[[f64; 2]]) {
    let wall_length = js::hypot(&[to[0] - from[0], to[1] - from[1]]);
    if wall_length < 0.6 {
        return;
    }
    mesh.at(from[0], from[1], js::atan2(to[1] - from[1], to[0] - from[0]) * (180.0 / PI));
    let face_z = 0.16;
    let margin = 0.16;
    add_wall_slab(
        mesh,
        WallSlab::new(wall_length / 2.0, 0.0, wall_length + 0.5, 1.1, 0.0, face_z + 0.12, CONVENT_PLINTH)
            .of(2.0)
            .showing(SlabFaces::SIDES | SlabFaces::TOP),
    );
    add_striped_wall(mesh, -margin, wall_length + margin, 1.1, height, face_z);
    add_cornice(mesh, -margin - 0.2, wall_length + margin + 0.2, height - 0.35, face_z, 0.5, 0.3);
    if height > 10.0 {
        add_cornice(mesh, -margin - 0.1, wall_length + margin + 0.1, 8.4, face_z, 0.25, 0.14);
    }
    if wall_length < 2.2 {
        return;
    }
    let bays = js::max(1.0, js::round(wall_length / 3.5));
    for i in 0..bays as usize {
        for &[row_y, row_height] in window_rows {
            add_convent_window(mesh, (i as f64 + 0.5) * wall_length / bays, row_y, 1.15, row_height, face_z);
        }
    }
}

const LOW_WINDOW_ROWS: [[f64; 2]; 4] = [[1.9, 2.0], [5.4, 2.2], [9.4, 2.2], [12.9, 1.7]];

const HIGH_WINDOW_ROWS: [[f64; 2]; 5] = [[1.9, 2.0], [5.4, 2.2], [9.4, 2.2], [12.9, 2.0], [16.0, 1.6]];

/// Барабан с окнами, куполом, главкой и крестом
#[allow(clippy::too_many_arguments)]
fn add_domed_drum(
    mesh: &mut MeshBuilder,
    x: f64,
    z: f64,
    radius: f64,
    y: f64,
    height: f64,
    segments: u32,
    windows: f64,
    finial_scale: f64,
) {
    let [world_x, world_z] = mesh.to_scene(x, z);
    let center_x = world_x;
    let center_y = -world_z;
    let top_y = y + height;
    add_striped_drum(mesh, x, z, radius, y, top_y, LatheOptions::segments(segments));
    mesh.lathe(
        x,
        0.0,
        z,
        &[[radius + 0.25, y - 0.1], [radius + 0.25, y + 0.35], [radius, y + 0.45]],
        15.0,
        CONVENT_TRIM,
        LatheOptions::segments(segments),
    )
    .lathe(
        x,
        0.0,
        z,
        &[[radius, top_y - 0.5], [radius + 0.35, top_y - 0.2], [radius + 0.35, top_y + 0.15], [radius * 0.96, top_y + 0.3]],
        15.0,
        CONVENT_TRIM,
        LatheOptions::segments(segments),
    )
    .dome(x, top_y + 0.2, z, radius + 0.12, radius * 0.88, 3.0, CONVENT_DOME, LatheOptions::segments(segments));
    let dome_top = top_y + 0.2 + radius * 0.88;
    mesh.lathe(
        x,
        dome_top - 0.12,
        z,
        &[[radius * 0.24, 0.0], [radius * 0.2, 0.5 * finial_scale], [radius * 0.26, 0.6 * finial_scale], [0.05, 0.9 * finial_scale]],
        3.0,
        CONVENT_DOME,
        LatheOptions::segments(8),
    )
    .ball(x, dome_top + 1.15 * finial_scale, z, [0.42 * finial_scale, 0.42 * finial_scale, 0.42 * finial_scale], 11.0, CONVENT_GOLD, 10)
    .cross(x, dome_top + 1.5 * finial_scale, z, 1.25 * finial_scale);
    for i in 0..windows as usize {
        let turn = i as f64 * 360.0 / windows + convent_heading();
        mesh.at(center_x, center_y, turn);
        let window_width = radius * 0.3;
        add_convent_window(mesh, 0.0, y + 0.75, window_width, height - 1.9, radius - 0.02);
        let half_step = PI / windows;
        mesh.lathe(
            js::sin(half_step) * (radius + 0.02),
            y + 0.5,
            js::cos(half_step) * (radius + 0.02),
            &[[0.17, 0.0], [0.17, height - 1.1]],
            15.0,
            CONVENT_TRIM,
            LatheOptions::segments(6),
        );
    }
    mesh.at(CONVENT_ORIGIN[0], CONVENT_ORIGIN[1], convent_heading());
}

/// Остроконечный полосатый фронтон с кровлей
fn add_pointed_gable(mesh: &mut MeshBuilder, width: f64, base_y: f64, rise: f64, back_z: f64, front_z: f64, center_x: f64) {
    let bands = js::round(rise / BRICK_BAND_HEIGHT);
    for i in 0..bands as usize {
        let t0 = i as f64 / bands;
        let t1 = (i as f64 + 1.0) / bands;
        let color = if i & 1 != 0 { DARK_BRICK } else { LIGHT_BRICK };
        let gable_vertex = |mesh: &mut MeshBuilder, t: f64, side: f64| {
            mesh.add_vertex(
                [center_x + side * width / 2.0 * (1.0 - t), base_y + t * rise, front_z],
                [0.0, 0.0, 1.0],
                27.0,
                color,
                [side * width / 2.0 * (1.0 - t), base_y + t * rise],
            )
        };
        if (i as f64) < bands - 1.0 {
            let quad =
                [gable_vertex(mesh, t0, -1.0), gable_vertex(mesh, t0, 1.0), gable_vertex(mesh, t1, 1.0), gable_vertex(mesh, t1, -1.0)];
            mesh.add_quad(quad);
        } else {
            let triangle = [gable_vertex(mesh, t0, -1.0), gable_vertex(mesh, t0, 1.0), gable_vertex(mesh, 1.0, 0.0)];
            mesh.add_indices(&triangle);
        }
    }
    for side in [1.0, -1.0] {
        mesh.face(
            [
                [center_x + side * (width / 2.0 + 0.4), base_y - 0.2, front_z + 0.35],
                [center_x + side * (width / 2.0 + 0.4), base_y - 0.2, back_z],
                [center_x, base_y + rise + 0.3, back_z],
                [center_x, base_y + rise + 0.3, front_z + 0.35],
            ],
            [side * rise, width / 2.0, 0.0],
            3.0,
            CONVENT_ROOF,
        )
        .bar(
            [center_x + side * (width / 2.0 + 0.2), base_y - 0.05, front_z + 0.12],
            [center_x, base_y + rise + 0.15, front_z + 0.12],
            0.24,
            15.0,
            CONVENT_TRIM,
        );
    }
}

/// Вальмовая крыша над прямоугольником
#[allow(clippy::too_many_arguments)]
fn add_convent_hip_roof(mesh: &mut MeshBuilder, x0: f64, x1: f64, z0: f64, z1: f64, y: f64, rise: f64, inset_x: f64, inset_z: f64) {
    let base = [[x0, z1], [x1, z1], [x1, z0], [x0, z0]];
    let ridge = [[x0 + inset_x, z1 - inset_z], [x1 - inset_x, z1 - inset_z], [x1 - inset_x, z0 + inset_z], [x0 + inset_x, z0 + inset_z]];
    let slope_normals = [[0.0, 1.0], [1.0, 0.0], [0.0, -1.0], [-1.0, 0.0]];
    for i in 0..4 {
        let next = (i + 1) % 4;
        mesh.face(
            [
                [base[i][0], y, base[i][1]],
                [base[next][0], y, base[next][1]],
                [ridge[next][0], y + rise, ridge[next][1]],
                [ridge[i][0], y + rise, ridge[i][1]],
            ],
            [slope_normals[i][0], 0.5, slope_normals[i][1]],
            3.0,
            CONVENT_ROOF,
        );
    }
    mesh.face(ridge.map(|point| [point[0], y + rise, point[1]]), [0.0, 1.0, 0.0], 3.0, CONVENT_ROOF);
}

/// Иоанновский монастырь: корпуса, собор и пять куполов
pub fn add_ioannovsky_convent(mesh: &mut MeshBuilder) {
    let add_wall_run = |mesh: &mut MeshBuilder, points: &[[f64; 2]], height: f64, window_rows: &[[f64; 2]]| {
        for i in 0..points.len() - 1 {
            add_convent_wall(mesh, points[i], points[i + 1], height, window_rows);
        }
    };
    add_wall_run(mesh, &[[-883.4, 3509.2], [-879.4, 3493.2], [-867.3, 3496.6]], 17.5, &HIGH_WINDOW_ROWS);
    add_wall_run(mesh, &[[-849.0, 3501.8], [-845.4, 3508.4], [-846.4, 3512.8], [-853.6, 3517.4]], 15.3, &LOW_WINDOW_ROWS);
    add_wall_run(
        mesh,
        &[
            [-859.0, 3520.4],
            [-845.2, 3524.0],
            [-842.2, 3525.4],
            [-841.2, 3528.4],
            [-839.4, 3538.2],
            [-839.4, 3541.8],
            [-841.6, 3544.6],
            [-844.4, 3546.2],
            [-865.4, 3546.6],
            [-867.2, 3548.6],
            [-866.6, 3579.6],
            [-875.8, 3580.0],
        ],
        15.3,
        &LOW_WINDOW_ROWS,
    );
    add_wall_run(
        mesh,
        &[[-876.0, 3560.6], [-882.0, 3560.6], [-888.6, 3553.0], [-889.2, 3536.4], [-890.4, 3536.2], [-883.4, 3509.2]],
        15.3,
        &LOW_WINDOW_ROWS,
    );
    add_wall_run(mesh, &[[-869.4, 3513.2], [-872.8, 3527.0], [-861.6, 3529.8], [-859.0, 3520.4]], 15.3, &LOW_WINDOW_ROWS);
    add_wall_run(mesh, &[[-875.8, 3580.0], [-908.0, 3580.4], [-908.2, 3561.0], [-876.0, 3560.6]], 18.8, &HIGH_WINDOW_ROWS);
    mesh.at(CONVENT_ORIGIN[0], CONVENT_ORIGIN[1], convent_heading());
    mesh.block(6.3, 15.2, -8.3, 12.6, 2.2, 16.4, 27.0, DARK_BRICK);
    add_convent_hip_roof(mesh, -0.5, 12.6, -17.0, 0.6, 17.5, 1.5, 1.6, 1.6);
    mesh.block(7.0, 18.6, -8.3, 10.0, 1.2, 11.0, 27.0, LIGHT_BRICK);
    add_convent_hip_roof(mesh, 1.6, 12.6, -14.2, -2.4, 19.8, 1.7, 2.0, 3.6);
    let church_x = 22.1;
    let church_z = -8.5;
    let church_width = 19.4;
    let church_depth = 18.2;
    let front_z = church_z + church_depth / 2.0;
    let church_top = 20.0;
    let [world_x, world_z] = mesh.to_scene(church_x, church_z);
    for [turn, face_width, face_depth, face_index] in [
        [0.0, church_width, church_depth, 0.0],
        [90.0, church_depth, church_width, 1.0],
        [180.0, church_width, church_depth, 2.0],
        [-90.0, church_depth, church_width, 3.0],
    ] {
        mesh.at(world_x, -world_z, convent_heading() + turn);
        let face_z = face_depth / 2.0;
        let wall_bottom = if face_index == 0.0 { 1.1 } else { 15.0 };
        add_striped_wall(mesh, -face_width / 2.0, face_width / 2.0, wall_bottom, church_top, face_z);
        add_cornice(mesh, -face_width / 2.0 - 0.35, face_width / 2.0 + 0.35, church_top - 0.5, face_z, 0.6, 0.45);
        add_cornice(mesh, -face_width / 2.0 - 0.1, face_width / 2.0 + 0.1, church_top - 1.3, face_z, 0.25, 0.2);
        add_pointed_gable(mesh, 10.4, church_top, 4.6, 0.0, face_z + 0.02, 0.0);
        if face_index != 0.0 {
            for x in [-2.1, 0.0, 2.1] {
                add_convent_window(mesh, x, 15.6, 1.1, 2.9, face_z);
            }
        } else {
            add_wall_slab(
                mesh,
                WallSlab::new(0.0, 0.0, face_width + 0.3, 1.1, face_z - 0.5, face_z + 0.15, CONVENT_PLINTH)
                    .of(2.0)
                    .showing(SlabFaces::SIDES | SlabFaces::TOP),
            );
            add_cornice(mesh, -face_width / 2.0 - 0.1, face_width / 2.0 + 0.1, 8.4, face_z, 0.35, 0.2);
            for pilaster_x in [-9.35, -5.0, 5.0, 9.35] {
                add_wall_slab(
                    mesh,
                    WallSlab::new(pilaster_x, 1.1, 0.7, 18.4, face_z, face_z + 0.26, DARK_BRICK).of(27.0).showing(SlabFaces::SIDES),
                );
                add_striped_wall(mesh, pilaster_x - 0.35, pilaster_x + 0.35, 1.1, 19.5, face_z + 0.29);
            }
            for [x, height] in [[-2.1, 5.6], [0.0, 6.6], [2.1, 5.6]] {
                add_convent_window(mesh, x, 9.7, 1.35, height, face_z);
            }
            for [x, height] in [[-2.0, 1.1], [-1.0, 1.8], [0.0, 2.5], [1.0, 1.8], [2.0, 1.1]] {
                add_convent_window(mesh, x, 20.5, 0.5, height, face_z + 0.02);
            }
            for side in [-1.0, 1.0] {
                let arch_x = side * 7.2;
                add_flat_polygon(mesh, Polygon::new(&arch_outline(arch_x, 9.3, 3.7, 8.4, 1.85, 8), face_z + 0.03, CONVENT_TRIM));
                add_flat_polygon(mesh, Polygon::new(&arch_outline(arch_x, 9.3, 3.1, 8.1, 1.55, 8), face_z + 0.06, DARK_BRICK).of(27.0));
                for offset_x in [-0.75, 0.75] {
                    add_convent_window(mesh, arch_x + offset_x, 9.8, 0.95, 4.4, face_z + 0.06);
                    add_convent_window(mesh, arch_x + offset_x, 5.2, 0.95, 2.2, face_z);
                    add_convent_window(mesh, arch_x + offset_x, 1.9, 0.95, 2.2, face_z);
                }
                add_convent_window(mesh, arch_x, 15.1, 0.9, 1.2, face_z + 0.06);
            }
            for x in [-3.2, -1.6, 1.6, 3.2] {
                add_convent_window(mesh, x, 5.2, 0.95, 2.2, face_z);
                add_convent_window(mesh, x, 1.9, 0.95, 2.2, face_z);
            }
        }
    }
    mesh.at(CONVENT_ORIGIN[0], CONVENT_ORIGIN[1], convent_heading());
    mesh.face(
        [
            [church_x - church_width / 2.0, church_top - 0.1, front_z],
            [church_x + church_width / 2.0, church_top - 0.1, front_z],
            [church_x + church_width / 2.0, church_top - 0.1, front_z - church_depth],
            [church_x - church_width / 2.0, church_top - 0.1, front_z - church_depth],
        ],
        [0.0, 1.0, 0.0],
        3.0,
        CONVENT_ROOF,
    )
    .solid(church_x, church_z, church_width, church_depth + 0.3);
    {
        let apse_options = LatheOptions { start_angle: -PI / 2.0, arc: Some(PI), ..LatheOptions::segments(18) };
        let apse_x = church_x + church_width / 2.0 - 0.6;
        add_striped_drum(mesh, apse_x, church_z, 5.4, 15.2, 18.9, apse_options);
        mesh.lathe(
            apse_x,
            0.0,
            church_z,
            &[[5.4, 18.6], [5.8, 18.8], [5.8, 19.2], [3.0, 20.6], [0.1, 21.0]],
            3.0,
            CONVENT_ROOF,
            apse_options,
        );
        let [apse_world_x, apse_world_z] = mesh.to_scene(apse_x, church_z);
        for i in 0..7 {
            mesh.at(apse_world_x, -apse_world_z, convent_heading() + 90.0 + (i as f64 - 3.0) * 25.0);
            add_convent_window(mesh, 0.0, 15.9, 0.95, 2.1, 5.37);
        }
        mesh.at(CONVENT_ORIGIN[0], CONVENT_ORIGIN[1], convent_heading());
    }
    mesh.block(church_x, church_top, church_z, 10.6, 3.4, 10.6, 27.0, LIGHT_BRICK).lathe(
        church_x,
        0.0,
        church_z,
        &[[6.2, 23.2], [5.2, 24.4], [4.6, 25.0]],
        3.0,
        CONVENT_ROOF,
        LatheOptions::segments(16),
    );
    for side_x in [-1.0, 1.0] {
        for side_z in [-1.0, 1.0] {
            let x = church_x + side_x * 6.6;
            let z = church_z + side_z * 6.1;
            mesh.block(x, church_top, z, 5.8, 1.1, 5.8, 27.0, DARK_BRICK).block(x, church_top + 1.1, z, 6.1, 0.25, 6.1, 15.0, CONVENT_TRIM);
            add_domed_drum(mesh, x, z, 2.5, church_top + 1.35, 5.2, 16, 8.0, 0.75);
        }
    }
    add_domed_drum(mesh, church_x, church_z, 4.35, 24.8, 6.4, 24, 12.0, 1.15);
    add_wall_run(
        mesh,
        &[
            [-809.6, 3569.2],
            [-804.6, 3564.8],
            [-803.2, 3566.4],
            [-802.2, 3565.4],
            [-798.6, 3568.8],
            [-798.8, 3573.4],
            [-801.2, 3575.8],
            [-805.8, 3575.8],
            [-809.2, 3571.8],
            [-808.0, 3570.8],
            [-809.6, 3569.2],
        ],
        6.4,
        &[[1.7, 2.9]],
    );
    mesh.at(-803.2, 3570.6, convent_heading()).lathe(
        0.0,
        6.2,
        0.0,
        &[[4.2, 0.0], [2.9, 1.0]],
        3.0,
        CONVENT_ROOF,
        LatheOptions::segments(12),
    );
    add_domed_drum(mesh, 0.0, 0.0, 2.7, 7.1, 4.0, 16, 8.0, 0.5);
}
