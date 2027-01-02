//! Транспорт: машины, трамваи, суда и кортеж.

pub mod cars;
pub mod close_cars;
pub mod density;
pub mod drawing;
pub mod fleet;
pub mod lanes;
pub mod lights;
pub mod models;
pub mod motorcade;
#[allow(clippy::approx_constant, reason = "углы округлены так же, как в старой игре")]
pub mod ships;
pub mod street;
pub mod streets;
pub mod trams;
pub mod wires;
