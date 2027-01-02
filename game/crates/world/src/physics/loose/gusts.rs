//! Ветер: толкает лёгкие предметы и носит по улице пакеты.

use shared::js;
use shared::math::Vec3;
use shared::motion::PlayerMode;
use shared::random::Random;

use super::groups::PropKind;
use super::stock::PropStock;
use super::street::StreetFrame;

/// Предметы на ветру: когда пустить следующий пакет.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Gusts {
    bag_timer: f64,
}

/// Упавшая урна рассыпает мусор.
pub(super) fn spill_urns(stock: &mut PropStock, frame: &StreetFrame, random: &mut dyn Random) {
    let group = PropKind::Urn.group();
    for index in 0..stock.groups[group].len() {
        let unit = &mut stock.groups[group][index];
        let urn = &stock.physics.bodies[unit.bodies.start];
        if !unit.is_present || unit.is_spilled || !urn.is_awake || urn.rotation[4] > 0.45 {
            continue;
        }
        unit.is_spilled = true;
        let (r, place, velocity) = (urn.rotation, urn.place, urn.velocity);
        for i in 0..if frame.is_rich { 5 } else { 3 } {
            let out = 0.42 + f64::from(i) * 0.04;
            let x = place.x + r[1] * out + (random.unit() - 0.5) * 0.1;
            let z = place.z + r[7] * out + (random.unit() - 0.5) * 0.1;
            let speed_x = velocity.x + r[1] * (1.0 + random.unit() * 1.4);
            let speed_y = 0.7 + random.unit();
            let speed_z = velocity.z + r[7] * (1.0 + random.unit() * 1.4);
            let at = Vec3::new(x, place.y + r[4] * 0.4 + 0.08, z);
            stock.spawn(PropKind::Litter, at, Vec3::new(speed_x, speed_y, speed_z), frame.is_rich, random);
        }
    }
}

impl Gusts {
    /// Пускает пакет с подветренной стороны.
    fn launch_bag(stock: &mut PropStock, frame: &StreetFrame, random: &mut dyn Random) {
        let player = &frame.player;
        let units = &mut stock.groups[PropKind::Bag.group()];
        let Some(unit) = units.iter_mut().find(|unit| !unit.is_present && (frame.is_rich || unit.is_lite)) else { return };
        let wind = frame.street.wind(player.x, player.y, frame.time);
        let speed = js::or(wind.speed, 1.0);
        let side = (random.unit() - 0.5) * 16.0;
        let x = player.x - (wind.x / speed) * 17.0 - (wind.y / speed) * side;
        let y = player.y - (wind.y / speed) * 17.0 + (wind.x / speed) * side;
        if frame.street.ground(x, y, 1.0).is_none() || frame.street.is_inside_building(x, y) || frame.street.is_water(x, y) {
            return;
        }
        unit.is_present = true;
        let bag = &mut stock.physics.bodies[unit.bodies.start];
        bag.face(side, 0.0, 0.0).put(x, 0.5, -y);
        bag.is_present = true;
        bag.wake();
    }

    fn drift_bags(stock: &mut PropStock, frame: &StreetFrame) {
        let time = stock.physics.time();
        for unit in &stock.groups[PropKind::Bag.group()] {
            let bag = &mut stock.physics.bodies[unit.bodies.start];
            if !unit.is_present || !bag.is_present {
                continue;
            }
            if !bag.is_awake {
                bag.wake();
            }
            let wind = frame.street.wind(bag.place.x, -bag.place.z, frame.time);
            let gust_sq = wind.gust * wind.gust;
            let variant = unit.variant as f64;
            let sway_x = js::sin(time * 1.9 + variant * 3.0) * 1.1;
            let sway_z = js::cos(time * 1.6 + variant * 5.0) * 1.1;
            bag.velocity.x += (wind.x * 1.05 + sway_x - bag.velocity.x) * 0.034;
            bag.velocity.z += (-wind.y * 1.05 + sway_z - bag.velocity.z) * 0.034;
            bag.velocity.y += (8.2 + gust_sq * 4.6 + js::sin(time * 0.9 + variant * 4.0) * 1.6 - js::max(0.0, bag.place.y - 0.9) * 7.0
                + js::sin(time * 2.7 + variant) * 2.2
                - bag.velocity.y * 1.3
                - (1.0 - wind.gust) * 2.3)
                / 60.0;
            bag.spin.x += (js::sin(time * 2.1 + variant) * 1.5 - bag.rotation[7] * 5.0 - bag.spin.x) * 0.06;
            bag.spin.y += (js::cos(time * 1.3) * 2.0 - bag.spin.y) * 0.05;
            bag.spin.z += (js::sin(time * 1.7 + 2.0) * 1.5 + bag.rotation[1] * 5.0 - bag.spin.z) * 0.06;
        }
    }

    pub fn step(&mut self, stock: &mut PropStock, frame: &StreetFrame, random: &mut dyn Random) {
        self.bag_timer -= 1.0 / 60.0;
        if self.bag_timer < 0.0 && !frame.is_winter() && frame.mode == PlayerMode::Walk {
            self.bag_timer = 4.0;
            let flying = stock.units_of(PropKind::Bag).iter().filter(|unit| unit.is_present).count();
            if flying < if frame.wetness > 0.5 { 3 } else { 1 } {
                Self::launch_bag(stock, frame, random);
            }
        }
        Self::drift_bags(stock, frame);
        for body in stock.physics.bodies.iter_mut().filter(|body| body.is_active() && body.kind.is_windblown) {
            let wind = frame.street.wind(body.place.x, -body.place.z, frame.time);
            let gain = (0.55 / 60.0) * if body.place.y < 0.4 { 0.5 } else { 1.0 };
            body.velocity.x += (wind.x - body.velocity.x) * gain * (wind.gust + 0.15);
            body.velocity.z += (-wind.y - body.velocity.z) * gain * (wind.gust + 0.15);
        }
    }
}
