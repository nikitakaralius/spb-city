//! Шаг оружия. Корпус переваливается с ноги на ногу, руки запаздывают за ним, поэтому оружие рисует пологую восьмёрку.

use shared::js::{cos, sin};

use super::catalog::v;
use super::projection::Placing;

const SIDE_SHIFT: f64 = 0.0075;
const SIDE_ROLL: f64 = 0.021;
const SIDE_YAW: f64 = 0.011;
const SIDE_LATE: f64 = 0.35;
const ROLL_LATE: f64 = 0.7;
const YAW_LATE: f64 = 1.05;
const STEP_DROP: f64 = 0.0048;
const STEP_PUSH: f64 = 0.0028;
const STEP_NOD: f64 = 0.0075;
const STEP_LATE: f64 = 0.55;
const NOD_LATE: f64 = 1.15;
/// Ступня встаёт твёрже, чем отрывается.
const HEEL: f64 = 0.22;

/// Добавка к месту и повороту оружия. `phase` идёт вместе с ногами: каждые π ступня встаёт на землю.
/// `strength`: от 0 стоит до 1 идёт, `weight`: насколько тяжело оружие, обычный автомат 1.
pub fn stride(phase: f64, strength: f64, weight: f64) -> Placing {
    let side = |late: f64| sin(phase - late) * strength;
    let step = |late: f64| (cos(2.0 * (phase - late)) + HEEL * cos(4.0 * (phase - late))) * strength;
    Placing {
        shift: v(side(SIDE_LATE) * SIDE_SHIFT, -step(STEP_LATE / 2.0) * STEP_DROP * weight, step(STEP_LATE) * STEP_PUSH),
        turn: v(-step(NOD_LATE / 2.0) * STEP_NOD, (side(YAW_LATE) * SIDE_YAW) / weight, (-side(ROLL_LATE) * SIDE_ROLL) / weight),
    }
}
