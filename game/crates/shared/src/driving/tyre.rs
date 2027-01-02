//! Силы шины по Magic Formula. Перенос `Tire.js` из DriftGang, MIT, Copyright (c) 2026 DriftGang.
//! Текст лицензии в `licenses/drift-gang.txt`, исходная версия 9fa67529ca9e817d16bc18d4d3ab55be4466d08b.
//! Здесь только то, чем пользуется игра: без нагрева, развала и самовыравнивания.

use crate::js;

/// Коэффициенты Magic Formula.
struct Curve {
    b: f64,
    c: f64,
    e: f64,
}

const FRONT_LATERAL: Curve = Curve { b: 10.0, c: 1.3, e: 0.97 };
const REAR_LATERAL: Curve = Curve { b: 8.0, c: 1.4, e: 0.92 };
const LONGITUDINAL: Curve = Curve { b: 10.0, c: 1.65, e: 0.97 };

/// Угол увода с наибольшей боковой силой, радианы.
pub const ALPHA_PEAK: f64 = 0.105;
/// Проскальзывание с наибольшей продольной силой.
pub const KAPPA_PEAK: f64 = 0.10;

const LOAD_SENSITIVITY: f64 = 0.85;
const STATIC_LOAD: f64 = 3200.0;

/// Наибольшая сила: с нагрузкой растёт медленнее, чем сама нагрузка.
fn peak_force(friction: f64, load: f64) -> f64 {
    friction * load * js::pow(load / STATIC_LOAD, LOAD_SENSITIVITY - 1.0)
}

impl Curve {
    fn force(&self, slip: f64, peak: f64) -> f64 {
        let stiff = self.b * slip;
        let inner = stiff - self.e * (stiff - js::atan(stiff));
        peak * js::sin(self.c * js::atan(inner))
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct TyreForces {
    pub along: f64,
    pub across: f64,
}

/// Силы при одновременном уводе и проскальзывании, ньютоны. `drift_bias`: сколько тяги задняя ось сохраняет в ущерб боковой силе.
pub fn combined_slip_forces(slip_angle: f64, slip_ratio: f64, friction: f64, load: f64, is_rear: bool, drift_bias: f64) -> TyreForces {
    if load <= 0.0 {
        return TyreForces::default();
    }
    let peak = peak_force(friction, load);
    let along = LONGITUDINAL.force(slip_ratio, peak);
    let across = -(if is_rear { REAR_LATERAL } else { FRONT_LATERAL }).force(slip_angle, peak);
    let (angle_part, ratio_part) = (slip_angle / ALPHA_PEAK, slip_ratio / KAPPA_PEAK);
    if (angle_part * angle_part + ratio_part * ratio_part).sqrt() < 1.0 {
        return TyreForces { along, across };
    }
    let total = (along * along + across * across).sqrt();
    if total <= 1e-6 {
        return TyreForces::default();
    }
    let scale = js::min(1.0, peak / total);
    let mut forces = TyreForces { along: along * scale, across: across * scale };
    if is_rear && slip_ratio.abs() > KAPPA_PEAK {
        let excess = js::min(1.0, (slip_ratio.abs() - KAPPA_PEAK) / KAPPA_PEAK);
        forces.along *= 1.0 + drift_bias * excess;
        forces.across *= 1.0 - drift_bias * excess;
        let total = (forces.along * forces.along + forces.across * forces.across).sqrt();
        if total > peak {
            let scale = peak / total;
            forces.along *= scale;
            forces.across *= scale;
        }
    }
    forces
}
