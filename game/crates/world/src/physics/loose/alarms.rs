//! Сигнализация стоящих машин, в которые что-то прилетело.

use render::particles::Puff;
use shared::math::Vec3;

use super::street::{PlayerBody, StreetEvent, StreetNews, StreetSound};
use crate::physics::rigid::KinematicVehicle;

const MAX_ALARMS: usize = 4;
const SIGNALS: u32 = 16;

#[derive(Clone, Copy, Debug)]
struct Alarm {
    car: KinematicVehicle,
    signals: u32,
    timer: f64,
}

#[derive(Clone, Debug, Default)]
pub(super) struct CarAlarms {
    alarms: Vec<Alarm>,
    was_announced: bool,
}

impl CarAlarms {
    /// В точку что-то ударило: если там стоит пустая машина, она запищит.
    pub fn disturb(&mut self, x: f64, z: f64, vehicles: &[KinematicVehicle], events: &mut Vec<StreetEvent>) {
        let is_here = |car: &&KinematicVehicle| {
            let (dx, dz) = (x - car.x, z - car.z);
            let (along, across) = (dx * car.sin - dz * car.cos, dx * car.cos + dz * car.sin);
            along.abs() <= car.half_length + 0.4 && across.abs() <= car.half_width + 0.4
        };
        let Some(&car) = vehicles.iter().find(is_here) else { return };
        let is_armed = car.has_alarm && !car.is_big && car.velocity == [0.0; 2];
        if !is_armed || self.alarms.iter().any(|alarm| (alarm.car.x - car.x).abs() + (alarm.car.z - car.z).abs() < 1.0) {
            return;
        }
        if self.alarms.len() < MAX_ALARMS {
            self.alarms.push(Alarm { car, signals: 0, timer: 0.0 });
        }
        if !std::mem::replace(&mut self.was_announced, true) {
            events.push(StreetEvent::News(StreetNews::CarAlarm));
        }
    }

    pub fn step(&mut self, dt: f64, player: &PlayerBody, events: &mut Vec<StreetEvent>) {
        for index in (0..self.alarms.len()).rev() {
            let alarm = &mut self.alarms[index];
            alarm.timer -= dt;
            if alarm.timer > 0.0 {
                continue;
            }
            alarm.timer = 0.42;
            alarm.signals += 1;
            if alarm.signals > SIGNALS {
                self.alarms.remove(index);
                continue;
            }
            let (car, is_flash) = (alarm.car, alarm.signals % 2 == 1);
            let (dx, dz) = (car.x - player.x, car.z + player.y);
            let distance_sq = dx * dx + dz * dz;
            if distance_sq > 6400.0 {
                continue;
            }
            let sound = if is_flash { StreetSound::AlarmHigh } else { StreetSound::AlarmLow };
            events.push(StreetEvent::Sound { sound, volume: 0.8 / (1.0 + distance_sq / 120.0), at: [car.x, -car.z] });
            if is_flash {
                flash(&car, events);
            }
        }
    }
}

/// Вспышка всех поворотников.
fn flash(car: &KinematicVehicle, events: &mut Vec<StreetEvent>) {
    for i in 0..4 {
        let along = if i & 1 == 1 { 1.93 } else { -1.9 };
        let across = if i & 2 == 2 { 0.72 } else { -0.72 };
        for (size, alpha) in [(0.1, 0.95), (0.24, 0.13)] {
            events.push(StreetEvent::Puff(Puff {
                count: 1,
                place: Vec3::new(car.x + car.sin * along + car.cos * across, car.y + 0.68, car.z - car.cos * along + car.sin * across),
                velocity: Vec3::ZERO,
                spread: 0.0,
                size,
                life: 0.3,
                gravity: 0.0,
                color: [4.0, 1.6, 0.15],
                alpha,
            }));
        }
    }
}
