//! Дворовые игры: ворота считают голы, кегли считают сбитых и сами встают обратно.

use std::sync::Arc;

use super::groups::PropKind;
use super::kinds::{Thing, body_type};
use super::stock::PropStock;
use super::street::Street;
use super::street::{StreetEvent, StreetFrame, StreetNews};
use super::survey::WaterState;
use shared::js;

/// Где стоит дорожка с кеглями.
const ALLEY: [f64; 2] = [64.0, -41.0];
const RESET_SECONDS: f64 = 8.0;

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Goal {
    count: u32,
    /// Мяч недавно был в воротах: гол второй раз не считается. Гаснет за секунду.
    memory: f64,
}

impl Goal {
    /// Мяч внутри считается голом, сетка его тормозит.
    pub fn step(&mut self, stock: &mut PropStock, events: &mut Vec<StreetEvent>) {
        let goal = &stock.units_of(PropKind::Goal)[0];
        if !goal.is_present {
            return;
        }
        let goal = &stock.physics.bodies[goal.bodies.start];
        let (place, r) = (goal.place, goal.rotation);
        let ball = body_type(Thing::Ball);
        let mut is_inside = false;
        for body in stock.physics.bodies.iter_mut().filter(|body| body.is_active() && Arc::ptr_eq(&body.kind, &ball)) {
            let d = body.place - place;
            let local = [0, 1, 2].map(|i| r[i] * d.x + r[i + 3] * d.y + r[i + 6] * d.z);
            if local[0].abs() < 1.1 && local[1].abs() < 0.6 && local[2] > -0.36 && local[2] < 0.2 {
                is_inside = true;
                body.velocity.x *= 0.9;
                body.velocity.z *= 0.9;
                body.spin.x *= 0.94;
                body.spin.z *= 0.94;
            }
        }
        if is_inside && self.memory == 0.0 {
            self.count += 1;
            events.extend([StreetEvent::News(StreetNews::Goal(self.count)), StreetEvent::Cheer(0.2)]);
        }
        self.memory = if is_inside { 1.0 } else { js::max(0.0, self.memory - 0.02) };
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Bowling {
    /// Сколько лежало, когда объявляли в прошлый раз.
    announced: usize,
    /// Секунды до расстановки, пока лежат все.
    reset_in: Option<f64>,
    fallen_before: usize,
    settle_time: f64,
}

/// Сколько кеглей стоит на улице и сколько из них лежит.
fn count_pins(stock: &PropStock) -> [usize; 2] {
    let pins = stock.units_of(PropKind::Pin).iter().filter(|unit| unit.is_present);
    let is_fallen = |body: usize| {
        let (pin, [home_x, home_z]) = (&stock.physics.bodies[body], stock.notes[body].home);
        pin.rotation[4] < 0.6 || (pin.place.x - home_x).abs() + (pin.place.z - home_z).abs() > 0.9
    };
    pins.fold([0, 0], |[total, fallen], unit| [total + 1, fallen + usize::from(is_fallen(unit.bodies.start))])
}

fn reset_pins(stock: &mut PropStock, street: &dyn Street, water: WaterState) -> bool {
    let pins = stock.units_of(PropKind::Pin);
    let has_pins = pins[0].is_present;
    let units = pins.iter().chain(stock.units_of(PropKind::BowlingBall).first()).filter(|unit| unit.is_present);
    let bodies: Vec<_> = units.map(|unit| (unit.bodies.start, unit.kind.rest_height())).collect();
    for (index, rest) in bodies {
        let [x, z] = stock.notes[index].home;
        let body = &mut stock.physics.bodies[index];
        body.face(0.0, 0.0, 0.0).put(x, 0.15 + rest, z);
        body.is_awake = false;
        stock.survey(index, street, water);
        stock.pose(index, 1.0);
    }
    has_pins
}

impl Bowling {
    /// Дорожка рядом, и на ней что-то происходит.
    pub fn is_on(&self, frame: &StreetFrame, is_anything_moving: bool) -> bool {
        let player = &frame.player;
        (is_anything_moving || self.reset_in.is_some()) && (player.x - ALLEY[0]).abs() < 40.0 && (player.y - ALLEY[1]).abs() < 40.0
    }

    pub fn step(&mut self, stock: &mut PropStock, frame: &StreetFrame, events: &mut Vec<StreetEvent>) {
        if let Some(left) = self.reset_in {
            // считается от минус восьми вверх: так сходится последний бит
            let left = left + frame.dt;
            self.reset_in = (left < 0.0).then_some(left);
            if self.reset_in.is_none() {
                self.announced = 0;
                if reset_pins(stock, frame.street, frame.water_state()) {
                    events.push(StreetEvent::News(StreetNews::PinsStand));
                }
            }
            return;
        }
        let [total, fallen] = count_pins(stock);
        if total < 9 {
            return;
        }
        if fallen != self.fallen_before {
            self.fallen_before = fallen;
            self.settle_time = 0.0;
            return;
        }
        if fallen == 0 || fallen == self.announced {
            return;
        }
        self.settle_time += frame.dt;
        if self.settle_time < 1.4 {
            return;
        }
        if fallen < total {
            self.announced = fallen;
            events.push(StreetEvent::News(StreetNews::PinsDown { fallen, total }));
        } else {
            let news = if self.announced > 0 { StreetNews::SpareDone { total } } else { StreetNews::Strike { total } };
            self.reset_in = Some(-RESET_SECONDS);
            events.extend([StreetEvent::News(news), StreetEvent::Cheer(0.9)]);
        }
    }
}
