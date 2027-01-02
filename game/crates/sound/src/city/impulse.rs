use shared::js;
use shared::random::Random;

const SILENCE: f64 = 6.9;

/// Отдельное отражение.
#[derive(Clone, Copy, Debug)]
pub struct Echo {
    /// Секунда, на которой оно приходит.
    pub at: f64,
    pub level: f64,
    /// Сторона от -1 до 1.
    pub pan: f64,
}

/// Отзвук места на короткий хлопок.
#[derive(Clone, Copy, Debug)]
pub struct ImpulseShape<'echoes> {
    pub seconds: f64,
    /// За сколько секунд затихает.
    pub decay: f64,
    /// Когда приходит первое эхо.
    pub delay: f64,
    /// Верх в начале и в конце, от 0 до 1.
    pub bright: f64,
    pub dark: f64,
    pub echoes: &'echoes [Echo],
}

/// Левый и правый канал отзвука.
pub fn make_impulse(shape: &ImpulseShape, rate: f64, random: &mut dyn Random) -> [Vec<f32>; 2] {
    let length = js::round(shape.seconds * rate) as usize;
    let start = js::round(shape.delay * rate) as usize;
    [-1.0, 1.0].map(|side| {
        let mut samples = vec![0f32; length];
        let mut smooth = 0.0;
        for (i, sample) in samples.iter_mut().enumerate().skip(start) {
            let time = (i - start) as f64 / rate;
            let openness = shape.dark + (shape.bright - shape.dark) * js::exp((-3.0 * time) / shape.decay);
            smooth += openness * (random.unit() * 2.0 - 1.0 - smooth);
            let rise = js::min(1.0, time / 0.02);
            let end = js::min(1.0, (length - i) as f64 / (0.05 * rate));
            *sample = (smooth * rise * end * js::exp((-SILENCE * time) / shape.decay)) as f32;
        }
        for echo in shape.echoes {
            let share = ((1.0 + side * echo.pan) / 2.0).sqrt();
            let burst = js::round(0.012 * rate) as usize;
            let first = js::round(echo.at * rate) as usize;
            let mut low = 0.0;
            for (i, sample) in samples.iter_mut().skip(first).take(burst).enumerate() {
                low += 0.35 * (random.unit() * 2.0 - 1.0 - low);
                *sample = (f64::from(*sample) + low * echo.level * share * js::exp((-5.0 * i as f64) / burst as f64)) as f32;
            }
        }
        samples
    })
}
