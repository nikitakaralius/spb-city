//! Движение одной птицы: ходьба, взлёт, круги над местом и посадка.

use shared::js;
use shared::math::clamp;

use super::{Bird, Flock, Species};
use crate::physics::loose::street::Street;

fn squared_length(x: f64, y: f64) -> f64 {
    x * x + y * y
}

impl Bird {
    fn walk(&mut self, flock: &Flock, dt: f64, clock: f64) {
        self.wing_open = js::max(0.0, self.wing_open - dt * 5.0);
        self.roll = 0.0;
        let seed = self.seed;
        if flock.species == Species::Gull || flock.is_perched {
            self.pitch = 0.1;
        } else if js::sin(clock * 0.45 + seed * 40.0) > 0.25 {
            self.heading += js::sin(clock * 0.9 + seed * 70.0) * dt * 1.5;
            let next = [self.at[0] + js::sin(self.heading) * 0.32 * dt, self.at[1] + js::cos(self.heading) * 0.32 * dt];
            if squared_length(next[0] - flock.at[0], next[1] - flock.at[1]) < 12.0 {
                self.at = next;
            } else {
                self.heading += dt * 3.0;
            }
            self.pitch = 0.12 + 0.1 * js::sin(clock * 9.0 + seed * 9.0);
        } else {
            let peck = js::max(0.0, js::sin(clock * 5.2 + seed * 60.0));
            self.pitch = -0.75 * (peck * peck);
        }
    }

    /// Ускорение прочь от угрозы: на восток, вверх, на север.
    fn fly_away(&self) -> [f64; 3] {
        let [x, y] = self.away;
        let length = js::or((x * x + y * y).sqrt(), 1.0);
        let jitter = (self.seed - 0.5) * 1.5;
        let east = x / length + (y / length) * jitter;
        let north = y / length - (x / length) * jitter;
        [east * 15.0, if self.species == Species::Gull { 11.0 } else { 13.0 }, north * 15.0]
    }

    /// Ускорение к месту посадки; None: уже села.
    fn approach(&mut self) -> Option<[f64; 3]> {
        let target = self.target;
        let (dx, dy, rise) = (target.at[0] - self.at[0], target.at[1] - self.at[1], target.height + 0.02 - self.height);
        let distance = (dx * dx + dy * dy).sqrt();
        let speed = js::min(9.0, 0.5 + distance * 1.15);
        let climb = rise + js::min(5.0, js::max(0.0, distance - 1.2) * 0.35);
        if (distance < 0.12 && rise.abs() < 0.12) || (distance < 0.4 && self.flight_time > 25.0) {
            self.is_flying = false;
            self.is_landing = false;
            self.sit_at(target);
            self.velocity = [0.0; 3];
            self.wing_open = 1.0;
            return None;
        }
        let [vx, vy, vz] = self.velocity;
        Some([
            ((dx / (distance + 0.01)) * speed - vx) * 3.4,
            clamp((climb * 2.0 - vy) * 3.6, -16.0, 14.0),
            ((dy / (distance + 0.01)) * speed - vz) * 3.4,
        ])
    }

    fn circle(&self, flock: &Flock, clock: f64) -> [f64; 3] {
        let (rx, ry) = (self.at[0] - flock.orbit[0], self.at[1] - flock.orbit[1]);
        let radius = js::or((rx * rx + ry * ry).sqrt(), 1.0);
        let wanted = 11.0 + self.seed * 7.0;
        let east = (-ry / radius) * flock.turn * 9.5 - (rx / radius) * (radius - wanted) * 0.9;
        let north = (rx / radius) * flock.turn * 9.5 - (ry / radius) * (radius - wanted) * 0.9;
        let height = 9.0 + self.seed * 4.0 + js::sin(clock * 0.9 + self.seed * 9.0) * 1.5;
        let [vx, vy, vz] = self.velocity;
        [(east - vx) * 2.2, clamp((height - self.height) * 1.6 - vy * 1.8, -7.0, 9.0), (north - vz) * 2.2]
    }

    fn turn_along_flight(&mut self, dt: f64) {
        let [vx, _, vz] = self.velocity;
        if (vx * vx + vz * vz).sqrt() > 0.6 {
            let turn = js::atan2(vx, vz) - self.heading;
            let turn = js::atan2(js::sin(turn), js::cos(turn));
            self.heading += turn * js::min(1.0, dt * 7.0);
            self.roll += (clamp(-turn * 1.5, -0.9, 0.9) - self.roll) * js::min(1.0, dt * 5.0);
        }
    }

    fn avoid_walls(&mut self, flock: &mut Flock, dt: f64, street: &dyn Street) {
        if self.is_landing || self.flight_time <= 0.4 || self.height >= 18.0 {
            return;
        }
        self.wall_check -= dt;
        if self.wall_check < 0.0 {
            self.wall_check = 0.25;
            let [vx, _, vz] = &mut self.velocity;
            if street.is_inside_building(self.at[0] + *vx * 0.7, self.at[1] + *vz * 0.7) {
                flock.turn *= -1.0;
                *vx *= -0.2;
                *vz *= -0.2;
                self.velocity[1] += 2.0;
            }
        }
    }

    fn flap(&mut self, dt: f64, clock: f64) {
        let target = self.target.at;
        let is_close = self.is_landing && squared_length(target[0] - self.at[0], target[1] - self.at[1]) < 9.0;
        let climb = self.velocity[1];
        self.pitch += (if is_close { 0.75 } else { clamp(climb * 0.09, -0.4, 0.6) } - self.pitch) * js::min(1.0, dt * 6.0);
        self.wing_open = js::min(1.0, self.wing_open + dt * 8.0);
        let strength = if self.flight_time < 1.2 || is_close {
            1.0
        } else if climb > 0.4 {
            0.8
        } else {
            0.28 + 0.4 * js::max(0.0, js::sin(clock * 0.8 + self.seed * 20.0))
        };
        self.flap_strength += (strength - self.flap_strength) * js::min(1.0, dt * 5.0);
        let pace = if self.species == Species::Gull { 17.0 } else { 30.0 };
        self.flap_phase += dt * pace * (0.55 + 0.45 * self.flap_strength);
    }

    /// Двигает птицу и отвечает, насколько раскрыты крылья.
    pub(super) fn step(&mut self, flock: &mut Flock, dt: f64, clock: f64, street: &dyn Street) -> f64 {
        if !self.is_flying {
            self.walk(flock, dt, clock);
            return self.wing_open;
        }
        self.takeoff_delay -= dt;
        if self.takeoff_delay > 0.0 {
            self.pitch = 0.35;
            return 1.0;
        }
        self.flight_time += dt;
        let push = if self.flight_time < 0.7 {
            self.fly_away()
        } else if self.is_landing {
            let Some(push) = self.approach() else { return 0.0 };
            push
        } else {
            self.circle(flock, clock)
        };
        for (velocity, push) in self.velocity.iter_mut().zip(push) {
            *velocity += push * dt;
        }
        self.turn_along_flight(dt);
        self.avoid_walls(flock, dt, street);
        self.at[0] += self.velocity[0] * dt;
        self.height += self.velocity[1] * dt;
        self.at[1] += self.velocity[2] * dt;
        self.flap(dt, clock);
        self.wing_open
    }
}
