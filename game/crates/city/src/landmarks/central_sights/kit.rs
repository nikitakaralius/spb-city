use shared::geometry::{MeshBuilder, Rgb};
use shared::js::{cos, sin};
use std::f64::consts::PI;

pub const ORNAMENT_WHITE: Rgb = [232.0, 226.0, 210.0];
/// Арочная мозаичная икона в раме.
#[allow(clippy::too_many_arguments)]
pub fn add_mosaic_icon(builder: &mut MeshBuilder, x: f64, y: f64, icon_width: f64, icon_height: f64, z: f64, color: Rgb, frame_color: Rgb) {
    let mut outline = vec![[-1.0, 0.0], [1.0, 0.0]];
    for i in 0..=8 {
        let angle = (f64::from(i) / 8.0) * PI;
        outline.push([cos(angle), 1.55 + 0.45 * sin(angle)]);
    }
    let vertices: Vec<u32> = outline
        .iter()
        .map(|&[px, py]| {
            builder.add_vertex([x + (px * icon_width) / 2.0, y + (py * icon_height) / 2.0, z], [0.0, 0.0, 1.0], 38.0, color, [px, py])
        })
        .collect();
    for i in 1..(vertices.len() - 1) {
        builder.add_indices(&[vertices[0], vertices[i], vertices[i + 1]]);
    }

    for i in 1..outline.len() {
        let from = outline[i];
        let to = outline[(i + 1) % outline.len()];
        builder.bar(
            [x + (from[0] * icon_width) / 2.0, y + (from[1] * icon_height) / 2.0, z],
            [x + (to[0] * icon_width) / 2.0, y + (to[1] * icon_height) / 2.0, z],
            icon_width * 0.055,
            15.0,
            frame_color,
        );
    }
}

pub const GILDED_COLOR: Rgb = [255.0, 190.0, 70.0];
pub const SHOP_GLASS: Rgb = [44.0, 50.0, 58.0];
