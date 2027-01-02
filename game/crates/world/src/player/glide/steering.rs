use shared::js::{cos, hypot, max, tan};
use shared::math::{clamp, lerp, wrap_angle};

use super::FlightControls;

/// Установившийся полёт: скорость и снижение.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Trim {
    pub speed: f64,
    pub sink: f64,
}

const EVEN: Trim = Trim { speed: 14.0, sink: 7.6 };
const FAST: Trim = Trim { speed: 24.0, sink: 11.0 };
const SLOW: Trim = Trim { speed: 11.0, sink: 5.2 };
/// Падение без купола, м/с: вниз, а с клавишами вперёд, вбок и назад.
const FALL_SINK: f64 = 46.0;
const TRACK: Way = Way { ahead: 42.0, sink: 34.0 };
const DIVE: Way = Way { ahead: 16.0, sink: 70.0 };
const BACK: Way = Way { ahead: 14.0, sink: 32.0 };
const ASIDE: f64 = 28.0;
/// На сколько радиан опустить взгляд, чтобы полёт вперёд начал переходить в пике и стал им целиком.
const DIVE_FROM: f64 = 0.45;
const DIVE_TO: f64 = 1.15;
const LEAST_SINK: f64 = 4.0;
const SWOOP: f64 = 0.3;
const TURN_COST: f64 = 12.0;

const TURN_BANK: f64 = 0.62;
const LOOK_BANK: f64 = 0.42;
const LOOK_GAIN: f64 = 1.4;
const LOOK_FADES: f64 = 1.2;
const LOOK_ENDS: f64 = 2.4;
const MOST_BANK: f64 = 0.7;
const AGILITY: f64 = 14.7;

#[derive(Clone, Copy)]
struct Way {
    ahead: f64,
    sink: f64,
}

/// К какой скорости тянет тело в падении, относительно взгляда.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FallPull {
    pub ahead: f64,
    pub aside: f64,
    pub sink: f64,
    /// Насколько сильно просят, от 0 до 1.
    pub push: f64,
}

/// К какой скорости и снижению ведут клямки: 1 отпущены, -1 затянуты до конца.
pub fn trim_for(pitch: f64) -> Trim {
    let edge = if pitch > 0.0 { FAST } else { SLOW };
    let share = clamp(pitch, -1.0, 1.0).abs();
    Trim { speed: lerp(EVEN.speed, edge.speed, share), sink: lerp(EVEN.sink, edge.sink, share) }
}

/// Вперёд несёт туда, куда смотришь: у горизонта далеко, вниз быстро.
pub fn fall_for(controls: FlightControls) -> FallPull {
    let FlightControls { pitch, turn, gaze, .. } = controls;
    let length = max(1.0, hypot(&[pitch, turn]));
    let (along, across) = (pitch / length, turn / length);
    let dive = clamp((-gaze - DIVE_FROM) / (DIVE_TO - DIVE_FROM), 0.0, 1.0);
    let way =
        if along > 0.0 { Way { ahead: lerp(TRACK.ahead, DIVE.ahead, dive), sink: lerp(TRACK.sink, DIVE.sink, dive) } } else { BACK };
    FallPull {
        ahead: way.ahead * along,
        aside: ASIDE * across,
        sink: lerp(FALL_SINK, way.sink, along.abs()),
        push: hypot(&[along, across]),
    }
}

/// Снижение с учётом крена и запаса скорости: торможение после разгона ненадолго подхватывает купол.
pub(super) fn sink_for(trim: Trim, speed: f64, bank: f64) -> f64 {
    clamp(trim.sink + (trim.speed - speed) * SWOOP + (1.0 - cos(bank)) * TURN_COST, LEAST_SINK, FAST.sink)
}

/// Крен, который просит взгляд: вбок ведёт мягко, взгляд назад курса не меняет.
pub(super) fn bank_for_look(look: f64, course: f64) -> f64 {
    let offset = wrap_angle(look - course);
    let attention = clamp((LOOK_ENDS - offset.abs()) / (LOOK_ENDS - LOOK_FADES), 0.0, 1.0);
    clamp(offset * LOOK_GAIN, -1.0, 1.0) * LOOK_BANK * attention
}

pub(super) fn bank_for_turn(turn: f64) -> f64 {
    clamp(turn, -1.0, 1.0) * TURN_BANK
}

pub(super) fn limit_bank(bank: f64) -> f64 {
    clamp(bank, -MOST_BANK, MOST_BANK)
}

/// На скорости тот же крен поворачивает шире.
pub fn turn_rate(bank: f64, speed: f64) -> f64 {
    AGILITY * tan(bank) / max(speed, 9.0)
}
