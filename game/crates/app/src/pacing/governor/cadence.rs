/// Пробные кадры: экран держит 30 или 60. Сами кадры при этом не рисуют.
#[derive(Clone, Debug, Default)]
pub(super) struct Cadence {
    /// 30, 60 или 0: неизвестно
    pub rate: u32,
    left: usize,
    retries: u32,
    times: Vec<f64>,
    /// окно само знает частоту: мерить её незачем
    known: Option<u32>,
}

impl Cadence {
    pub fn new(screen_rate: Option<f64>) -> Self {
        Self { known: screen_rate.map(|rate| if rate < 36. { 30 } else { 60 }), ..Self::default() }
    }

    pub fn is_on(&self) -> bool {
        self.left > 0
    }

    pub fn start(&mut self, frames: usize) {
        self.times.clear();
        self.left = if self.known.is_some() { 1 } else { frames };
    }

    pub fn stop(&mut self) {
        self.left = 0;
        self.times.clear();
    }

    pub fn reset(&mut self) {
        self.stop();
        (self.rate, self.retries) = (0, 0);
    }

    /// true: проба закончилась, ответ в `rate`.
    pub fn feed(&mut self, frame: f64) -> bool {
        if self.left == 0 {
            return false;
        }
        self.times.push(frame);
        self.left -= 1;
        if self.left > 0 {
            return false;
        }
        self.rate = self.known.unwrap_or_else(|| self.judge());
        true
    }

    fn judge(&mut self) -> u32 {
        let skipped = if self.times.len() > 3 { 3 } else { 1 };
        let fastest = self.times.iter().skip(skipped).copied().fold(f64::INFINITY, f64::min);
        if fastest > 28. && fastest < 38. {
            return 30;
        }
        if fastest < 24. {
            return 60;
        }
        self.retries += 1;
        if self.retries > 2 { 60 } else { 0 }
    }
}
