//! Машины на улицах: где их сколько, где они паркуются и как работают светофоры.

mod density;
mod parking;
mod signals;

pub use density::{CityUsage, TileUsage, road_mid_point};
pub use parking::{ParkingSides, parking_sides};
pub use signals::{RoadStop, SignalPost, TrafficSignals};
