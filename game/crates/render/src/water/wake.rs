use shared::js;

/// Судно, от которого расходятся волны.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WakeBoat {
    pub x: f64,
    pub y: f64,
    pub heading: f64,
    pub speed: f64,
}

/// Высота волн от катеров в точке.
pub fn wake_height(boats: &[WakeBoat], x: f64, y: f64) -> f64 {
    let mut height = 0.0;
    for boat in boats {
        let (dx, dy) = (x - boat.x, y - boat.y);
        if dx.abs() > 90.0 || dy.abs() > 90.0 || boat.speed.is_nan() || boat.speed <= 0.6 {
            continue;
        }
        let (sin, cos) = (js::sin(boat.heading), js::cos(boat.heading));
        let behind = -(dx * sin + dy * cos) + 5.0;
        let lateral = (dx * cos - dy * sin).abs();
        if !(-3.0..=80.0).contains(&behind) {
            continue;
        }
        let strength = js::min(1.25, boat.speed / 3.6);
        let fade = js::exp(-js::max(0.0, behind) / 42.0) * strength;
        let crest = (lateral - 1.7 - js::max(0.0, behind) * 0.34) / 1.05;
        height += 0.36 * fade * (js::exp(-crest * crest) - 0.55 * js::exp(-(crest + 1.7) * (crest + 1.7)));
        if crest < 0.0 && behind > 0.0 {
            height += 0.07 * fade * js::cos(behind * 1.25);
        }
    }
    height
}
