//! Делит полицейских между своим игроком и другими игроками в розыске.

use shared::js::hypot;

use super::{Cop, Patrol};
use crate::net::peers::Rival;
use crate::net::protocol::PlayerId;
use crate::police::Beat;
use crate::police::suspect::Prey;
use crate::police::world::EYES;

const LOOK_EVERY: f64 = 0.25;
/// На столько метров новая цель должна быть выгоднее прежней, чтобы полицейский на неё переключился.
const HABIT: f64 = 3.0;
/// Каждый полицейский, занятый той же целью, делает её для остальных на столько метров дальше.
const CROWD: f64 = 6.0;

fn is_after(cop: &Cop, id: Option<PlayerId>) -> bool {
    cop.is_aiming && cop.rival == id
}

fn cost(patrol: &Patrol, cop: &Cop, id: Option<PlayerId>, away: f64) -> f64 {
    let busy = patrol.alive().filter(|other| other.slot != cop.slot && is_after(other, id)).count();
    away + busy as f64 * CROWD - if is_after(cop, id) { HABIT } else { 0.0 }
}

fn choose(beat: &Beat, patrol: &Patrol, cop: &Cop, away: f64, range: f64) -> Option<PlayerId> {
    let others = beat.rivals.iter().map(|rival| (Some(rival), hypot(&[rival.x - cop.x, rival.y - cop.y])));
    let near = others.chain([(None, away)]).filter(|&(_, away)| away < range);
    let priced = near.map(|(rival, away)| (rival, cost(patrol, cop, rival.map(|rival| rival.id), away)));
    let mut options: Vec<(Option<&Rival>, f64)> = priced.collect();
    options.sort_by(|one, two| one.1.total_cmp(&two.1));
    let is_visible = |rival: &Rival| beat.world.sees(cop.place(), cop.height + EYES, [rival.x, rival.y], rival.eyes, range);
    options.into_iter().find(|(rival, _)| rival.is_none_or(is_visible))?.0.map(|rival| rival.id)
}

/// Другой игрок, в которого стрелять. Пусто, если остаётся свой. `away`: метров до своего, бесконечность, если его не видно.
pub fn target(beat: &Beat, patrol: &Patrol, cop: &mut Cop, away: f64, range: f64, dt: f64) -> Option<Prey> {
    cop.scan -= dt;
    if cop.scan <= 0.0 {
        cop.rival = if beat.rivals.is_empty() { None } else { choose(beat, patrol, cop, away, range) };
        cop.scan = LOOK_EVERY;
    }
    let rival = beat.rivals.iter().find(|rival| Some(rival.id) == cop.rival)?;
    Some(Prey { id: Some(rival.id), x: rival.x, y: rival.y, eyes: rival.eyes, speed: rival.speed })
}
