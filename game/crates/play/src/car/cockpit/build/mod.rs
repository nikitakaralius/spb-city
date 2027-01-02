//! Салон и капот «Классики» глазами водителя, по частям.

mod colors;
mod console;
mod dashboard;
mod doors;
mod exterior;
mod floor;
mod front_seat;
mod instruments;
mod mesh;
mod rear;
mod roof;
mod steering;
mod trinkets;

pub use mesh::{CockpitMesh, Part};

use super::atlas::Sign;

/// Руль: середина и наклон.
pub(super) const STEERING_WHEEL: [f64; 3] = [-0.36, 0.8, -0.075];
pub(super) const STEERING_WHEEL_TILT: f64 = 0.45;
pub(super) const INSTRUMENT_PANEL: [f64; 3] = [-0.36, 0.888, -0.425];
pub(super) const INSTRUMENT_PANEL_TILT: f64 = 0.3;
/// Шкалы на щитке: скорость, обороты, топливо, температура. Место и радиус.
pub(super) const GAUGES: [[f64; 3]; 4] = [[-0.118, 0.0, 0.066], [0.118, 0.0, 0.066], [0.0, 0.035, 0.027], [0.0, -0.036, 0.027]];
pub(super) const REAR_MIRROR: [f64; 3] = [0.0, 1.238, -0.21];

pub fn cockpit_mesh() -> CockpitMesh {
    let mut mesh = CockpitMesh::default();
    let steps: [fn(&mut CockpitMesh); 25] = [
        exterior::add_hood,
        exterior::add_wipers,
        exterior::add_side_mirrors,
        roof::add_windshield_pillars,
        roof::add_headliner,
        roof::add_sun_visors,
        roof::add_rear_mirror,
        dashboard::add_dashboard,
        instruments::add_instrument_panel,
        console::add_air_vents,
        console::add_radio_panel,
        console::add_glovebox,
        console::add_tunnel,
        console::add_gear_lever,
        console::add_handbrake,
        steering::add_steering_wheel,
        steering::add_steering_column,
        doors::add_doors,
        floor::add_floor,
        front_seat::add_front_seats,
        rear::add_headrests,
        rear::add_rear_seat,
        rear::add_rear_shelf,
        trinkets::add_seat_belt,
        trinkets::add_dashboard_clutter,
    ];
    steps.into_iter().for_each(|add| add(&mut mesh));
    trinkets::add_air_freshener(&mut mesh);
    mesh
}

/// Лобовое стекло, по которому течёт дождь: углы и их место на стекле в метрах.
pub fn windshield_glass() -> ([[f32; 3]; 4], [[f32; 2]; 4]) {
    let corners = [(0.915, -1.0), (0.915, 1.0), (1.325, 1.0), (1.325, -1.0)];
    let x = |y: f64, side: f64| side * (0.655 - (y - 0.92) * 0.27);
    (
        corners.map(|(y, side)| [x(y, side), y, -0.672 + (y - 0.92) * 1.2].map(|value| value as f32)),
        corners.map(|(y, side)| [x(y, side), (y - 0.913) * f64::sqrt(1.0 + 1.44)].map(|value| value as f32)),
    )
}
