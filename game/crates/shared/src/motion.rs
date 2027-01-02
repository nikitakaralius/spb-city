//! Движение: сглаживание, ровный шаг, куда тело движется на самом деле.

use crate::js;

/// Бег движка, м/с: от него считаются доли.
pub const ENGINE_RUN: f64 = 11.0;
/// Высота деки самоката: на ней едут стоя.
pub const DECK: f64 = 0.15;

/// Доли от бега движка.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Run {
    pub run: f64,
    /// Рывок.
    pub dash: f64,
}

impl Run {
    pub const CITY: Self = Self { run: 1.0, dash: 1.2 };
    /// В бою бегают медленнее, иначе машины не нужны.
    pub const BATTLE: Self = Self { run: 7.0 / ENGINE_RUN, dash: 8.5 / ENGINE_RUN };
}

/// Стойка игрока.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Stance {
    #[default]
    Stand,
    Crouch,
    Slide,
    Ride,
}

impl Stance {
    /// На сколько метров опускаются глаза и грудь.
    pub const fn lowered(self) -> f64 {
        match self {
            Self::Stand => 0.0,
            Self::Crouch => 0.62,
            Self::Slide => 0.86,
            Self::Ride => -DECK,
        }
    }
}

/// Высота тела для пуль. `low`: на сколько метров оно опустилось.
pub fn body_height(low: f64) -> f64 {
    1.84 - low
}

/// Как движется игрок.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PlayerMode {
    Intro,
    Walk,
    Fly,
    Boat,
    Car,
    Tram,
    Top,
    Roof,
    Sub,
    Plane,
    Glide,
    /// Без купола. Так игрока видят другие, у него самого это `Glide`.
    Fall,
    /// На истребителе. Так игрока видят другие, у него самого это `Fly`.
    Jet,
}

impl PlayerMode {
    /// Каким игрока видят другие: под закрытым куполом он падает. `is_glider_open` пустое, если купола нет.
    pub fn seen_in_air(self, is_glider_open: Option<bool>) -> Self {
        if self == Self::Glide && is_glider_open == Some(false) { Self::Fall } else { self }
    }

    pub fn is_in_air(self) -> bool {
        matches!(self, Self::Glide | Self::Fall)
    }
}

/// Доля пути к цели за кадр при такой скорости сближения.
pub fn approach(dt: f64, rate: f64) -> f64 {
    1.0 - js::exp(-dt * rate)
}

/// Плавный вход и выход на отрезке от 0 до 1.
pub fn smooth(part: f64) -> f64 {
    part * part * (3.0 - 2.0 * part)
}

/// Точка между двумя.
pub fn mix<const SIZE: usize>(from: [f64; SIZE], to: [f64; SIZE], part: f64) -> [f64; SIZE] {
    std::array::from_fn(|i| from[i] + (to[i] - from[i]) * part)
}

const MOVING: f64 = 1.5;

/// Куда на самом деле движется тело: взгляд может смотреть в сторону. Стоящее и падающее без купола повёрнуто по взгляду.
pub fn heading_of(mode: PlayerMode, [vx, vy]: [f64; 2], yaw: f64) -> f64 {
    if mode != PlayerMode::Fall && js::hypot(&[vx, vy]) > MOVING { js::atan2(vx, vy) } else { yaw }
}

/// Копит время кадров и отдаёт его равными шагами: пружины не зависят от частоты кадров.
#[derive(Clone, Debug)]
pub struct FixedStep {
    size: f64,
    rest: f64,
}

impl FixedStep {
    pub const fn new(size: f64) -> Self {
        Self { size, rest: 0.0 }
    }

    /// Зовёт `tick` с длиной шага столько раз, сколько шагов накопилось.
    pub fn advance(&mut self, dt: f64, mut tick: impl FnMut(f64)) {
        self.rest += dt;
        while self.rest >= self.size {
            tick(self.size);
            self.rest -= self.size;
        }
    }
}

/// Пружина, которая догоняет цель: вверх мягко, вниз резче.
#[derive(Clone, Debug)]
pub struct Follower {
    clock: FixedStep,
    value: f64,
    speed: f64,
}

impl Default for Follower {
    fn default() -> Self {
        Self { clock: FixedStep::new(1.0 / 240.0), value: 0.0, speed: 0.0 }
    }
}

impl Follower {
    pub fn step(&mut self, target: f64, dt: f64) {
        let (frequency, damping) = if target > self.value { (15.0, 0.72) } else { (24.0, 0.9) };
        let Self { clock, value, speed } = self;
        clock.advance(dt, |tick| {
            *speed += (js::pow(frequency, 2.0) * (target - *value) - 2.0 * damping * frequency * *speed) * tick;
            *value += *speed * tick;
        });
    }

    pub fn value(&self) -> f64 {
        self.value
    }
}

/// Падение: скорость по земле, взгляд и скорость вниз.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Fall {
    pub vx: f64,
    pub vy: f64,
    pub yaw: f64,
    pub sink: f64,
}

/// Как тело лежит в воздухе без купола.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FallShape {
    /// Тянется вперёд.
    pub reach: f64,
    /// Завалилось вправо.
    pub aside: f64,
    /// Летит головой вниз.
    pub dive: f64,
}

impl From<Fall> for FallShape {
    fn from(Fall { vx, vy, yaw, sink }: Fall) -> Self {
        const STEADY: f64 = 46.0;
        let (sin, cos) = (js::sin(yaw), js::cos(yaw));
        Self {
            reach: js::clamp((vx * sin + vy * cos) / 36.0, -1.0, 1.0),
            aside: js::clamp((vx * cos - vy * sin) / 26.0, -1.0, 1.0),
            dive: js::clamp((sink - STEADY) / 22.0, 0.0, 1.0),
        }
    }
}
