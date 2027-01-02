use render::particles::Puff;
use shared::js::{cos, hypot, max, min, sin};
use shared::math::clamp;
use shared::random::Random;
use sound::car::SlidingBody;
use world::physics::contacts::{CarOwner, Hit};
use world::physics::driving::CarState;
use world::physics::standing::{CarId, StandingCar, StandingCars};

use super::body_motion::{RoadGrip, fall_asleep, rock, slide_on_road, sway};
use super::collision::{CIRCLE_RADIUS, CIRCLES, Solid, collide, step_outside};
use super::crash_effects::{hazards, smoke_from_hood, wreckage};
use super::run_over::{Bumper, Moving, People, run_over};
use super::street::CrashStreet;
use super::wrecks::Wrecks;
use crate::net::track::Push;

const BUMPER: Bumper = Bumper { edge: 0.9, slowest: 3.0, softest: 1.2 };
const SHORTEST_STEP: f64 = 0.004;
const LONGEST_STEP: f64 = 0.05;
const NOTICEABLE: f64 = 1.5;
/// Машина не въезжает и не падает дальше такой ступени.
const HIGHEST_STEP: f64 = 0.8;

/// Что от аварии видно и слышно.
#[derive(Clone, Copy, Debug)]
pub enum CrashEvent {
    Puff(Puff),
    /// Удар для `sound::car::CrashNoise`.
    Crunch {
        at: [f64; 2],
        strength: f64,
    },
}

/// Миг, в который двигают битые машины.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CrashMoment {
    /// Миллисекунды.
    pub now: f64,
    /// Где игрок.
    pub player: [f64; 2],
    pub road: RoadGrip,
}

/// Удары машин друг о друга и о город.
#[derive(Clone, Debug, Default)]
pub struct Crash {
    wrecks: Wrecks,
    last: f64,
    events: Vec<CrashEvent>,
}

impl Crash {
    pub fn bodies(&self) -> &[CarId] {
        &self.wrecks.bodies
    }

    /// Растёт, когда со стоянки пропала машина: её надо перерисовать.
    pub fn version(&self) -> u32 {
        self.wrecks.version
    }

    /// Ведёт машину, у которой уже есть своё тело: полицейскую.
    pub fn enlist(&mut self, id: CarId) {
        self.wrecks.bodies.push(id);
    }

    pub fn dismiss(&mut self, id: CarId) {
        self.wrecks.bodies.retain(|&body| body != id);
    }

    pub fn take_events(&mut self) -> Vec<CrashEvent> {
        std::mem::take(&mut self.events)
    }

    /// Битые машины для визга шин: `sound::car::CrashNoise::squeal` зовут перед `step`.
    pub fn sliding(&self, street: &impl CrashStreet) -> Vec<SlidingBody> {
        let cars = self.wrecks.bodies.iter().filter_map(|&id| street.standing().get(id));
        let slide = |car: &StandingCar| SlidingBody {
            x: car.x,
            y: car.y,
            yaw: car.yaw,
            vx: car.vx,
            vy: car.vy,
            turn: car.spin,
            awake: car.body.is_some_and(|body| body.is_awake),
        };
        cars.map(slide).collect()
    }

    /// Убирает обычные припаркованные машины, которые мешают этим.
    pub fn clear_parked(&mut self, street: &mut impl CrashStreet, cars: &[StandingCar]) {
        self.wrecks.clear_parked(street, cars);
    }

    /// Не пускает пешехода в битую машину: ближайшая точка снаружи.
    pub fn block(&self, standing: &StandingCars, at: [f64; 2]) -> Option<[f64; 2]> {
        self.wrecks.bodies.iter().filter_map(|&id| standing.get(id)).find_map(|car| step_outside(car, at))
    }

    fn throw(&mut self, at: [f64; 2], height: f64, velocity: [f64; 2], strength: f64) {
        self.events.extend(wreckage(at, height, velocity, strength).into_iter().map(CrashEvent::Puff));
    }

    /// Кого задели: чужую машину двигает её игра, остальным нужно тело.
    fn claim(&mut self, street: &mut impl CrashStreet, owner: CarOwner, velocity: [f64; 2], normal: [f64; 2]) -> Option<CarId> {
        if let CarOwner::Standing(id) = owner
            && street.standing().get(id).is_some_and(|car| car.is_foreign)
        {
            return Some(id);
        }
        self.wrecks.take(street, owner, velocity, normal)
    }

    /// Удар о другую машину. `own`: чьё тело бьёт, пусто: машина игрока. Ответ: скорость сближения.
    fn strike_car(
        &mut self,
        street: &mut impl CrashStreet,
        striker: &mut Solid,
        own: Option<CarId>,
        other: CarId,
        normal: [f64; 2],
        at: [f64; 2],
    ) -> f64 {
        let Some(car) = street.standing().get(other).copied() else { return 0.0 };
        if car.is_foreign && street.is_blow_told(own, other) {
            return 0.0;
        }
        let mut solid = Solid::of(&car);
        let hit = collide(striker, &mut solid, normal, at);
        if hit == 0.0 {
            return 0.0;
        }
        let push = Push { x: solid.vx - car.vx, y: solid.vy - car.vy, spin: solid.spin - car.spin };
        if let Some(car) = street.standing_mut().get_mut(other) {
            solid.apply(car);
            if let Some(body) = car.body.as_mut().filter(|_| !car.is_foreign) {
                body.is_awake = true;
                body.damage = max(body.damage, hit);
                rock(&mut body.sway, car.yaw, [push.x, push.y]);
            }
        }
        self.throw(at, car.z, [striker.vx, striker.vy], hit);
        if car.is_foreign {
            street.tell_blow(own, other, push);
        }
        hit
    }

    /// Машина игрока со скоростью `velocity` въехала в другую. Ответ: новая скорость и сила удара, пусто: та стоит как стена.
    pub fn strike(
        &mut self,
        street: &mut impl CrashStreet,
        car: &mut CarState,
        owner: CarOwner,
        velocity: [f64; 2],
        normal: [f64; 2],
        at: [f64; 2],
    ) -> Option<([f64; 2], f64)> {
        let other = self.claim(street, owner, velocity, normal)?;
        let [vx, vy] = velocity;
        let mut player = Solid { x: car.x, y: car.y, vx, vy, spin: car.yaw_rate, mass: 1.0 };
        let hit = self.strike_car(street, &mut player, None, other, normal, at);
        car.yaw_rate = clamp(player.spin, -5.0, 5.0);
        let right = (player.vx - vx) * cos(car.heading) - (player.vy - vy) * sin(car.heading);
        car.roll_speed += clamp(right * 0.09, -0.6, 0.6);
        Some(([player.vx, player.vy], hit))
    }

    /// Грохот удара: его слышно со стороны.
    pub fn crunch(&mut self, at: [f64; 2], strength: f64) {
        self.events.push(CrashEvent::Crunch { at, strength });
    }

    /// Толкает тело, в которое въехала машина из другой игры.
    pub fn shove(&mut self, street: &mut impl CrashStreet, id: CarId, push: Push) {
        let Some(car) = street.standing_mut().get_mut(id) else { return };
        let strength = push.strength();
        car.vx += push.x;
        car.vy += push.y;
        car.spin += push.spin;
        let yaw = car.yaw;
        let body = car.body.get_or_insert_default();
        body.is_awake = true;
        body.damage = max(body.damage, strength);
        rock(&mut body.sway, yaw, [push.x, push.y]);
        self.events.push(CrashEvent::Crunch { at: [car.x, car.y], strength });
    }

    /// Удар битой машины `id`. `other`: пусто, если это стена или машина, которую не сдвинуть.
    fn bounce(
        &mut self,
        street: &mut impl CrashStreet,
        (id, car): (CarId, &mut StandingCar),
        other: Option<CarId>,
        normal: [f64; 2],
        at: [f64; 2],
    ) {
        let before = Solid::of(car);
        let mut solid = before;
        let hit = match other {
            None => collide(&mut solid, &mut { Solid::WALL }, normal, at),
            Some(other) => self.strike_car(street, &mut solid, Some(id), other, normal, at),
        };
        solid.apply(car);
        let yaw = car.yaw;
        let is_foreign = other.and_then(|other| street.standing().get(other)).is_some_and(|other| other.is_foreign);
        if let Some(body) = &mut car.body {
            if is_foreign {
                body.damage = max(body.damage, hit);
            }
            if hit > NOTICEABLE {
                rock(&mut body.sway, yaw, [solid.vx - before.vx, solid.vy - before.vy]);
            }
        }
        if hit > NOTICEABLE {
            if other.is_none() {
                self.throw(at, car.z, [car.vx, car.vy], hit);
            }
            self.events.push(CrashEvent::Crunch { at, strength: hit });
        }
    }

    fn press_out(&mut self, street: &mut impl CrashStreet, id: CarId, car: &mut StandingCar) -> bool {
        let mut is_touched = false;
        let (s, c) = (sin(car.yaw), cos(car.yaw));
        for offset in CIRCLES {
            let (cx, cy) = (car.x + s * offset, car.y + c * offset);
            let pressed = street.press(cx, cy, CIRCLE_RADIUS);
            let depth = hypot(&pressed.push);
            if pressed.hit == Hit::Nothing || depth < 1e-5 {
                continue;
            }
            is_touched = true;
            let [nx, ny] = pressed.push.map(|push| push / depth);
            let step = min(depth, 0.4);
            car.x += nx * step;
            car.y += ny * step;
            let other = match pressed.hit {
                Hit::Car(Some(owner)) => self.claim(street, owner, [car.vx, car.vy], [nx, ny]),
                _ => None,
            };
            self.bounce(street, (id, car), other, [nx, ny], [cx - nx * CIRCLE_RADIUS, cy - ny * CIRCLE_RADIUS]);
        }
        is_touched
    }

    /// Катит тело. Машина скопирована с улицы, потому что по пути меняются и другие.
    fn slide(
        &mut self,
        street: &mut impl CrashStreet,
        people: Option<&mut dyn People>,
        (id, car): (CarId, &mut StandingCar),
        dt: f64,
        road: RoadGrip,
    ) {
        let steps = clamp((hypot(&[car.vx, car.vy]) * dt / 0.3).ceil(), 1.0, 6.0);
        let mut is_touched = false;
        street.gather([car.x, car.y], car.z + 0.15, 4.0, id);
        for _ in 0..steps as usize {
            let (x, y) = (car.x, car.y);
            car.x += (car.vx * dt) / steps;
            car.y += (car.vy * dt) / steps;
            car.yaw += (car.spin * dt) / steps;
            is_touched |= self.press_out(street, id, car);
            let ground = street.ground(car.x, car.y, car.z + 0.75).filter(|ground| (ground - 0.15 - car.z).abs() <= HIGHEST_STEP);
            let Some(ground) = ground else {
                (car.x, car.y, car.vx, car.vy) = (x, y, -car.vx * 0.2, -car.vy * 0.2);
                break;
            };
            car.z += (ground - 0.15 - car.z) * min(1.0, (dt / steps) * 12.0);
        }
        if let Some(people) = people {
            let StandingCar { x, y, vx, vy, .. } = *car;
            run_over(people, Moving { x, y, height: car.z + 0.85, vx, vy, speed: hypot(&[vx, vy]) }, BUMPER, dt);
        }
        if let Some(mut body) = car.body {
            slide_on_road(car, body.grip, dt, road);
            fall_asleep(car, &mut body, is_touched);
            car.body = Some(body);
        }
    }

    pub fn step(
        &mut self,
        street: &mut impl CrashStreet,
        mut people: Option<&mut dyn People>,
        moment: &CrashMoment,
        random: &mut dyn Random,
    ) {
        let dt = min(LONGEST_STEP, (moment.now - self.last) / 1000.0);
        if dt < SHORTEST_STEP {
            return;
        }
        self.last = moment.now;
        if self.wrecks.bodies.is_empty() {
            return;
        }
        self.wrecks.forget_far(street, moment.player);
        for id in self.wrecks.bodies.clone() {
            let Some(mut car) = street.standing().get(id).copied() else { continue };
            self.wrecks.keep_hidden(street, car.body.and_then(|body| body.home));
            if car.body.is_some_and(|body| body.is_awake) {
                let people: Option<&mut dyn People> = match &mut people {
                    Some(people) => Some(&mut **people),
                    None => None,
                };
                self.slide(street, people, (id, &mut car), dt, moment.road);
            }
            if let Some(mut body) = car.body {
                sway(&mut body.sway, dt);
                if body.has_driver {
                    car.lit = hazards(moment.now);
                }
                let smoke = smoke_from_hood(&car, &mut body, dt, random);
                self.events.extend(smoke.into_iter().map(CrashEvent::Puff));
                car.body = Some(body);
            }
            if let Some(kept) = street.standing_mut().get_mut(id) {
                *kept = car;
            }
        }
    }
}
