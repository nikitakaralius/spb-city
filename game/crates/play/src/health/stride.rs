use shared::js::{max, min};

const WALK_SPEED: f64 = 4.2;
const STRIDE: f64 = 1.75;
const RUN_STRIDE: f64 = 0.5;

/// Частота шага. На бегу шаги шире, а не чаще: камера, звук шагов и оружие идут в одном темпе.
pub fn cadence(speed: f64) -> f64 {
    min(speed, WALK_SPEED) * STRIDE + max(0.0, speed - WALK_SPEED) * RUN_STRIDE
}
