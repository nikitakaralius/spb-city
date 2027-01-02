//! Оружие от бедра в покое: дыхание, поправки рук и редкие движения. Куда летят пули, от этого не зависит.

use std::f64::consts::PI;

use shared::js::{self, clamp, cos, sin};
use shared::math::{Vec3, lerp};
use shared::motion::{approach, smooth};
use shared::random::Random;

use super::catalog::v;
use super::projection::Placing;

/// Что делает игрок в этом кадре.
#[derive(Clone, Copy, Debug)]
pub struct Doing {
    /// м/с
    pub speed: f64,
    /// Целится, стреляет, перезаряжает, копается в рюкзаке: рукам не до этого.
    pub busy: bool,
    pub crouched: f64,
    /// Насколько тяжело оружие, обычный автомат 1.
    pub weight: f64,
}

/// Вдохов в секунду в покое и после долгого бега.
const CALM_BREATH: f64 = 0.24;
const WINDED_BREATH: f64 = 0.62;
const DEEPER: f64 = 1.3;
const INHALE: Placing = Placing::new(v(0.0, 0.0042, 0.0016), v(0.0085, 0.0, 0.003));
/// Мышцы держат ствол короткими поправками, а не качают его волнами: насколько далеко поправка и через сколько секунд следующая.
const REACH: [f64; 6] = [0.002, 0.0016, 0.0016, 0.007, 0.011, 0.014];
const LEAST_WAIT: f64 = 3.0;
const MORE_WAIT: f64 = 4.0;
const MUSCLE_FREQUENCY: f64 = 15.0;
const MUSCLE_DAMPING: f64 = 0.62;
/// Между поправками ствол проседает под своим весом, рад/с.
const SAG: f64 = 0.0015;
const TICK: f64 = 1.0 / 120.0;
/// С такого бега сбивается дыхание, за столько секунд сбивается и возвращается.
const RUNNING: f64 = 5.0;
const WINDED_IN: f64 = 7.0;
const WINDED_OUT: f64 = 6.0;
const WALKING: f64 = 2.2;
const CROUCHED: f64 = 0.45;
/// Время вскидки обычного автомата: тяжёлое оружие вскидывают дольше и держат труднее.
const USUAL_TIME: f64 = 0.21;

#[derive(Debug)]
struct Fidget {
    seconds: f64,
    reach: Placing,
}

/// Перехватил рукоять, осмотрел оружие сбоку, поправил приклад.
const FIDGETS: [Fidget; 3] = [
    Fidget { seconds: 1.3, reach: Placing::new(v(-0.004, 0.007, 0.004), v(0.015, -0.035, 0.085)) },
    Fidget { seconds: 2.1, reach: Placing::new(v(-0.012, 0.01, 0.006), v(0.05, 0.085, -0.15)) },
    Fidget { seconds: 1.2, reach: Placing::new(v(0.002, -0.012, 0.022), v(0.045, 0.01, -0.02)) },
];
const LEAST_PAUSE: f64 = 20.0;
const MORE_PAUSE: f64 = 25.0;

/// Число от -1 до 1, своё для каждой поправки и оси: общих случайных чисел игры не тратит.
fn scattered(n: f64) -> f64 {
    let value = sin(n * 127.1 + 11.7) * 43758.5453;
    (value - value.floor()) * 2.0 - 1.0
}

#[derive(Clone, Copy, Debug, Default)]
struct Muscle {
    value: f64,
    speed: f64,
    target: f64,
}

/// Руки: шесть пружин, которым время от времени дают новую цель. Тяжёлое оружие двигают реже, медленнее и короче.
#[derive(Clone, Debug, Default)]
struct Hands {
    axes: [Muscle; 6],
    wait: f64,
    count: f64,
}

impl Hands {
    fn step(&mut self, dt: f64, weight: f64) {
        self.wait -= dt;
        self.axes[3].target -= SAG * weight * dt;
        if self.wait <= 0.0 {
            self.count += 1.0;
            let first = self.count * 7.0;
            self.wait = (LEAST_WAIT + MORE_WAIT * (scattered(first) + 1.0) / 2.0) * weight;
            for (i, (axis, reach)) in self.axes.iter_mut().zip(REACH).enumerate() {
                axis.target = (reach * scattered(first + i as f64 + 1.0)) / weight;
            }
        }
        let frequency = MUSCLE_FREQUENCY / weight;
        let ticks = (dt / TICK).ceil();
        let tick = dt / ticks;
        for axis in &mut self.axes {
            for _ in 0..ticks as u32 {
                axis.speed += (js::pow(frequency, 2.0) * (axis.target - axis.value) - 2.0 * MUSCLE_DAMPING * frequency * axis.speed) * tick;
                axis.value += axis.speed * tick;
            }
        }
    }

    fn placing(&self) -> Placing {
        let [x, y, z, pitch, yaw, roll] = self.axes.map(|axis| axis.value);
        Placing::new(v(x, y, z), v(pitch, yaw, roll))
    }
}

/// Быстро начинает, плавно возвращает.
fn envelope(part: f64) -> f64 {
    smooth(clamp(part / 0.3, 0.0, 1.0)) * smooth(clamp((1.0 - part) / 0.55, 0.0, 1.0))
}

/// Насколько тяжело держать оружие с таким временем вскидки.
pub fn heaviness(aim_time: f64) -> f64 {
    clamp(aim_time / USUAL_TIME, 0.75, 1.6)
}

#[derive(Clone, Debug)]
pub struct Idle {
    hands: Hands,
    breath: f64,
    winded: f64,
    still: f64,
    free: f64,
    pause: f64,
    age: f64,
    fidget: Option<&'static Fidget>,
}

impl Default for Idle {
    fn default() -> Self {
        Self { hands: Hands::default(), breath: 0.0, winded: 0.0, still: 0.0, free: 0.0, pause: LEAST_PAUSE, age: 0.0, fidget: None }
    }
}

impl Idle {
    fn rest(&mut self, longer: f64) {
        self.fidget = None;
        self.pause = LEAST_PAUSE + MORE_PAUSE * longer;
    }

    fn fidget(&mut self, dt: f64, is_calm: bool, random: &mut dyn Random) {
        const ALL: &[Fidget] = &FIDGETS;
        if !is_calm {
            if self.free < 0.02 {
                self.rest(0.0);
            }
            return;
        }
        if let Some(fidget) = self.fidget {
            self.age += dt;
            if self.age >= fidget.seconds {
                self.rest(random.unit());
            }
            return;
        }
        self.pause -= dt;
        if self.pause > 0.0 {
            return;
        }
        self.fidget = Some(&ALL[((random.unit() * ALL.len() as f64) as usize).min(ALL.len() - 1)]);
        self.age = 0.0;
    }

    pub fn step(&mut self, dt: f64, Doing { speed, busy, crouched, weight }: Doing, random: &mut dyn Random) {
        self.hands.step(dt, weight);
        self.winded = clamp(self.winded + if speed > RUNNING { dt / WINDED_IN } else { -dt / WINDED_OUT }, 0.0, 1.0);
        self.breath = (self.breath + lerp(CALM_BREATH, WINDED_BREATH, self.winded) * dt) % 1.0;
        let steady = 1.0 - CROUCHED * crouched;
        let still = if busy { 0.0 } else { clamp(1.0 - speed / WALKING, 0.0, 1.0) * steady };
        self.still += (still - self.still) * approach(dt, if busy { 16.0 } else { 5.0 });
        let is_calm = !busy && speed < 0.3;
        self.free += (f64::from(u8::from(is_calm)) - self.free) * approach(dt, if is_calm { 6.0 } else { 16.0 });
        self.fidget(dt, is_calm, random);
    }

    pub fn place(&self, held: Placing) -> Placing {
        let lungs = (1.0 - cos(self.breath * 2.0 * PI)) / 2.0 - 0.5;
        let chest = lungs * self.still * (1.0 + DEEPER * self.winded);
        let (reach, act) =
            self.fidget.map_or((Placing::REST, 0.0), |fidget| (fidget.reach, envelope(self.age / fidget.seconds) * self.free));
        let hands = self.hands.placing();
        let moved = |value: Vec3, inhale: Vec3, hands: Vec3, reach: Vec3| value + inhale * chest + hands * self.still + reach * act;
        Placing {
            shift: moved(held.shift, INHALE.shift, hands.shift, reach.shift),
            turn: moved(held.turn, INHALE.turn, hands.turn, reach.turn),
        }
    }
}
