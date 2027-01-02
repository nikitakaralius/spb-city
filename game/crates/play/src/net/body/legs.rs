use std::f64::consts::PI;

use shared::js::{acos, asin, atan2, cos, hypot, max, min, pow, sin};
use shared::math::{clamp, lerp};
use shared::motion::smooth;

use super::motion::{Body, duty_of};

/// Щиколотка от точки под тазом: `x` влево, `y` вверх, `z` вперёд, в метрах. `toe`: носок вверх, в градусах.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Foot {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub toe: f64,
}

/// Таз от своего места у стоящего прямо.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Hips {
    pub shift: f64,
    pub drop: f64,
    pub yaw: f64,
    pub roll: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Lowness {
    pub crouched: f64,
    pub sliding: f64,
    /// Стоит на самокате.
    pub riding: bool,
}

const DEGREES: f64 = 180.0 / PI;
const TAU: f64 = PI * 2.0;

const HIP_SIDE: f64 = 0.092;
const HIP_HEIGHT: f64 = 0.92;
const ANKLE: f64 = 0.09;
/// От щиколотки до подушечки стопы.
const BALL: f64 = 0.13;
const THIGH: f64 = 0.42;
const SHIN: f64 = 0.41;
const STRAIGHT: f64 = THIGH + SHIN - 0.004;
const LONGEST_STEP: f64 = 1.16;
const LONGEST_LOW_STEP: f64 = 0.78;

const fn foot(x: f64, y: f64, z: f64, toe: f64) -> Foot {
    Foot { x, y, z, toe }
}

/// Левая чуть впереди, как стоят с оружием.
const STAND: [Foot; 2] = [foot(0.13, ANKLE, 0.12, 0.0), foot(-0.15, ANKLE, -0.13, 0.0)];
/// На одном колене.
const KNEEL: [Foot; 2] = [foot(0.14, ANKLE, 0.3, 0.0), foot(-0.13, 0.185, -0.36, -58.0)];
const SLIDE: [Foot; 2] = [foot(0.1, 0.12, 0.74, 34.0), foot(-0.24, 0.13, 0.06, -8.0)];
const DECK: [Foot; 2] = [foot(0.05, ANKLE, 0.2, 0.0), foot(-0.06, ANKLE, -0.18, 0.0)];
/// В прыжке: одно колено подтянуто, вторая нога сзади.
const JUMP: [Foot; 2] = [foot(0.11, 0.4, 0.16, -14.0), foot(-0.12, 0.24, -0.24, -34.0)];

/// Насколько таз ниже.
mod drop {
    pub const STAND: f64 = 0.022;
    pub const WALK: f64 = 0.008;
    pub const KNEEL: f64 = 0.43;
    pub const CREEP: f64 = 0.36;
    pub const SLIDE: f64 = 0.66;
    pub const RUN: f64 = 0.045;
    pub const JUMP: f64 = 0.04;
}

impl Foot {
    fn mix(self, to: Self, part: f64) -> Self {
        Self { x: lerp(self.x, to.x, part), y: lerp(self.y, to.y, part), z: lerp(self.z, to.z, part), toe: lerp(self.toe, to.toe, part) }
    }
}

fn side_of(leg: usize) -> f64 {
    if leg == 0 { 1.0 } else { -1.0 }
}

/// Гладко ведёт от одного значения к другому, выходя и приходя с заданным наклоном.
fn hermite(from: f64, to: f64, slope: f64, t: f64) -> f64 {
    let (t2, t3) = (t * t, t * t * t);
    (2.0 * t3 - 3.0 * t2 + 1.0) * from + (t3 - 2.0 * t2 + t) * slope + (3.0 * t2 - 2.0 * t3) * to + (t3 - t2) * slope
}

/// Носок стоит на месте, пятка поднята на столько градусов: где при этом щиколотка, вверх и вперёд.
fn roll(toe: f64) -> [f64; 2] {
    let (s, c) = (sin(-toe / DEGREES), cos(toe / DEGREES));
    [BALL * s + ANKLE * c, ANKLE * s + BALL * (1.0 - c)]
}

/// Ступня на своём круге, без `x`. Пока стоит, едет назад ровно со скоростью тела, поэтому по земле не скользит.
fn foot_at(at: f64, &Body { pace, cadence, running, backing, .. }: &Body, low: f64) -> Foot {
    let duty = duty_of(running);
    let travel = min(lerp(LONGEST_STEP, LONGEST_LOW_STEP, low), (pace / cadence) * duty);
    let brisk = lerp(0.55, 1.0, clamp(pace / 2.0, 0.0, 1.0));
    let behind = if backing { 0.02 } else { -0.11 * brisk };
    let (strikes, pushes) = if backing { (-12.0, -8.0) } else { (lerp(18.0, 5.0, running) * brisk, -lerp(38.0, 48.0, running) * brisk) };
    if at < duty {
        let part = at / duty;
        let strike = strikes * (1.0 - smooth(clamp(part / 0.22, 0.0, 1.0)));
        let toe = strike + pushes * smooth(clamp((part - 0.35) / 0.65, 0.0, 1.0));
        let [y, z] = roll(min(0.0, toe));
        return Foot { x: 0.0, z: travel * (0.5 - part) + behind + z, y: y + max(0.0, strike) * 0.0012, toe };
    }
    let [heel_y, heel_z] = roll(pushes);
    let part = (at - duty) / (1.0 - duty);
    let slope = -travel * ((1.0 - duty) / duty) * lerp(0.7, 0.3, running);
    let lift = lerp(0.07, 0.27, running) * (1.0 - 0.35 * low) * if backing { 0.6 } else { 1.0 };
    let [end_y, end_z] = roll(min(0.0, strikes));
    Foot {
        x: 0.0,
        z: hermite(-travel / 2.0 + heel_z, travel / 2.0 + end_z, slope, part) + behind,
        y: lerp(heel_y, end_y, smooth(part)) + lift * sin(PI * pow(part, lerp(0.85, 0.72, running))),
        toe: lerp(pushes, strikes, smooth(part)),
    }
}

/// Ступни и таз тела. `course`: куда идут ноги относительно таза, в радианах вправо.
pub fn plan_legs(body: &Body, course: f64, Lowness { crouched, sliding, riding }: Lowness) -> ([Foot; 2], Hips) {
    let &Body { phase, running, going, shuffling, air, backing, .. } = body;
    let duty = duty_of(running);
    let (s, c) = (sin(course), cos(course));
    let width = lerp(0.115, 0.075, running) + 0.03 * crouched;
    let still = if riding { DECK } else { STAND };
    let along = if backing { -1.0 } else { 1.0 };
    let feet = [0, 1].map(|leg| {
        let at = (phase + leg as f64 * 0.5) % 1.0;
        let rest = still[leg].mix(KNEEL[leg], crouched);
        let lifted = Foot { y: rest.y + 0.075 * shuffling * max(0.0, sin(at * TAU)), ..rest };
        let step = foot_at(at, body, crouched);
        let walking = Foot {
            x: width * side_of(leg) - step.z * along * s,
            y: step.y,
            z: step.z * along * c,
            toe: step.toe * if backing { 0.35 } else { c.abs() },
        };
        let grounded = lifted.mix(walking, going);
        grounded.mix(SLIDE[leg], sliding).mix(JUMP[leg], air * (1.0 - sliding))
    });

    let middle = (phase - duty / 2.0) * TAU;
    let bob = cos(middle * 2.0) * lerp(0.02, -0.024, running) * going;
    let low = lerp(drop::KNEEL, drop::CREEP, going);
    let upright = drop::STAND + lerp(drop::WALK, drop::RUN, running) * going;
    let drop = lerp(lerp(upright, low, crouched), drop::SLIDE, sliding) - bob * (1.0 - sliding) + drop::JUMP * air + body.dip;
    let sway = cos(middle) * going * (1.0 - sliding);
    let hips = Hips {
        drop,
        shift: sway * lerp(0.026, 0.012, running),
        yaw: -cos(phase * TAU) * lerp(6.0, 11.0, running) * going * (1.0 - sliding) * c,
        roll: sway * lerp(3.0, 2.0, running),
    };
    (feet, hips)
}

/// Углы бедра и колена, при которых щиколотка окажется в нужной точке. `side`: 1 левая, -1 правая.
pub fn bend_leg(foot: Foot, side: f64, Hips { drop, shift, yaw, .. }: Hips) -> ([f64; 2], f64) {
    let twist = yaw / DEGREES;
    let x = (foot.x - shift) * side - HIP_SIDE * cos(twist);
    let y = foot.y - (HIP_HEIGHT - drop);
    let z = foot.z + side * HIP_SIDE * sin(twist);
    let reach = clamp(hypot(&[x, y, z]), 0.2, STRAIGHT);
    let knee = acos(clamp((reach * reach - THIGH * THIGH - SHIN * SHIN) / (2.0 * THIGH * SHIN), -1.0, 1.0));
    let (down, back) = (THIGH + SHIN * cos(knee), -SHIN * sin(knee));
    let aside = asin(clamp(x / max(down, 0.15), -0.7, 0.7));
    let flat = down * cos(aside);
    let forward = atan2(z, max(-y, 0.02)) - atan2(back, flat);
    ([forward * DEGREES, aside * DEGREES], knee * DEGREES)
}

/// Дальше таз за ногами не опускается: приседать на каждом шаге люди не умеют.
const GIVES: f64 = 0.018;
const HIGHEST_HEEL: f64 = -64.0;

/// Сколько ноге не хватает до ступни.
fn missing(foot: Foot, side: f64, Hips { drop, shift, .. }: Hips) -> f64 {
    hypot(&[foot.x - shift - side * HIP_SIDE, HIP_HEIGHT - drop - foot.y, foot.z]) - STRAIGHT
}

/// Нога сзади не достаёт: пятка поднимается выше, а носок остаётся на месте.
fn raise_heel(foot: Foot, side: f64, hips: Hips) -> Foot {
    if foot.z > 0.0 || foot.toe > 0.0 {
        return foot;
    }
    let [start_y, start_z] = roll(foot.toe);
    let mut raised = foot;
    while missing(raised, side, hips) > 0.0 && raised.toe > HIGHEST_HEEL {
        let toe = raised.toe - 3.0;
        let [y, z] = roll(toe);
        raised = Foot { toe, y: foot.y + y - start_y, z: foot.z + z - start_z, ..foot };
    }
    raised
}

/// Чтобы ноги доставали до земли: сначала поднимается пятка, потом чуть опускается таз.
pub fn settle(feet: [Foot; 2], hips: Hips) -> ([Foot; 2], Hips) {
    let raised = [0, 1].map(|leg| raise_heel(feet[leg], side_of(leg), hips));
    let lacking = (0..2).fold(0.0, |most, leg| max(most, missing(raised[leg], side_of(leg), hips)));
    (raised, Hips { drop: hips.drop + min(GIVES, lacking * 1.2), ..hips })
}
