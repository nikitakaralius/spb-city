use std::f64::consts::PI;

use shared::geometry::{LatheOptions, MeshBuilder};
use shared::js::{max, min, pow, sin};

/// Башня Лахта центра
pub fn add_lakhta_tower(mesh: &mut MeshBuilder) {
    mesh.at(-7679.0, 5346.0, 10.0);
    let mut lakhta_profile = vec![];
    for i in (0..=46).map(f64::from) {
        let y = i * 10.0;
        let share = y / 462.0;
        let radius = max(0.25, 31.0 * (1.0 - pow(share, 1.75)) * (1.0 + 0.1 * sin(min(1.0, share * 2.0) * PI)));
        lakhta_profile.push([radius, y]);
    }
    lakhta_profile.push([0.1, 462.0]);
    let twist_per_meter = PI / 2.0 / 462.0;
    mesh.lathe(
        0.0,
        0.0,
        0.0,
        &lakhta_profile,
        18.0,
        [132.0, 158.0, 176.0],
        LatheOptions { twist: twist_per_meter, flat: true, ..LatheOptions::segments(5) },
    );
    mesh.lathe(
        0.0,
        0.0,
        0.0,
        &lakhta_profile.iter().map(|[radius, y]| [radius * 0.985, *y]).collect::<Vec<_>>(),
        18.0,
        [156.0, 178.0, 190.0],
        LatheOptions { start_angle: PI / 5.0, twist: twist_per_meter, flat: true, ..LatheOptions::segments(5) },
    );
    mesh.round(0.0, 0.0, 36.0);
}
