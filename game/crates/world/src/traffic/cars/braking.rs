//! Торможение перед перекрёстком и светофором.

use shared::js::{max, min};

use super::driver::{NO_LIMIT, Pace, Scene};
use super::junctions::Crossers;
use super::obstacles::stop_acceleration;
use super::{TrafficCar, Waiting};
use crate::traffic::lights::{LIGHT_PERIOD, Light, light_at};

/// Торможение перед перекрёстком, на проезд которого ещё нет разрешения.
fn junction_acceleration(car: &mut TrafficCar, pace: &Pace, time: f64) -> f64 {
    let Some(junction) = &car.next_junction else { return NO_LIMIT };
    let (is_red, distance) = (junction.is_red, junction.distance);
    let has_line = junction.green_phase.is_some() && junction.line < distance;
    let stop_distance = if has_line { junction.line } else { distance - 0.4 };
    let mut accel = NO_LIMIT;
    if is_red && stop_distance > 7.0 && car.speed > 3.0 {
        let seconds_to_green = ((junction.green_phase.unwrap_or(0.0) - (time / LIGHT_PERIOD) % 1.0 + 2.56) % 1.0) * LIGHT_PERIOD;
        let glide_speed = max(3.0, stop_distance / max(1.0, seconds_to_green));
        if car.speed > glide_speed {
            accel = min(accel, max(-1.7, (glide_speed - car.speed) * 0.6 - 0.3));
        }
    }
    if car.speed * car.speed < 2.0 * 7.5 * max(0.3, stop_distance) || car.speed < 2.0 {
        accel = min(accel, stop_acceleration(car, pace, stop_distance, 0.5));
        if stop_distance < 14.0 {
            car.is_waiting_light = is_red;
        }
    } else if is_red || distance > 0.0 {
        accel = min(accel, -6.5);
    }
    accel
}

/// Торможение перед стоп-линиями маршрута на красный и жёлтый.
fn stop_line_acceleration(scene: &Scene<'_>, car: &mut TrafficCar, pace: &Pace, crossers: &mut Crossers) -> f64 {
    let mut accel = NO_LIMIT;
    if car.is_jammed {
        return accel;
    }
    let mut base = -car.route_distance - car.half_length;
    let junction_line = car.next_junction.as_ref().map_or(f64::INFINITY, |junction| junction.line - 0.1);
    for index in 0..car.route.len() {
        let path_id = car.route[index];
        let path = scene.streets.path(path_id);
        for line in &path.stop_lines {
            let gap = base + line.at;
            if gap < -0.6 || gap > 45.0 || gap >= junction_line {
                continue;
            }
            let light = light_at(scene.time, line.phase);
            if light == Light::Green {
                continue;
            }
            let grant = car.grants.iter().find(|grant| grant.crossing.contains(&path_id) || grant.approach == Some(path_id));
            if let Some(crossing) = grant.map(|grant| grant.crossing.clone()) {
                let is_inside = crossing.contains(&car.path)
                    || (car.grants.iter().any(|grant| grant.crossing.contains(&car.path)) && line.at < car.half_length * 2.0 + 3.0);
                let is_too_late = gap < if car.speed < 1.0 { -0.3 } else { 0.5 } || car.speed * car.speed > max(1.0, 2.0 * 4.1 * gap);
                if is_too_late || is_inside {
                    continue;
                }
                crossers.revoke(car, &crossing);
                accel = min(accel, stop_acceleration(car, pace, gap, 0.5));
            } else if car.speed * car.speed < 2.0 * light.braking() * max(0.1, gap) {
                accel = min(accel, stop_acceleration(car, pace, gap, 0.5));
                if gap < 14.0 {
                    car.is_waiting_light = true;
                }
            }
        }
        base += path.length;
        if base > 50.0 {
            break;
        }
    }
    accel
}

/// Как тормозить перед перекрёстком и светофором.
pub(super) fn junction_braking(scene: &Scene<'_>, car: &mut TrafficCar, pace: &Pace, crossers: &mut Crossers) -> f64 {
    if !pace.is_motorcade {
        let at_junction = junction_acceleration(car, pace, scene.time);
        return min(at_junction, stop_line_acceleration(scene, car, pace, crossers));
    }
    match &car.next_junction {
        Some(junction) if matches!(car.waiting, Waiting::Busy(_)) && car.speed * car.speed < 14.0 * max(0.3, junction.distance) => {
            stop_acceleration(car, pace, junction.distance - 0.4, 0.5)
        }
        _ => NO_LIMIT,
    }
}
