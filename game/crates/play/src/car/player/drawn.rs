use world::physics::driving::CabinPose;
use world::physics::standing::StandingCars;
use world::traffic::close_cars::OwnBody;
use world::traffic::drawing::{CarLook, DrawnCar, PlayerCarDrawing};
use world::traffic::models::VehicleKind;

use super::{PlayerCar, TurnSignal};
use crate::car::obstacles::AXLES;

impl TurnSignal {
    /// Число поворотника в общих таблицах машин.
    pub fn flag(self) -> u32 {
        match self {
            Self::Off => 0,
            Self::Left => 4,
            Self::Right => 2,
        }
    }
}

impl PlayerCar {
    /// Свои огни и тень в потоке. Кузова там нет: его рисует [`Self::own_body`]. `look` живёт между кадрами.
    pub fn drawing<'a>(&self, look: &'a mut CarLook) -> Option<PlayerCarDrawing<'a>> {
        if !self.own.is_driving {
            return None;
        }
        let state = &self.state;
        look.steer_angle = state.steer_angle;
        look.brake_light = f64::from(u8::from(state.is_braking));
        look.turn_signal = self.turn_signal.flag();
        let scale = self.car.garage.exterior(self.own.color_seed);
        let car = DrawnCar {
            x: state.x,
            y: state.y,
            z: state.ground - AXLES,
            yaw: state.heading,
            pitch: 0.0,
            speed: state.speed.abs(),
            kind: VehicleKind::Classic,
            color_seed: self.own.color_seed,
            scale: [scale.height, scale.length, scale.width],
            is_body_hidden: true,
            lights: 0,
            bus: None,
        };
        Some(PlayerCarDrawing { car, look })
    }

    /// Кузов для `CloseView::own`: за рулём или стоит рядом. `time`: часы шейдеров, по ним мигает поворотник.
    pub fn own_body(&self, standing: &StandingCars, time: f64) -> Option<OwnBody<'_>> {
        if self.own.is_driving {
            return Some(OwnBody::Driven { car: &self.state, spin: self.car.garage.spin, turn_signal: self.turn_signal.flag(), time });
        }
        let car = self.own.parked.and_then(|id| standing.get(id)).filter(|car| car.is_shown)?;
        let place = CabinPose { x: car.x, y: car.y, yaw: car.yaw, height: car.z };
        Some(OwnBody::Parked { place, slope_pitch: self.state.slope_pitch, slope_roll: self.state.slope_roll })
    }
}
