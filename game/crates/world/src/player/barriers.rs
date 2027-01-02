use city::tiles::Parapet;
use shared::js::{cos, max, min, sin};

/// С какой высоты до верха парапета на него уже можно встать.
const STEP_OVER: f64 = 0.42;

/// Корпус судна на воде.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hull {
    pub x: f64,
    pub y: f64,
    pub heading: f64,
    pub half_length: f64,
    pub half_width: f64,
}

/// Место у парапета.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OnParapet {
    /// Высота парапета под ногами, если игрок на нём стоит.
    pub top: Option<f64>,
    pub at: [f64; 2],
}

/// Не пускает сквозь парапеты набережных.
pub fn resolve_parapets(parapets: &[Parapet], at: [f64; 2], radius: f64, feet: f64) -> OnParapet {
    let mut result = OnParapet { top: None, at };
    for parapet in parapets {
        let Parapet { from, to, thickness, height, normal } = *parapet;
        let [x, y] = result.at;
        if min(from[0], to[0]) > x + 1.2 || max(from[0], to[0]) < x - 1.2 || min(from[1], to[1]) > y + 1.2 || max(from[1], to[1]) < y - 1.2
        {
            continue;
        }
        let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
        let length = (dx * dx + dy * dy).sqrt();
        let along = ((x - from[0]) * dx + (y - from[1]) * dy) / length;
        if along < -0.2 || along > length + 0.2 {
            continue;
        }
        let side = (x - from[0]) * normal[0] + (y - from[1]) * normal[1];
        if side > radius || side < -thickness - radius {
            continue;
        }
        if feet > height - STEP_OVER {
            if side > -thickness - radius * 0.45 && side < radius * 0.45 && height > result.top.unwrap_or(-1.0) {
                result.top = Some(height);
            }
        } else {
            let target = if side < -thickness / 2.0 { -thickness - radius } else { radius };
            result.at = [x + normal[0] * (target - side), y + normal[1] * (target - side)];
        }
    }
    result
}

/// Выталкивает из корпусов судов.
pub fn push_out_of_hulls(hulls: &[Hull], [mut x, mut y]: [f64; 2], radius: f64) -> [f64; 2] {
    for hull in hulls {
        let (dx, dy) = (x - hull.x, y - hull.y);
        let (sin, cos) = (sin(hull.heading), cos(hull.heading));
        let (along, across) = (dx * sin + dy * cos, dx * cos - dy * sin);
        let (half_length, half_width) = (hull.half_length + radius, hull.half_width + radius);
        if along.abs() > half_length || across.abs() > half_width {
            continue;
        }
        let edge = |offset: f64, half: f64| if offset < 0.0 { -half } else { half };
        let (along, across) = if half_length - along.abs() < half_width - across.abs() {
            (edge(along, half_length), across)
        } else {
            (along, edge(across, half_width))
        };
        x = hull.x + sin * along + cos * across;
        y = hull.y + cos * along - sin * across;
    }
    [x, y]
}
