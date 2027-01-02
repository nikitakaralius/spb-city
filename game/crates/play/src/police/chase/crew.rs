//! Экипаж машины: следит за игроком, выполняет приказ, выбирается из затора и уезжает, когда не нужен.

use shared::js::{hypot, max};
use shared::math::clamp;
use shared::motion::PlayerMode;

use super::Chase;
use super::fleet::Unit;
use super::reinforcements::HOT;
use crate::police::Beat;
use crate::police::wanted::Wanted;
use crate::police::world::PoliceCar;
use crate::road::driver::{Driven, Order, Steering};

const WRECK: f64 = 17.0;
const GONE: f64 = 270.0;
const EYES: f64 = 1.9;
const LOOK: f64 = 110.0;
const CLOSE: f64 = 14.0;
const STUCK: f64 = 0.9;
const REVERSE: f64 = 1.4;

fn away_from_player(beat: &Beat, car: &PoliceCar) -> f64 {
    hypot(&[beat.player.x - car.motion.x, beat.player.y - car.motion.y])
}

fn look(beat: &mut Beat, wanted: &mut Wanted, unit: &mut Unit, car: &PoliceCar, dt: f64) {
    unit.watch -= dt;
    if unit.watch > 0.0 {
        return;
    }
    unit.watch = beat.random.between(0.25, 0.35);
    let is_open = wanted.is_on() && beat.player.mode != PlayerMode::Sub;
    unit.has_sight =
        is_open && (away_from_player(beat, car) < CLOSE || beat.world.sees_player(beat.player, car.place(), car.height + EYES, LOOK));
    if unit.has_sight {
        wanted.seen(beat.player.spot());
    }
}

fn note_idle(unit: &mut Unit, [x, y]: [f64; 2], dt: f64) {
    unit.idle += dt;
    if hypot(&[x - unit.anchor[0], y - unit.anchor[1]]) > 9.0 {
        (unit.idle, unit.anchor) = (0.0, [x, y]);
    }
}

fn is_needless(beat: &Beat, wanted: &Wanted, unit: &Unit, car: &PoliceCar) -> bool {
    let away = away_from_player(beat, car);
    if away > GONE || unit.rival.is_some() {
        return away > GONE;
    }
    let is_seen = away < 200.0 && beat.world.is_on_screen(beat.player, car.place(), car.height);
    !is_seen && ((!wanted.is_on() && away > 60.0) || (unit.idle > 5.0 && away > 45.0) || (away > 170.0 && wanted.unseen > HOT))
}

/// Застрявшая машина ненадолго сдаёт назад.
fn escape(beat: &mut Beat, unit: &mut Unit, body: &Driven, order: Order, dt: f64) -> Order {
    if unit.back > 0.0 {
        unit.back -= dt;
        return Order { is_back: true, ..order };
    }
    let speed = body.speeds().0.abs();
    unit.stuck = if speed < 0.8 && order.speed > 2.0 { unit.stuck + dt } else { max(0.0, unit.stuck - dt * 2.0) };
    if unit.stuck > STUCK {
        (unit.stuck, unit.back) = (0.0, REVERSE * beat.random.between(0.8, 1.3));
    }
    order
}

impl Chase {
    fn steer(&self, car: &mut PoliceCar, order: &Order, dt: f64) {
        let Steering { vx, vy, w, push, lean } = car.motion.drive(order, dt);
        (car.motion.vx, car.motion.vy, car.motion.w) = (vx, vy, w);
        if let Some(roads) = self.roads() {
            car.motion.keep_on_road(|x, y| roads.nearest(x, y, 1), dt);
        }
        car.sway[1] -= clamp(push, -9.0, 6.0) * 0.011 * dt * 60.0 * 0.12;
        car.sway[3] += clamp(lean, -9.0, 9.0) * 0.012 * dt * 60.0 * 0.12;
    }

    pub(super) fn act(&mut self, beat: &mut Beat, wanted: &mut Wanted, number: u8, dt: f64) {
        let Some(index) = self.fleet.units.iter().position(|unit| unit.number == number) else { return };
        let mut unit = self.fleet.units[index];
        let Some(mut car) = beat.world.car(unit.car) else {
            self.fleet.forget(number);
            return;
        };
        if car.damage > WRECK {
            self.reinforcements.replace(wanted);
            self.fleet.abandon(beat.world, &unit, car);
            return;
        }
        note_idle(&mut unit, car.place(), dt);
        if is_needless(beat, wanted, &unit, &car) {
            self.fleet.remove(beat.world, &unit);
            return;
        }
        look(beat, wanted, &mut unit, &car, dt);
        if self.navigator.route.is_some()
            && let Some(order) = self.decide(beat, wanted, &mut unit, &car, dt)
        {
            let order = escape(beat, &mut unit, &car.motion, order, dt);
            self.steer(&mut car, &order, dt);
            beat.world.set_car(unit.car, car);
        }
        self.fleet.units[index] = unit;
    }
}
