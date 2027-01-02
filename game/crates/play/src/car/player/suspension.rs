use shared::driving::surface::{CarPlace, follow_road};
use shared::js::{min, sin};
use shared::math::clamp;

use super::{DriveEvent, PlayerCar};
use crate::car::obstacles::CarStreet;

/// Сторона клетки, на границе которой колёса бьёт о рельсы.
const BUMP_CELL: f64 = 2.6;

impl PlayerCar {
    /// Кладёт машину на дорогу четырьмя колёсами.
    pub(super) fn follow_ground(&mut self, street: &CarStreet<'_>) {
        let car = &mut self.state;
        let place = CarPlace { x: car.x, y: car.y, heading: car.heading, ground: car.ground };
        if let Some(rest) = follow_road(place, self.car.garage.profile, |x, y, level| street.height(x, y, level)) {
            (car.ground, car.slope_pitch, car.slope_roll) = (rest.ground, rest.pitch, rest.roll);
        }
    }

    /// Трамвайные рельсы под колёсами.
    pub(super) fn feel_road_bumps(&mut self, street: &CarStreet<'_>, speed: f64, events: &mut Vec<DriveEvent>) {
        let car = &mut self.state;
        let cell = (car.x / BUMP_CELL).floor() * 7919.0 + (car.y / BUMP_CELL).floor();
        if cell == self.memory.bump_cell {
            return;
        }
        let noise = (sin(cell * 12.9898) * 43758.5453).abs() % 1.0;
        let strength = min(1.0, speed / 12.0);
        if self.memory.bump_cell != 0.0 && speed > 1.0 && street.rails.is_on_rails(car.x, car.y) {
            car.heave_speed -= 0.3 * strength;
            car.roll_speed += (((noise * 37.0) % 1.0) - 0.5) * 0.3 * strength;
            car.pitch_speed += (((noise * 91.0) % 1.0) - 0.5) * 0.14 * strength;
            events.push(DriveEvent::RailThud(strength * 0.5));
        }
        self.memory.bump_cell = cell;
    }

    /// Качает кузов на пружинах.
    pub(super) fn swing_body(&mut self, dt: f64) {
        let (car, drive) = (&mut self.state, &self.car.drive.state);
        let step = dt / 3.0;
        for _ in 0..3 {
            car.pitch_speed += ((clamp(drive.pitch, -0.09, 0.09) - car.pitch) * 95.0 - car.pitch_speed * 9.0) * step;
            car.pitch += car.pitch_speed * step;
            car.roll_speed += ((clamp(drive.roll, -0.17, 0.17) - car.roll) * 80.0 - car.roll_speed * 8.0) * step;
            car.roll += car.roll_speed * step;
            car.heave_speed += (-car.heave * 170.0 - car.heave_speed * 11.0) * step;
            car.heave = clamp(car.heave + car.heave_speed * step, -0.06, 0.05);
        }
    }
}
