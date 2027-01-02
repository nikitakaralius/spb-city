//! Трамваи: два вагона, их огни и искры от токоприёмника.

use shared::js::{clamp, cos, min, sin};
use shared::random::Random;

use super::frame::DrawFrame;
use super::lamps::LitVehicle;
use super::pools::VehicleCopy;
use crate::traffic::models::VehicleKind;
use crate::traffic::trams::{StreetTram, TramPlace};

/// Как трамвай выглядит сейчас.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct TramLook {
    acceleration: f64,
    previous_speed: Option<f64>,
    spark_age: Option<f64>,
    /// Ржевский «Чижик»: своя раскраска.
    is_chizhik: Option<bool>,
}

fn is_on_chizhik_line(tram: &StreetTram, place: &TramPlace) -> bool {
    place.x > 5300.0 && place.y > -2600.0 && place.y < 4600.0 && tram.color_seed < 0.6
}

impl DrawFrame<'_> {
    /// Первый вагон трамвая, в котором едет игрок, рисует сам режим поездки.
    pub fn push_tram(&mut self, tram: &mut StreetTram, look: &mut TramLook, is_ridden: bool, random: &mut dyn Random) {
        let Some(place) = tram.place else { return };
        look.is_chizhik.get_or_insert_with(|| is_on_chizhik_line(tram, &place));
        if self.dt > 0.0 {
            let change = (tram.speed - look.previous_speed.unwrap_or(tram.speed)) / self.dt;
            look.acceleration += (change - look.acceleration) * min(1.0, self.dt * 6.0);
            look.previous_speed = Some(tram.speed);
        }
        let lights = 10 + u32::from(look.acceleration < -0.4 || tram.speed < 0.2);
        for (index, kind) in [VehicleKind::TramLead, VehicleKind::TramTrailer].into_iter().enumerate() {
            self.push_section(tram, look, index, kind, lights, is_ridden && index == 0, random);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn push_section(
        &mut self,
        tram: &mut StreetTram,
        look: &mut TramLook,
        index: usize,
        kind: VehicleKind,
        lights: u32,
        is_hidden: bool,
        random: &mut dyn Random,
    ) {
        let Some(place) = tram.place else { return };
        let section = place.sections[index];
        let rails = tram.height.unwrap_or(0.0);
        let distance = self.distance(section.x, section.y);
        let height = rails + 0.06;
        if !is_hidden {
            let rocking = sin(tram.path_distance * 0.9 + index as f64 * 2.0) * 0.006 * min(1.0, tram.speed / 5.0);
            self.push(&VehicleCopy {
                kind,
                x: section.x,
                y: section.y,
                height,
                yaw: section.yaw,
                scale: [if look.is_chizhik == Some(true) { 1.002 } else { 1.0 }, 1.0, 1.0],
                paint: tram.color_seed,
                steer: 0.0,
                pitch: clamp(-look.acceleration * 0.004, -0.01, 0.015),
                lean: rocking,
                lights,
                distance,
                detail_distance: self.distances.near * 4.0,
            });
        }
        self.push_lights(&LitVehicle {
            kind,
            x: section.x,
            y: section.y,
            height,
            yaw: section.yaw,
            width_scale: 1.0,
            length_scale: 1.0,
            flags: lights,
            speed: tram.speed,
            color_seed: tram.color_seed,
        });
        if index == 0 && distance < 60000.0 {
            self.throw_tram_sparks(tram, look, random);
        }
    }

    /// Расстояние до искры старая игра вычитает из расстояния до остановки сбоку, пассажиры это видят.
    fn throw_tram_sparks(&mut self, tram: &mut StreetTram, look: &mut TramLook, random: &mut dyn Random) {
        let Some(place) = tram.place else { return };
        let section = place.sections[0];
        if tram.speed > 1.0 {
            let left = tram.stop_side_distance.unwrap_or(20.0) - tram.speed * self.dt;
            tram.stop_side_distance = Some(left);
            if left < 0.0 {
                tram.stop_side_distance = Some(25.0 + random.unit() * 70.0);
                look.spark_age = Some(0.0);
            }
        }
        if let Some(age) = look.spark_age.filter(|age| *age < 1.0) {
            let age = age + self.dt * 2.1;
            look.spark_age = Some(age);
            let (x, y) = (section.x - sin(section.yaw) * 0.2, section.y - cos(section.yaw) * 0.2);
            self.push_spark([x, y, tram.height.unwrap_or(0.0) + 5.68], age, tram.color_seed * 50.0 + 1.0);
        }
    }
}
