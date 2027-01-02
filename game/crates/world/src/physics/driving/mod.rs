//! Машина за рулём которой игрок: её состояние, гараж и люди в салоне.

mod cabin;
mod car_state;
mod garage;

pub use cabin::{CABINS, CabinPose, Crew, LABELS, OFFLINE, Occupant, Seat, Seated, Sphere, VOLUMES, seat_occupant, seat_of};
pub use car_state::{CAR_TOP_SPEED, CarState};
pub use garage::{Garage, NewVehicle, WheelSpin};
