//! Суда: качаются на волне, «Метеор» встаёт на крылья, на лодках машут вёслами.

use std::f64::consts::PI;

use shared::js::{clamp, cos, min, sin};

use super::frame::DrawFrame;
use super::pools::VehicleCopy;
use crate::traffic::models::VehicleKind;
use crate::traffic::ships::{Ship, ShipKind};

/// Вода под судами.
#[derive(Clone, Copy)]
pub struct WaterLook<'a> {
    pub level: f64,
    /// Высота волны над уровнем воды в точке.
    pub wave_height: &'a dyn Fn(f64, f64) -> f64,
}

impl DrawFrame<'_> {
    pub fn push_boats(&mut self, boats: &mut [Ship], water: WaterLook<'_>, is_moored: bool) {
        for boat in boats {
            let distance = self.distance(boat.x, boat.y);
            let is_rowboat = boat.kind == ShipKind::Rowboat;
            let is_laid_up = is_moored && self.is_winter && matches!(boat.kind, ShipKind::Excursion | ShipKind::Sailboat);
            if distance <= 4_000_000.0 && !is_laid_up && !(is_rowboat && distance > 400_000.0) {
                self.push_boat(boat, water, is_moored, distance);
            }
        }
    }

    fn push_boat(&mut self, boat: &mut Ship, water: WaterLook<'_>, is_moored: bool, distance: f64) {
        let spec = boat.kind.spec();
        let (dx, dy) = (sin(boat.heading), cos(boat.heading));
        let probe = min(spec.hull_length * 0.35, 9.0);
        let wave = |x, y| (water.wave_height)(x, y);
        let bow = wave(boat.x + dx * probe, boat.y + dy * probe);
        let stern = wave(boat.x - dx * probe, boat.y - dy * probe);
        let right = wave(boat.x + dy * spec.half_width, boat.y - dx * spec.half_width);
        let left = wave(boat.x - dy * spec.half_width, boat.y + dx * spec.half_width);
        let height = water.level + 0.04 + (bow + stern + right + left) * 0.16;
        let is_hydrofoil = boat.kind == ShipKind::Hydrofoil;
        let dip = if is_hydrofoil { 1.0 - clamp(boat.speed / 11.0, 0.0, 1.0) } else { 0.0 };
        if boat.kind == ShipKind::Rowboat && distance < 40000.0 {
            self.push_oars(boat, height, [dx, dy], distance);
        }
        let model = if is_moored && boat.kind == ShipKind::Sailboat { VehicleKind::MooredSailboat } else { boat.kind.model() };
        self.push(&VehicleCopy {
            kind: model,
            x: boat.x,
            y: boat.y,
            height: height - dip * 1.05,
            yaw: boat.heading,
            scale: [1.0; 3],
            paint: boat.color_seed,
            steer: 0.0,
            pitch: (-(bow - stern) / probe) * 0.3 - if is_hydrofoil { (1.0 - dip) * 0.012 } else { 0.0 },
            lean: ((left - right) / spec.half_width) * 0.16 - boat.roll,
            lights: if is_moored && self.is_winter { 18 } else { 10 },
            distance,
            detail_distance: self.distances.near * 7.0,
        });
    }

    fn push_oars(&mut self, boat: &mut Ship, hull_height: f64, [dx, dy]: [f64; 2], distance: f64) {
        boat.oar_phase += self.dt * (0.9 + boat.speed * 0.9);
        let swing = 0.62 * cos(boat.oar_phase);
        let tilt = 0.1 + 0.13 * sin(boat.oar_phase);
        for along in [0.72, -0.43] {
            for side in [1.0, -1.0] {
                self.push(&VehicleCopy {
                    kind: VehicleKind::Oar,
                    x: boat.x + dx * along + dy * side * 0.84,
                    y: boat.y + dy * along - dx * side * 0.84,
                    height: hull_height + 0.62,
                    yaw: boat.heading + if side > 0.0 { 0.0 } else { PI } + side * swing,
                    scale: [1.0; 3],
                    paint: boat.color_seed,
                    steer: 0.0,
                    pitch: 0.0,
                    lean: tilt,
                    lights: 0,
                    distance,
                    detail_distance: 1e9,
                });
            }
        }
    }
}
