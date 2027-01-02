use crate::battle::round::BattleRound;
use crate::battle::zone::next_circle;
use crate::net::protocol::Phase;

const NEARBY: f64 = 70.0;
const WORTH_WALKING: f64 = 300.0;
const LONG_RUN: f64 = 120.0;
const SOON: f64 = 45000.0;

/// За сколько метров показать свободную машину.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Advice {
    pub reach: f64,
    /// До круга бежать долго, на машине быстрее.
    pub is_hurry: bool,
}

pub fn advise_car(round: &BattleRound, player: [f64; 2], now: f64) -> Advice {
    let Some(data) = round.data().filter(|data| round.result().is_none() && matches!(data.phase, Phase::Fight | Phase::Flight)) else {
        return Advice::default();
    };
    let is_far = || next_circle(round, now).is_some_and(|next| next.away(player) - next.radius > LONG_RUN);
    let is_hurry = data.phase == Phase::Fight && (round.is_outside(player, now) || (data.zone.since - now < SOON && is_far()));
    Advice { reach: if is_hurry { WORTH_WALKING } else { NEARBY }, is_hurry }
}
