use super::{Governor, Host, LONG_AGO, Window};

/// Решения на компьютере и на телефоне с повышенным уровнем.
#[derive(Clone, Debug)]
pub(super) struct Desktop {
    /// упрощение, которое откатят, если кадр не ускорился
    pub trial: Option<Trial>,
    pub stuck_since: f64,
    pub stuck_retries: u32,
    pub slow: u32,
    pub fast: u32,
    pub has_restored_at_30: bool,
    /// ступень чёткости и экономия до 30 кадров в секунду
    pub before_30: (usize, u8),
    pub reverted_at: f64,
    pub previous: Option<Previous>,
    /// уровень и ступень, на которые перейти сразу после входа в город
    pub planned_start: Option<(usize, usize)>,
    /// повышения без замера видеокарты: каждое следующее ждёт дольше
    pub blind_upgrades: usize,
    pub recoveries: u32,
    pub limit_raises: u32,
    pub was_downgraded: bool,
    pub was_busy: bool,
    /// время кадра и ступень до упрощения при загрузке
    pub busy_downgrade: Option<(f64, usize)>,
}

impl Default for Desktop {
    fn default() -> Self {
        Self {
            trial: None,
            stuck_since: 0.,
            stuck_retries: 0,
            slow: 0,
            fast: 0,
            has_restored_at_30: false,
            before_30: (0, 0),
            reverted_at: LONG_AGO,
            previous: None,
            planned_start: None,
            blind_upgrades: 0,
            recoveries: 0,
            limit_raises: 0,
            was_downgraded: false,
            was_busy: false,
            busy_downgrade: None,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Simpler {
    /// прежняя ступень чёткости
    Blur(usize),
    /// прежняя экономия
    Economy(u8),
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Trial {
    pub before: Simpler,
    pub frame: f64,
    pub was_mostly_30: bool,
}

/// Что было до понижения уровня.
#[derive(Clone, Copy, Debug)]
pub(super) struct Previous {
    pub level: usize,
    pub step: usize,
    pub frame: f64,
}

impl Governor {
    /// Экран держит 30: экономить незачем, картинка снова самая резкая.
    fn enter_cap_30(&mut self, host: &mut dyn Host) {
        self.desktop.trial = None;
        if !self.desktop.has_restored_at_30 {
            self.desktop.before_30 = (self.quality.step, self.quality.economy);
            (self.quality.step, self.quality.economy) = (0, 0);
            host.set_economy(0);
            self.apply_scale(host);
        }
        self.quality.is_capped_30 = true;
        self.desktop.slow = 0;
        self.discard_samples(500.);
    }

    /// true: кадр ушёл на пробу экрана и больше ни на что не годится.
    pub(super) fn feed_cadence(&mut self, frame: f64, host: &mut dyn Host) -> bool {
        if !self.cadence.is_on() {
            return false;
        }
        if self.cadence.feed(frame) && !self.setup.is_mobile {
            if self.cadence.rate == 30 && self.whole_work() > 26. {
                self.cadence.rate = 60;
            }
            if self.cadence.rate == 30 {
                self.enter_cap_30(host);
            } else {
                self.discard_samples(if self.cadence.rate > 0 { 300. } else { 1500. });
            }
        }
        true
    }

    /// Помогло ли последнее упрощение; бесполезное откатывает. true: решение принято.
    fn judge_trial(&mut self, trial: Trial, frame: f64, is_steady_30: bool, host: &mut dyn Host) -> bool {
        let enough = match trial.before {
            Simpler::Blur(step) if self.quality.step > step + 1 => 0.87,
            _ => 0.93,
        };
        if frame <= 18.4 || frame <= trial.frame * enough {
            return false;
        }
        match trial.before {
            Simpler::Blur(step) => {
                self.quality.step = step;
                self.apply_scale(host);
                self.desktop.reverted_at = self.now;
            }
            Simpler::Economy(economy) => {
                self.quality.economy = economy;
                host.set_economy(economy);
                if is_steady_30 && trial.was_mostly_30 && self.whole_work() < 26. {
                    self.enter_cap_30(host);
                    return true;
                }
                self.quality.is_stuck = true;
            }
        }
        self.discard_samples(500.);
        true
    }

    /// Экран уже на 30 кадрах: не ускорился ли он и хватает ли сил.
    fn keep_cap_30(&mut self, window: &Window, host: &mut dyn Host) {
        let frame = window.median;
        if frame < 26. {
            self.quality.is_capped_30 = false;
            self.cadence.reset();
            self.discard_samples(300.);
            return;
        }
        if frame > 38. {
            self.desktop.slow += if frame > 50. { 2 } else { 1 };
            if self.desktop.slow > 3 {
                self.give_up_cap_30(host);
            }
            return;
        }
        self.desktop.slow = 0;
        let has_reserve = self.quality.is_auto
            && !self.desktop.has_restored_at_30
            && window.gpu > 0.
            && window.gpu < 9.
            && window.cpu < 12.
            && host.level() < self.quality.level_limit
            && !host.is_queued()
            && !host.is_building();
        self.desktop.fast = if has_reserve { self.desktop.fast + 1 } else { 0 };
        if self.desktop.fast > 7 {
            self.desktop.fast = 0;
            self.switch_level(host.level() + 1, 0, host);
        }
    }

    fn give_up_cap_30(&mut self, host: &mut dyn Host) {
        self.desktop.slow = 0;
        if self.desktop.has_restored_at_30 || self.desktop.before_30 == (0, 0) {
            self.quality.is_capped_30 = false;
            self.desktop.reverted_at = LONG_AGO;
            self.quality.is_stuck = false;
        } else {
            self.desktop.has_restored_at_30 = true;
            (self.quality.step, self.quality.economy) = self.desktop.before_30;
            host.set_economy(self.quality.economy);
            self.apply_scale(host);
        }
        self.discard_samples(300.);
    }

    /// Экран с 30 кадрами в секунду. true: остальные правила в этом окне не нужны.
    pub(super) fn adapt_desktop_30(&mut self, window: &Window, host: &mut dyn Host) -> bool {
        let is_steady_30 = self.is_mostly_30();
        if self.quality.is_capped_30 {
            self.keep_cap_30(window, host);
            return true;
        }
        if let Some(trial) = self.desktop.trial.take()
            && self.judge_trial(trial, window.median, is_steady_30, host)
        {
            return true;
        }
        let is_30 = window.median > 29. && window.median < 38. && is_steady_30;
        if !is_30 || self.cadence.rate == 60 || self.quality.is_half_rate {
            return false;
        }
        if self.cadence.rate == 30 {
            self.enter_cap_30(host);
        } else {
            self.cadence.start(3);
        }
        true
    }
}
