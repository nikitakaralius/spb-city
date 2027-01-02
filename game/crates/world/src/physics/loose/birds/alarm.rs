//! Испуг: птицы взлетают от игрока, брошенных вещей и машин и поднимают соседей.

use shared::js;
use shared::random::Random;

use super::{Bird, Birds, Species};
use crate::physics::loose::street::{PlayerBody, StreetCar, StreetEvent, StreetFrame, StreetSound};
use crate::physics::rigid::RigidBody;

/// Направление от игрока, если он слишком близко.
fn from_player(bird: &Bird, player: &PlayerBody, radius: f64) -> Option<[f64; 2]> {
    let (dx, dy) = (bird.at[0] - player.x, bird.at[1] - player.y);
    ((bird.height - player.eyes + 1.7).abs() < 4.0 && dx * dx + dy * dy < radius * radius).then_some([dx, dy])
}

fn from_thrown(bird: &Bird, bodies: &[RigidBody]) -> Option<[f64; 2]> {
    bodies.iter().filter(|body| body.is_active()).find_map(|body| {
        let v = body.velocity;
        let (dx, dy) = (bird.at[0] - body.place.x, bird.at[1] + body.place.z);
        let is_fast = v.x * v.x + v.z * v.z + v.y * v.y > 5.0;
        (is_fast && dx * dx + dy * dy < 7.0 && (body.place.y - bird.height).abs() < 3.0).then_some([dx, dy])
    })
}

impl Bird {
    /// На машины птица смотрит пять раз в секунду.
    fn flee_car(&mut self, cars: &[StreetCar], dt: f64) -> Option<[f64; 2]> {
        self.car_check -= dt;
        if self.car_check >= 0.0 {
            return None;
        }
        self.car_check = 0.2;
        cars.iter().find_map(|car| {
            let (dx, dy) = (self.at[0] - car.x, self.at[1] - car.y);
            (car.speed > 2.0 && dx * dx + dy * dy < 30.0).then_some([dx, dy])
        })
    }
}

impl Birds {
    fn startle_neighbours(&mut self, from: [f64; 2], away: [f64; 2], species: Species, is_mostly_flying: bool) -> usize {
        let mut count = 0;
        for other in self.birds.iter_mut().filter(|bird| bird.species == species && bird.is_present && !bird.is_flying) {
            let (dx, dy) = (other.at[0] - from[0], other.at[1] - from[1]);
            let distance = (dx * dx + dy * dy).sqrt();
            if distance < 4.5 || is_mostly_flying {
                other.startle(away, distance * 0.07 + other.seed * 0.12);
                count += 1;
            }
        }
        count
    }

    /// Проверяет стаю. Отвечает, летел ли кто-нибудь до проверки.
    pub(super) fn scare(
        &mut self,
        flock: usize,
        frame: &StreetFrame,
        bodies: &[RigidBody],
        random: &mut dyn Random,
        events: &mut Vec<StreetEvent>,
    ) -> bool {
        let species = self.flocks[flock].species;
        let player = &frame.player;
        let [vx, vy] = player.velocity;
        let mine = self.birds.iter().filter(|bird| bird.species == species && bird.is_present);
        let [total, flying] = mine.fold([0, 0], |[total, flying], bird| [total + 1, flying + usize::from(bird.is_flying)]);
        let radius = 1.7 + (vx * vx + vy * vy).sqrt() * 0.62 + if species == Species::Gull { 1.2 } else { 0.0 };
        for index in 0..self.birds.len() {
            let bird = &mut self.birds[index];
            if bird.species != species || !bird.is_present || bird.is_flying {
                continue;
            }
            let threat = from_player(bird, player, radius).or_else(|| from_thrown(bird, bodies));
            let Some(away) = threat.or_else(|| bird.flee_car(frame.cars, frame.dt)) else { continue };
            let at = bird.at;
            let startled = self.startle_neighbours(at, away, species, flying as f64 > total as f64 * 0.4);
            let flock = &mut self.flocks[flock];
            if startled > 2 && flock.next_sound <= self.clock {
                flock.next_sound = self.clock + 1.2;
                let (dx, dy) = (at[0] - player.x, at[1] - player.y);
                let volume = js::min(1.0, startled as f64 / 9.0) / (1.0 + (dx * dx + dy * dy) / 160.0);
                events.push(StreetEvent::Sound { sound: StreetSound::Wing, volume, at });
            }
            flock.fly = 5.0 + random.unit() * 4.0;
            flock.orbit = flock.at;
            flock.turn = if random.unit() < 0.5 { -1.0 } else { 1.0 };
            flock.has_destination = false;
        }
        flying > 0
    }
}
