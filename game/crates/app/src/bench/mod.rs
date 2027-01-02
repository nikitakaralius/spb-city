//! Замер: один и тот же проезд у всех, иначе числа не сравнить. Путь тот же, что у `?bench` старой игры.

mod report;
mod route;

pub use report::{Gauge, Machine, Report};
pub use route::{Leg, ROUTE_SECONDS, Shot, shot_at};
