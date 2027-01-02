//! Катер: качка на волне, берега, суда, поиск места на воде.

mod hull;
mod shore;
mod spots;
mod spray;
mod steering;

pub use hull::BoatBody;
pub use spots::{BoatSpot, find_boat_spot, water_place_name};
pub use steering::Boat;
