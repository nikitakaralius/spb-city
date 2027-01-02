use std::f64::consts::PI;

use shared::geometry::{MeshBuilder, Rgb};
use shared::js;

use crate::landmarks::city_landmarks::kit::add_stroke_text;

/// Дуга вокруг точки на карте. Углы от севера по часовой, лицом наружу.
#[derive(Clone, Copy, Debug)]
pub struct Arc {
    pub center: [f64; 2],
    pub radius: f64,
    pub from_angle: f64,
    pub to_angle: f64,
}

/// Расставляет одинаковые части по дуге, построитель стоит в месте каждой.
pub fn place_along_arc(mesh: &mut MeshBuilder, arc: Arc, count: u32, add_part: impl Fn(&mut MeshBuilder)) {
    let Arc { center, radius, from_angle, to_angle } = arc;
    for i in 0..count {
        turn_to_arc_point(mesh, center, radius, from_angle + (to_angle - from_angle) * (f64::from(i) / (f64::from(count) - 1.0)));
        add_part(mesh);
    }
}

fn turn_to_arc_point(mesh: &mut MeshBuilder, center: [f64; 2], radius: f64, angle: f64) {
    mesh.at(center[0] + js::sin(angle) * radius, center[1] + js::cos(angle) * radius, 180.0 - angle * 180.0 / PI);
}

/// Буквы вывески, изогнутой по круглой стене.
#[derive(Clone, Copy, Debug)]
pub struct ArcLettering {
    pub center: [f64; 2],
    pub radius: f64,
    pub mid_angle: f64,
    pub angle_step: f64,
    pub y: f64,
    pub letter_height: f64,
    pub thickness: f64,
    pub material: f64,
    pub color: Rgb,
}

pub fn add_arc_lettering(mesh: &mut MeshBuilder, text: &str, lettering: ArcLettering) {
    let ArcLettering { center, radius, mid_angle, angle_step, y, letter_height, thickness, material, color } = lettering;
    let last = text.chars().count() as f64 - 1.0;
    let from_angle = mid_angle - angle_step * last / 2.0;
    let to_angle = mid_angle + angle_step * last / 2.0;
    for (i, letter) in text.chars().rev().enumerate() {
        turn_to_arc_point(mesh, center, radius, from_angle + (to_angle - from_angle) * (i as f64 / last));
        let advance = 1.9 * letter_height / 3.0 + 0.2;
        add_stroke_text(mesh, &letter.to_string(), 0.0, y, 0.0, letter_height, advance, thickness, material, color, 1.0);
    }
}
