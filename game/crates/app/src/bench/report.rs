use super::route::Leg;
use serde::Serialize;

/// Кадр замера, миллисекунды.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Gauge {
    pub leg: Leg,
    /// от прошлого кадра
    pub time: f64,
    /// от начала кадра до его отправки
    pub work: f64,
    /// из них процессор работал на игру; None: узнать негде
    pub cpu: Option<f64>,
    /// работала видеокарта; None: она своё время не меряет или не ответила
    pub gpu: Option<f64>,
}

/// Чем и на чём мерили.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Machine {
    pub build: String,
    pub gpu: String,
    pub screen: String,
    pub quality: usize,
    pub sharpness: f64,
    /// секунд от запуска до готового города
    pub loading: f64,
}

/// Дольше этого кадр чувствуется как рывок, мс.
const HITCH: f64 = 50.;
/// Доля самых долгих кадров, по которой видно, есть ли запас.
const SLOW: f64 = 0.95;

/// Сводка по ряду чисел.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
pub struct Spread {
    pub usual: f64,
    pub slow: f64,
    pub worst: f64,
}

fn share(sorted: &[f64], part: f64) -> f64 {
    let at = (sorted.len() as f64 * part).floor() as usize;
    sorted.get(at.min(sorted.len().saturating_sub(1))).copied().unwrap_or(0.)
}

impl Spread {
    fn of(mut values: Vec<f64>) -> Self {
        values.sort_by(f64::total_cmp);
        Self { usual: share(&values, 0.5), slow: share(&values, SLOW), worst: share(&values, 1.) }
    }
}

fn rate<'a>(frames: impl Iterator<Item = &'a Gauge>) -> f64 {
    let (count, time) = frames.fold((0., 0.), |(count, time), frame| (count + 1., time + frame.time));
    if count > 0. { count * 1000. / time } else { 0. }
}

/// Итог замера: сводка теми же числами, что у старой игры, и каждый кадр.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Report {
    #[serde(flatten)]
    pub machine: Machine,
    pub fps: f64,
    pub fps_street: f64,
    pub fps_sky: f64,
    pub frame: Spread,
    pub work: Spread,
    pub cpu_time: Option<Spread>,
    pub gpu_time: Option<Spread>,
    /// кадров дольше 50 мс
    pub hitches: usize,
    pub frames: Vec<Gauge>,
}

impl Report {
    pub fn new(frames: Vec<Gauge>, machine: Machine) -> Self {
        let known = |times: Vec<f64>| (!times.is_empty()).then(|| Spread::of(times));
        let of_leg = |leg| rate(frames.iter().filter(move |frame| frame.leg == leg));
        Self {
            fps: rate(frames.iter()),
            fps_street: of_leg(Leg::Street),
            fps_sky: of_leg(Leg::Sky),
            frame: Spread::of(frames.iter().map(|frame| frame.time).collect()),
            work: Spread::of(frames.iter().map(|frame| frame.work).collect()),
            cpu_time: known(frames.iter().filter_map(|frame| frame.cpu).collect()),
            gpu_time: known(frames.iter().filter_map(|frame| frame.gpu).collect()),
            hitches: frames.iter().filter(|frame| frame.time > HITCH).count(),
            machine,
            frames,
        }
    }

    /// Вердикт для человека.
    pub fn verdict(&self) -> &'static str {
        match self.fps_street.min(self.fps_sky) {
            fps if fps >= 50. => "Пойдёт отлично",
            fps if fps >= 30. => "Играть можно",
            _ => "Будет тормозить",
        }
    }
}
