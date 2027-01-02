//! Автобусы и троллейбусы, у которых штанги ловят провода и искрят.

use shared::js::{atan2, clamp, cos, exp, hypot, sin};
use shared::random::Random;

use super::cars::{BusRoute, DrawnCar};
use super::frame::DrawFrame;
use super::lamps::LitVehicle;
use super::look::CarLook;
use super::pools::VehicleCopy;
use crate::traffic::models::VehicleKind;
use crate::traffic::wires::{has_wires, wires_near};

impl DrawFrame<'_> {
    pub fn push_bus(&mut self, bus: &DrawnCar<'_>, route: BusRoute<'_>, look: &mut CarLook, random: &mut dyn Random) {
        let distance = self.distance(bus.x, bus.y);
        let is_trolleybus = *look.is_trolleybus.get_or_insert_with(|| has_wires(route.road) && bus.color_seed < 0.5);
        let kind = if is_trolleybus { VehicleKind::Trolleybus } else { VehicleKind::Bus };
        let height = bus.z + 0.05;
        self.push(&VehicleCopy {
            kind,
            x: bus.x,
            y: bus.y,
            height: height + clamp(look.sway[4], -0.04, 0.03),
            yaw: bus.yaw,
            scale: [1.0; 3],
            paint: look.wheels.pack(bus.x, bus.y, bus.yaw, bus.color_seed),
            steer: -look.steer_angle,
            pitch: look.sway[0] - bus.pitch,
            lean: -look.sway[2],
            lights: bus.lights,
            distance,
            detail_distance: self.distances.near * 4.0,
        });
        self.push_lights(&LitVehicle {
            kind,
            x: bus.x,
            y: bus.y,
            height,
            yaw: bus.yaw,
            width_scale: 1.0,
            length_scale: 1.0,
            flags: bus.lights,
            speed: bus.speed,
            color_seed: bus.color_seed,
        });
        if is_trolleybus && distance <= 40000.0 {
            self.push_poles(bus, route, look, height + 3.42, distance, random);
        }
    }

    fn push_poles(
        &mut self,
        bus: &DrawnCar<'_>,
        route: BusRoute<'_>,
        look: &mut CarLook,
        base_height: f64,
        distance: f64,
        random: &mut dyn Random,
    ) {
        let (sin_yaw, cos_yaw) = (sin(bus.yaw), cos(bus.yaw));
        let (right_x, right_y) = (-cos_yaw, sin_yaw);
        let (base_x, base_y) = (bus.x - sin_yaw * 0.6, bus.y - cos_yaw * 0.6);
        let wires = wires_near(route.road, base_x - sin_yaw * 5.2, base_y - cos_yaw * 5.2);
        let blend = 1.0 - exp(-self.dt * if wires.is_some() { 9.0 } else { 4.0 });
        let mut poles = look.poles.unwrap_or([[0.3, -5.2, 0.35], [-0.3, -5.2, 0.35]]);
        for (index, pole) in poles.iter_mut().enumerate() {
            let side = if index == 0 { 1.0 } else { -1.0 };
            let target = match wires {
                Some(wires) => {
                    let [wire_x, wire_y] = wires.side;
                    let wire_side = if wire_x * right_x + wire_y * right_y > 0.0 { side } else { -side };
                    let dx = wires.x + wire_x * wire_side - base_x;
                    let dy = wires.y + wire_y * wire_side - base_y;
                    [dx * right_x + dy * right_y, dx * sin_yaw + dy * cos_yaw, wires.height - base_height]
                }
                None => [side * 0.32, -5.2, 0.3],
            };
            for (value, target) in pole.iter_mut().zip(target) {
                *value += (target - *value) * blend;
            }
            let [aside, along, rise] = *pole;
            let (foot_x, foot_y) = (base_x + right_x * side * 0.3, base_y + right_y * side * 0.3);
            let tip_x = base_x + right_x * aside + sin_yaw * along;
            let tip_y = base_y + right_y * aside + cos_yaw * along;
            self.push(&VehicleCopy {
                kind: VehicleKind::TrolleyPole,
                x: foot_x,
                y: foot_y,
                height: base_height,
                yaw: atan2(tip_x - foot_x, tip_y - foot_y),
                scale: [1.0, rise, hypot(&[tip_x - foot_x, tip_y - foot_y])],
                paint: bus.color_seed % 1.0,
                steer: 0.0,
                pitch: 0.0,
                lean: 0.0,
                lights: 2,
                distance,
                detail_distance: 1600.0,
            });
            if index == 0 {
                self.throw_bus_sparks(bus, route.id, look, wires.is_some(), [tip_x, tip_y, base_height + rise], random);
            }
        }
        look.poles = Some(poles);
    }

    fn throw_bus_sparks(
        &mut self,
        bus: &DrawnCar<'_>,
        id: u32,
        look: &mut CarLook,
        has_wire: bool,
        tip: [f64; 3],
        random: &mut dyn Random,
    ) {
        if has_wire && bus.speed > 1.0 {
            let left = look.spark_distance.unwrap_or(12.0) - bus.speed * self.dt;
            look.spark_distance = Some(left);
            if left < 0.0 {
                look.spark_distance = Some(14.0 + random.unit() * 46.0);
                look.spark_age = Some(0.0);
            }
        }
        if let Some(age) = look.spark_age.filter(|age| *age < 1.0) {
            let age = age + self.dt * 2.1;
            look.spark_age = Some(age);
            self.push_spark(tip, age, f64::from(id));
        }
    }
}
