use shared::geometry::Rgb;
use shared::js::pow;

pub const SHIP_GREY: Rgb = [176.0, 179.0, 172.0];

pub const FITTINGS_DARK: Rgb = [58.0, 58.0, 66.0];

pub const PORTHOLE_COLOR: Rgb = [34.0, 34.0, 38.0];

/// Половина ширины корпуса на этом расстоянии от середины
pub fn half_beam(along: f64) -> f64 {
    7.4 * (1.0 - pow(along.abs() / 61.5, if along > 0.0 { 4.4 } else { 5.0 }))
}
