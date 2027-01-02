//! Машины на стоянках вдоль улиц и вагоны на запасных путях.

mod parked_trains;
mod parking;

pub use parked_trains::PARKED_RAIL_CARS;
pub use parking::parking_occupancy;
