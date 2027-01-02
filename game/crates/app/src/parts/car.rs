use crate::part::{Part, Setup};
use render::frame::OwnVehicle;

/// Машина игрока.
pub struct Car;

impl Car {
    pub fn new(_setup: &mut Setup) -> Self {
        Self
    }

    /// Машина, в которой едет игрок, для сглаживания.
    pub fn own_vehicle(&self) -> Option<OwnVehicle> {
        None
    }
}

impl Part for Car {}
