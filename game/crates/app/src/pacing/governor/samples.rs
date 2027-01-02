use super::{Governor, Host, LONG_AGO};

/// Время последних кадров, миллисекунды.
#[derive(Clone, Debug)]
pub(super) struct Samples {
    pub gpu: Vec<f64>,
    pub cpu: Vec<f64>,
    pub submit: Vec<f64>,
    pub recent: Vec<f64>,
    /// кадры во время загрузки
    pub busy: Vec<f64>,
    /// окно, по которому принимается следующее решение
    pub window: Vec<f64>,
    pub window_time: f64,
    pub last_window: Vec<f64>,
    pub last_median: f64,
    /// обычное время кадра до последнего повышения уровня
    pub baseline: Option<f64>,
    pub ignore_until: f64,
    pub good_windows: u32,
    pub bad_windows: u32,
    pub smooth_since: Option<f64>,
    pub stall_at: f64,
    pub hitch_time: f64,
    pub hitches: u32,
}

impl Default for Samples {
    fn default() -> Self {
        Self {
            gpu: vec![],
            cpu: vec![],
            submit: vec![],
            recent: vec![],
            busy: vec![],
            window: vec![],
            window_time: 0.,
            last_window: vec![],
            last_median: 0.,
            baseline: None,
            ignore_until: 0.,
            good_windows: 0,
            bad_windows: 0,
            smooth_since: None,
            stall_at: LONG_AGO,
            hitch_time: 0.,
            hitches: 0,
        }
    }
}

/// Серединное значение; для пустого списка 0.
pub(super) fn median(samples: &[f64]) -> f64 {
    let mut sorted = samples.to_vec();
    sorted.sort_by(f64::total_cmp);
    sorted.get(sorted.len() / 2).copied().unwrap_or(0.)
}

/// Добавляет замер и забывает самый старый, если их больше limit.
pub(super) fn push_limited(samples: &mut Vec<f64>, sample: f64, limit: usize) {
    samples.push(sample);
    if samples.len() > limit {
        samples.remove(0);
    }
}

/// Большинство кадров длится столько, сколько на экране с 30 кадрами в секунду.
pub(super) fn is_mostly_30(samples: &[f64], share: f64) -> bool {
    samples.iter().filter(|&&time| time > 29. && time < 38.).count() as f64 > samples.len() as f64 * share
}

/// Кадры для среднего: редкие рывки его не портят.
pub(super) fn frames_for_mean(window: &[f64], is_mobile: bool) -> Vec<f64> {
    let under = |limit: f64| window.iter().copied().filter(|&time| time < limit).collect::<Vec<_>>();
    let (under_100, under_45) = (under(100.), under(45.));
    let is_mostly_smooth =
        is_mobile && window.len() - under_45.len() < 5 && under_45.len() > 20 && under_45.iter().filter(|&&time| time > 24.).count() < 3;
    if is_mostly_smooth {
        under_45
    } else if under_100.len() as f64 > window.len() as f64 * 0.8 {
        under_100
    } else {
        window.to_vec()
    }
}

impl Samples {
    pub fn gpu_median(&self) -> f64 {
        if self.gpu.len() > 5 { median(&self.gpu) } else { 0. }
    }

    pub fn baseline(&self) -> f64 {
        self.baseline.unwrap_or(17.)
    }

    /// Добавляет кадр в окно; true, когда окна хватает для решения.
    pub fn collect(&mut self, frame: f64, now: f64) -> bool {
        push_limited(&mut self.window, frame, 60);
        self.window_time += frame;
        if now < self.ignore_until && frame < 120. {
            self.window_time = 0.;
            self.window.clear();
            return false;
        }
        let is_long = self.window.len() >= 40 || (self.window.len() >= 10 && self.window_time >= 900.);
        is_long && self.window_time >= 600.
    }

    pub fn close_window(&mut self, median: f64) {
        self.last_median = median;
        self.last_window = std::mem::take(&mut self.window);
        self.window_time = 0.;
    }

    pub fn clear_window(&mut self) {
        self.window.clear();
        self.window_time = 0.;
        (self.bad_windows, self.good_windows) = (0, 0);
    }

    pub fn clear_hitches(&mut self) {
        (self.hitch_time, self.hitches) = (0., 0);
    }
}

impl Governor {
    /// Запоминает рывки на телефоне.
    pub(super) fn track_hitches(&mut self, frame: f64, is_active: bool, host: &mut dyn Host) {
        if !is_active {
            self.forget_inactive_frames(host);
        } else if frame > 120. {
            self.samples.stall_at = self.now;
            self.samples.good_windows = 0;
        }
        if frame > 100. {
            self.samples.hitch_time += frame;
            self.samples.hitches += 1;
        } else {
            self.samples.clear_hitches();
        }
    }

    /// Пауза или меню: незаконченные пробы и замеры не считаются.
    fn forget_inactive_frames(&mut self, host: &mut dyn Host) {
        if let Some(super::phone::Change::Step(step)) = self.phone.trial.take().map(|trial| trial.change) {
            self.quality.step = step;
            self.apply_scale(host);
        }
        self.samples.clear_window();
        self.samples.gpu.clear();
        self.samples.clear_hitches();
        self.samples.stall_at = self.now;
    }
}
