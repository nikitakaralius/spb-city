use std::f64::consts::PI;

use shared::geometry::{LatheOptions, MeshBuilder, Polygon, Rgb, add_flat_polygon};
use shared::js;

pub const GILDING_COLOR: Rgb = [255.0, 190.0, 70.0];

pub const DARK_GLASS: Rgb = [44.0, 50.0, 58.0];

pub fn for_each_tower_face(
    mesh: &mut MeshBuilder,
    center_x: f64,
    center_y: f64,
    sides: u32,
    radius: f64,
    rotation: f64,
    add_face: impl Fn(&mut MeshBuilder, f64, u32),
) {
    let apothem = radius * js::cos(PI / f64::from(sides));
    let face_width = 2.0 * radius * js::sin(PI / f64::from(sides));
    for i in 0..sides {
        let angle = -(rotation + (f64::from(i) + 0.5) * 2.0 * PI / f64::from(sides));
        mesh.at(center_x + js::cos(angle) * apothem, center_y + js::sin(angle) * apothem, angle / (PI / 180.0) + 90.0);
        add_face(mesh, face_width, i);
    }
    mesh.at(center_x, center_y, 0.0);
}

pub fn add_round_panel(mesh: &mut MeshBuilder, [x, y, z]: [f64; 3], radius: f64, color: Rgb) {
    add_flat_polygon(
        mesh,
        Polygon::new(
            &(0..14)
                .map(|i| [x + js::cos(i as f64 / 14.0 * 6.2832) * radius, y + js::sin(i as f64 / 14.0 * 6.2832) * radius])
                .collect::<Vec<_>>(),
            z,
            color,
        ),
    );
}

pub const WHITE_STONE: Rgb = [232.0, 228.0, 216.0];

pub const CHURCH_GOLD: Rgb = [255.0, 190.0, 70.0];

pub const WINDOW_GLASS: Rgb = [46.0, 50.0, 58.0];

pub const PLINTH_GRANITE: Rgb = [150.0, 132.0, 122.0];

pub const GREEN_ROOF: Rgb = [92.0, 112.0, 104.0];

pub fn add_church_window(
    mesh: &mut MeshBuilder,
    [x, y, z]: [f64; 3],
    width: f64,
    height: f64,
    is_sideways: bool,
    frame_color: Rgb,
    is_arched: bool,
) {
    let glass_size = if is_sideways { [0.2, height, width] } else { [width, height, 0.2] };
    let frame_size = if is_sideways { [0.12, height + 0.5, width + 0.6] } else { [width + 0.6, height + 0.5, 0.12] };
    mesh.block(x, y - 0.25, z, frame_size[0], frame_size[1], frame_size[2], 15.0, frame_color).block(
        x,
        y,
        z,
        glass_size[0],
        glass_size[1],
        glass_size[2],
        18.0,
        WINDOW_GLASS,
    );
    if is_arched {
        mesh.lathe(x, y + height - 0.02, z, &[[width / 2.0, -0.001], [width / 2.0, 0.0]], 18.0, WINDOW_GLASS, LatheOptions::segments(3));
    }
}

pub fn add_windowed_drum(mesh: &mut MeshBuilder, [x, y, z]: [f64; 3], radius: f64, height: f64, color: Rgb, window_count: f64) {
    mesh.lathe(
        x,
        y,
        z,
        &[[radius, 0.0], [radius, height - 0.8], [radius * 1.14, height - 0.5], [radius * 1.1, height]],
        15.0,
        color,
        LatheOptions::segments(if window_count == 8.0 { 16 } else { 28 }),
    );
    for i in 0..window_count as usize {
        let angle = (i as f64 + 0.5) / window_count * 6.2832;
        mesh.lathe(
            x,
            y + height * 0.2,
            z,
            &[[radius + 0.06, 0.0], [radius + 0.06, height * 0.55]],
            18.0,
            WINDOW_GLASS,
            LatheOptions {
                start_angle: angle - 0.17 * 8.0 / window_count,
                arc: Some(0.34 * 8.0 / window_count),
                ..LatheOptions::segments(1)
            },
        );
    }
}
