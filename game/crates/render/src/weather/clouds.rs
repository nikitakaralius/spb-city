use crate::sky::WeatherKind;
use crate::time_of_day::TimeOfDay;
use gpu::scene::{TextureKey, Uniform, Uniforms};
use shared::js;
use shared::math::{Vec3, Vec4, lerp};

/// Куда и как быстро несёт облака, метров в секунду на восток и на юг.
pub(super) const CLOUD_WIND: [f64; 2] = [7.5, -3.2];

/// Четвёрка, которую ещё не заполнили.
pub(super) const UNSET: Vec4 = Vec4::new(0.0, 0.0, 0.0, 1.0);

/// Низ и верх слоя, густота, плотность, слоистость, рваность, перистые, темнота.
pub(super) type CloudShape = [f64; 8];

/// Форма облаков под погодой.
pub(super) fn shape_of(kind: WeatherKind, time: Option<TimeOfDay>) -> CloudShape {
    match kind {
        WeatherKind::Clear => time.and_then(clear_shape).unwrap_or([1250.0, 2900.0, 0.42, 0.075, 0.0, 0.42, 0.6, 0.0]),
        WeatherKind::Cloud => [1050.0, 3000.0, 0.63, 0.085, 0.25, 0.36, 0.4, 0.2],
        WeatherKind::Rain => [700.0, 2300.0, 0.74, 0.055, 0.55, 0.3, 0.0, 0.4],
        WeatherKind::Storm => [650.0, 4600.0, 0.67, 0.07, 0.15, 0.42, 0.0, 0.72],
        WeatherKind::Snow => [700.0, 1800.0, 0.86, 0.03, 1.0, 0.15, 0.0, 0.25],
        WeatherKind::Aurora => [1500.0, 2600.0, 0.17, 0.03, 0.0, 0.36, 0.12, 0.0],
    }
}

/// У каждого времени суток свои ясные облака. Закату хватает общих.
fn clear_shape(time: TimeOfDay) -> Option<CloudShape> {
    Some(match time {
        TimeOfDay::Dawn => [1700.0, 2500.0, 0.3, 0.05, 0.2, 0.5, 1.0, 0.0],
        TimeOfDay::Day => [1250.0, 2900.0, 0.375, 0.075, 0.0, 0.42, 0.4, 0.0],
        TimeOfDay::Dusk => return None,
        TimeOfDay::Autumn => [1050.0, 2600.0, 0.44, 0.07, 0.2, 0.55, 0.8, 0.0],
        TimeOfDay::White => [1800.0, 2500.0, 0.37, 0.045, 0.65, 0.45, 0.95, 0.0],
        TimeOfDay::Night => [1250.0, 2700.0, 0.35, 0.06, 0.1, 0.42, 0.5, 0.0],
        TimeOfDay::Winter => [800.0, 1500.0, 0.42, 0.05, 0.8, 0.34, 0.3, 0.0],
        TimeOfDay::Frost => [800.0, 1500.0, 0.47, 0.05, 0.8, 0.34, 0.6, 0.0],
    })
}

/// Сдвиг узора: облака разного времени суток не повторяют друг друга.
pub(super) fn offset_of(time: TimeOfDay) -> [f64; 2] {
    match time {
        TimeOfDay::Dawn => [41000.0, -9000.0],
        TimeOfDay::Day => [-23000.0, 17000.0],
        TimeOfDay::Dusk => [0.0, 0.0],
        TimeOfDay::Autumn => [63000.0, 31000.0],
        TimeOfDay::White => [-52000.0, -38000.0],
        TimeOfDay::Night => [15000.0, 72000.0],
        TimeOfDay::Winter => [88000.0, -61000.0],
        TimeOfDay::Frost => [-77000.0, 54000.0],
    }
}

/// Откуда и когда снят нарисованный купол неба.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Capture {
    pub eye: Vec3,
    pub time: f64,
}

impl Capture {
    /// На сколько купол сдвинулся с тех пор: игрок прошёл, облака унесло.
    pub fn shift(&self, now: f64, eye: Vec3, cloud_height: f64) -> Vec3 {
        let inverse = 1.0 / js::max(300.0, cloud_height - eye.y);
        let age = now - self.time;
        let part = |from: f64, to: f64, wind: f64| (to - from - wind * age) * inverse;
        Vec3::new(part(self.eye.x, eye.x, CLOUD_WIND[0]), 0.0, part(self.eye.z, eye.z, CLOUD_WIND[1]))
    }
}

const LIGHT: [&str; 10] = ["uSun", "uSunC", "uAmbT", "uAmbB", "uZen", "uHor", "uHr2", "uGlow", "uNight", "uWinter"];

/// Значения шейдеров облаков. Свет в них свой: купол рисуется несколько кадров и не должен мигать.
#[derive(Debug)]
pub(super) struct CloudUniforms {
    light: Uniforms,
    /// объём с шумом
    pub noise: Uniform,
    /// низ, верх, густота, плотность
    pub layer: Uniform,
    /// слоистость, рваность, перистые, темнота
    pub look: Uniform,
    /// сияние, время и сдвиг узора
    pub aurora: Uniform,
    pub origin: Uniform,
    pub jitter: Uniform,
    /// шагов луча
    pub steps: Uniform,
    /// сдвиг прошлого купола и его доля
    pub last_shift: Uniform,
    pub last_dome: Uniform,
}

impl CloudUniforms {
    fn new(shared: &Uniforms) -> Self {
        let light = LIGHT.iter().fold(Uniforms::new(), |light, name| {
            light.with(name, shared.get(name).unwrap_or_else(|| panic!("нет общего значения {name}")).get())
        });
        Self {
            light,
            noise: Uniform::new(None::<TextureKey>),
            layer: Uniform::new(UNSET),
            look: Uniform::new(UNSET),
            aurora: Uniform::new(UNSET),
            origin: Uniform::new(Vec3::ZERO),
            jitter: Uniform::new(0),
            steps: Uniform::new(40),
            last_shift: Uniform::new(UNSET),
            last_dome: Uniform::new(None::<TextureKey>),
        }
    }

    /// Всё вместе, по именам из шейдеров.
    pub fn all(&self) -> Uniforms {
        self.light
            .clone()
            .with_shared("uN3", &self.noise)
            .with_shared("uK0", &self.layer)
            .with_shared("uK1", &self.look)
            .with_shared("uK2", &self.aurora)
            .with_shared("uO", &self.origin)
            .with_shared("uJ", &self.jitter)
            .with_shared("uNs", &self.steps)
            .with_shared("uAc", &self.last_shift)
            .with_shared("uPv", &self.last_dome)
    }

    /// Запоминает свет, при котором рисуется новый купол.
    pub fn copy_light(&self, shared: &Uniforms) {
        for (name, uniform) in self.light.iter() {
            if let Some(source) = shared.get(name) {
                uniform.set(source.get());
            }
        }
    }

    /// Насколько цвет ушёл от того, при котором рисовали.
    pub fn drift(&self, name: &str, shared: &Uniforms) -> f64 {
        self.color(name).distance(read_color(shared, name))
    }

    pub fn color(&self, name: &str) -> Vec3 {
        read_color(&self.light, name)
    }
}

pub(super) fn read_color(uniforms: &Uniforms, name: &str) -> Vec3 {
    uniforms.get(name).unwrap_or_else(|| panic!("нет общего значения {name}")).vec3()
}

/// Облака: их форма, значения шейдеров и снятые купола.
#[derive(Debug)]
pub(super) struct Clouds {
    pub uniforms: CloudUniforms,
    pub shape: CloudShape,
    pub offset: [f64; 2],
    pub older: Capture,
    pub newer: Capture,
    /// столько куполов ещё рисовать побыстрее
    pub urgent: u32,
    /// сколько куполов уже нарисовано
    pub domes: u32,
}

impl Clouds {
    pub fn new(shared: &Uniforms) -> Self {
        Self {
            uniforms: CloudUniforms::new(shared),
            shape: shape_of(WeatherKind::Clear, None),
            offset: [0.0; 2],
            older: Capture::default(),
            newer: Capture::default(),
            urgent: 2,
            domes: 0,
        }
    }

    pub fn hurry(&mut self, domes: u32) {
        self.urgent = self.urgent.max(domes);
    }

    pub fn step_shape(&mut self, goal: &CloudShape, part: f64) {
        for (value, goal) in self.shape.iter_mut().zip(goal) {
            *value = lerp(*value, *goal, part);
        }
    }

    /// Сдвиг узора, который накопил ветер.
    pub fn drift(&self, now: f64) -> [f64; 2] {
        [0, 1].map(|axis| -CLOUD_WIND[axis] * now + self.offset[axis])
    }

    /// Ставит начало узора под игрока.
    pub fn place(&self, now: f64, eye: Vec3) {
        let part = |place: f64, axis: usize| place - CLOUD_WIND[axis] * now + self.offset[axis];
        self.uniforms.origin.set(Vec3::new(part(eye.x, 0), eye.y, part(eye.z, 1)));
    }

    /// Передаёт форму шейдерам. На высоте облака приподнимаются над игроком; отдаёт их новую высоту.
    pub fn raise(&self, eye: Vec3, thinning: f64) -> f64 {
        let [low, high, coverage, density, layers, ragged, cirrus, dark] = self.shape;
        let lift = js::max(0.0, eye.y + 550.0 - low);
        self.uniforms.layer.set(Vec4::new(low + lift, high + lift, coverage - thinning, density));
        self.uniforms.look.set(Vec4::new(layers, ragged, cirrus, dark));
        low + lift + 420.0
    }

    /// Сдвигает снятые купола на движение игрока и ветер.
    pub fn shift_captures(&self, shared: &Uniforms, now: f64, eye: Vec3, cloud_height: f64) {
        shared.set("uCa", self.older.shift(now, eye, cloud_height));
        shared.set("uCb", self.newer.shift(now, eye, cloud_height));
    }
}
