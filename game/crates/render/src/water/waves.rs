use super::SeaMap;
use gpu::shaders::engine::page::water::shaders::SEA_WAVES;
use shared::city::{CITY_MIN_X, CITY_MIN_Y, TILE_COLUMNS, TILE_ROWS, TILE_SIZE};
use shared::js;
use shared::math::{clamp01, length2};
use shared::shader_text::{Define, fill_slots, with_defines};
use std::f64::consts::PI;
use std::sync::OnceLock;

pub(super) const CITY_WIDTH: f64 = TILE_COLUMNS as f64 * TILE_SIZE;
pub(super) const CITY_HEIGHT: f64 = TILE_ROWS as f64 * TILE_SIZE;
pub(super) const CITY_TOP: f64 = CITY_MIN_Y + CITY_HEIGHT;

/// Направление в градусах, длина, высота и сдвиг.
const SPECTRUM: [[f64; 4]; 5] =
    [[14.0, 19.0, 0.085, 0.0], [47.0, 11.3, 0.07, 2.1], [-25.0, 7.1, 0.05, 4.2], [78.0, 4.4, 0.032, 1.3], [-52.0, 2.7, 0.02, 5.1]];

/// Одна из волн, из которых складывается рябь.
#[derive(Clone, Copy, Debug)]
struct Wave {
    x: f64,
    y: f64,
    speed: f64,
    amplitude: f64,
    phase: f64,
    length: f64,
}

impl Wave {
    fn angle(&self, x: f64, y: f64, time: f64) -> f64 {
        self.x * x + self.y * y - self.speed * time + self.phase
    }

    /// Высота и уклон в шейдере. Издалека мелкие волны гаснут.
    fn shader(&self) -> String {
        let number = |value: f64| js::to_fixed(value, 6);
        let [x, y] = [self.x, self.y].map(number);
        format!(
            "  q = ({x}) * p.x + ({y}) * p.y - {} * t + {};
  k = cos(q);
  m = {} * (1.0 - smoothstep({}, {}, c));
  r += m * vec3f(k + 0.3 * (2.0 * k * k - 1.0), -sin(q) * (1.0 + 1.2 * k) * vec2f({x}, {y}));
",
            number(self.speed),
            number(self.phase),
            number(self.amplitude),
            number(self.length * 0.2),
            number(self.length * 0.5),
        )
    }
}

// круг в старой игре взят с семью знаками, от этого зависят все волны
#[allow(clippy::approx_constant)]
const CIRCLE: f64 = 6.2831853;

fn waves() -> &'static [Wave; 5] {
    static WAVES: OnceLock<[Wave; 5]> = OnceLock::new();
    WAVES.get_or_init(|| {
        SPECTRUM.map(|[degrees, length, amplitude, phase]| {
            let number = CIRCLE / length;
            let angle = degrees * PI / 180.0;
            Wave { x: js::cos(angle) * number, y: js::sin(angle) * number, speed: f64::sqrt(9.81 * number), amplitude, phase, length }
        })
    })
}

/// Функция `seaW` для шейдеров: те же волны, что у [`Sea`].
pub fn wave_shader() -> &'static str {
    static SHADER: OnceLock<String> = OnceLock::new();
    SHADER.get_or_init(|| {
        let sum: String = waves().iter().map(Wave::shader).collect();
        let source = fill_slots(SEA_WAVES, &[("waveSum", &sum)]).expect("место для волн в шейдере есть");
        let number = |value: f64| js::to_fixed(value, 6);
        let (left, top) = (format!("({})", number(CITY_MIN_X)), format!("({})", number(CITY_TOP)));
        let (width, height) = (number(CITY_WIDTH), number(CITY_HEIGHT));
        with_defines(
            &source,
            &[
                ("CITY_LEFT", Define::Text(&left)),
                ("CITY_WIDTH", Define::Text(&width)),
                ("CITY_TOP", Define::Text(&top)),
                ("CITY_HEIGHT", Define::Text(&height)),
            ],
        )
    })
}

/// Волна от взрыва или упавшей громады: кольцо, которое расходится 16 секунд.
#[derive(Clone, Copy, Debug)]
struct BigWave {
    x: f64,
    y: f64,
    start: f64,
    strength: f64,
}

/// Вода города: время, сила волн, карта простора и течения.
#[derive(Clone, Debug)]
pub struct Sea {
    time: f64,
    pub wave_strength: f64,
    /// 0 обычно, 1 в наводнение
    pub flood: f64,
    /// None, пока карта города не нарисована
    pub map: Option<SeaMap>,
    big_waves: Vec<BigWave>,
}

impl Default for Sea {
    fn default() -> Self {
        Self { time: 0.0, wave_strength: 1.0, flood: 0.0, map: None, big_waves: Vec::new() }
    }
}

impl Sea {
    /// Секунды волн.
    pub fn time(&self) -> f64 {
        self.time
    }

    /// Ставит время; отжившие большие волны забываются.
    pub fn set_time(&mut self, time: f64) {
        self.time = time;
        self.big_waves.retain(|wave| (0.0..=16.0).contains(&(time - wave.start)));
    }

    /// Простор от 0 в канале до 1 в заливе.
    pub fn openness(&self, x: f64, y: f64) -> f64 {
        self.map.as_ref().map_or(1.0, |map| map.openness(x, y))
    }

    /// Течение: на восток и на север.
    pub fn flow(&self, x: f64, y: f64) -> [f64; 2] {
        self.map.as_ref().map_or([0.0; 2], |map| map.flow(x, y))
    }

    pub fn add_big_wave(&mut self, x: f64, y: f64, strength: f64) {
        if self.wave_strength < 0.05 {
            return;
        }
        if self.big_waves.len() > 7 {
            self.big_waves.remove(0);
        }
        self.big_waves.push(BigWave { x, y, start: self.time, strength });
    }

    fn big_wave_height(&self, x: f64, y: f64) -> f64 {
        let mut height = 0.0;
        for wave in self.big_waves.iter().rev() {
            let age = self.time - wave.start;
            let distance = length2(x - wave.x, y - wave.y);
            let phase = (distance - 3.0 - 8.0 * age) / 8.0;
            if (0.0..=16.0).contains(&age) && phase > -3.0 && phase < 3.0 {
                height += wave.strength
                    * js::exp(-phase * phase)
                    * js::cos(phase * 1.7)
                    * f64::sqrt(12.0 / (12.0 + distance))
                    * (1.0 - age / 16.0);
            }
        }
        height
    }

    fn amplitude(&self, x: f64, y: f64, time: f64) -> f64 {
        let strength = (0.22 + 0.78 * js::max(self.openness(x, y), self.flood * 0.45)) * self.wave_strength;
        let gust = 0.75 + 0.25 * js::sin(x * 0.021 + y * 0.034 + time * 0.11) * js::sin(y * 0.017 - x * 0.029 - time * 0.07);
        strength * gust
    }

    /// Высота волны над уровнем воды сейчас.
    pub fn height(&self, x: f64, y: f64) -> f64 {
        self.height_at(x, y, self.time)
    }

    pub fn height_at(&self, x: f64, y: f64, time: f64) -> f64 {
        let mut sum = 0.0;
        for wave in waves() {
            let cos = js::cos(wave.angle(x, y, time));
            sum += wave.amplitude * (cos + 0.3 * (2.0 * cos * cos - 1.0));
        }
        sum * self.amplitude(x, y, time) + self.big_wave_height(x, y)
    }

    /// Насколько вода в точке подо льдом, от 0 до 1. Зимой канал замерзает целиком, в заливе остаются полыньи.
    pub fn ice_cover(&self, x: f64, y: f64) -> f64 {
        let openness = self.openness(x, y);
        let noise = 0.5
            + 0.3 * js::sin(x * 0.0061 + 1.7 * js::sin(y * 0.0043)) * js::sin(y * 0.0078 + 1.3 * js::sin(x * 0.0052 + 2.0))
            + 0.12 * js::sin(x * 0.031 + y * 0.017) * js::sin(y * 0.029 - x * 0.011);
        let t = clamp01((noise + (1.0 - openness) * 0.3 - 0.36) / 0.14);
        t * t * (3.0 - 2.0 * t)
    }
}

/// Случайное на вид число от 0 до 1 для места: одно и то же при каждом вызове.
pub fn sin_hash(x: f64, y: f64) -> f64 {
    let wave = js::sin(x * 127.1 + y * 311.7) * 43758.5453;
    wave - wave.floor()
}
