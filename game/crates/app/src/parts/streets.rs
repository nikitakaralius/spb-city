use crate::part::{Part, Setup};
use render::frame::MovingVehicle;
use render::post::VehicleTrack;

/// Поток машин, трамваи, суда и светофоры.
pub struct Streets;

impl Streets {
    pub fn new(_setup: &mut Setup) -> Self {
        Self
    }

    /// Перебирает едущие машины и вагоны для сглаживания.
    pub fn visit_vehicles(&mut self, _visit: &mut dyn FnMut(&mut VehicleTrack, &MovingVehicle)) {}
}

impl Part for Streets {}
