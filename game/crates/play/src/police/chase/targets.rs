use shared::js::hypot;

use super::fleet::Unit;
use super::navigator::SEARCH_AFTER;
use crate::net::peers::Rival;
use crate::net::protocol::{Mode, PlayerId};
use crate::police::Beat;
use crate::police::wanted::Wanted;
use crate::police::world::{EYES, PoliceCar};

const REACH: f64 = 120.0;
const LOOK_EVERY: f64 = 0.3;
/// Столько секунд машина помнит цель, которая скрылась за домом.
const MEMORY: f64 = 4.0;
/// На столько метров новая цель должна быть выгоднее прежней.
const HABIT: f64 = 15.0;
/// Каждая машина с той же целью делает её для остальных на столько метров дальше.
const CROWD: f64 = 25.0;
/// Пешего окружают пешие полицейские, поэтому машины охотнее едут за теми, кто за рулём.
const ON_FOOT: f64 = 40.0;

fn cost(units: &[Unit], unit: &Unit, id: Option<PlayerId>, away: f64) -> f64 {
    let busy = units.iter().filter(|other| other.number != unit.number && other.rival == id).count();
    away + busy as f64 * CROWD - if unit.rival == id { HABIT } else { 0.0 }
}

fn is_noticed(beat: &Beat, unit: &mut Unit, car: &PoliceCar, rival: &Rival) -> bool {
    let is_visible = beat.world.sees(car.place(), car.height + EYES, [rival.x, rival.y], rival.eyes, REACH);
    if unit.rival != Some(rival.id) {
        return is_visible;
    }
    unit.faded = if is_visible { 0.0 } else { unit.faded + LOOK_EVERY };
    unit.faded < MEMORY
}

fn choose(beat: &Beat, wanted: &Wanted, units: &[Unit], unit: &mut Unit, car: &PoliceCar, drivers: &[&Rival]) -> Option<PlayerId> {
    let [x, y] = car.place();
    let mut options = Vec::new();
    for driver in drivers {
        let away = hypot(&[driver.x - x, driver.y - y]);
        if away < REACH && is_noticed(beat, unit, car, driver) {
            options.push((Some(driver.id), away));
        }
    }
    if wanted.is_on() && wanted.unseen < SEARCH_AFTER {
        let player = beat.player;
        let away = hypot(&[player.x - x, player.y - y]) + if player.is_driving() { 0.0 } else { ON_FOOT };
        options.push((None, away));
    }
    let priced = options.into_iter().map(|(id, away)| (id, cost(units, unit, id, away)));
    priced.reduce(|best, option| if option.1 < best.1 { option } else { best })?.0
}

/// Другой игрок, за которым гнаться. Пусто, если остаётся свой.
pub fn pick(beat: &Beat, wanted: &Wanted, units: &[Unit], unit: &mut Unit, car: &PoliceCar, dt: f64) -> Option<Rival> {
    let drivers: Vec<&Rival> = beat.rivals.iter().filter(|rival| rival.mode == Mode::Car).collect();
    unit.search -= dt;
    if drivers.is_empty() {
        unit.rival = None;
    } else if unit.search <= 0.0 {
        let rival = choose(beat, wanted, units, unit, car, &drivers);
        if rival != unit.rival {
            unit.faded = 0.0;
        }
        (unit.search, unit.rival) = (LOOK_EVERY, rival);
    }
    drivers.into_iter().find(|driver| Some(driver.id) == unit.rival).copied()
}
