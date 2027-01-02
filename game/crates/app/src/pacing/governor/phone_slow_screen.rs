use super::phone::Phone;
use super::samples::{is_mostly_30, push_limited};
use super::steps::MOBILE_START_STEP;
use super::{Governor, Host};
use render::quality::MOBILE_RESOLUTION_STEPS;

/// Телефон, экран которого держит 30 кадров в секунду.
#[derive(Clone, Debug, Default)]
pub(super) struct PhoneSlowScreen {
    window: Vec<f64>,
    slow_windows: u32,
    overloaded_windows: u32,
    recover_windows: u32,
    step_before: usize,
    economy_before: u8,
    recheck: Recheck,
}

/// Проверка, не стал ли экран снова быстрым.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Recheck {
    #[default]
    Waiting,
    Asked,
    Done,
}

impl Phone {
    fn forget_slow_steps(&mut self) {
        (self.relapses, self.useful_trials) = (0, 0);
        self.slow_step = None;
        self.step_floor = 1;
    }
}

impl Governor {
    /// Сколько займёт кадр на другой ступени.
    fn work_at(&self, work: f64, step: usize, host: &dyn Host) -> f64 {
        work * (0.2 + 0.8 * self.pixel_load(0, step, host) / self.pixel_load(0, self.quality.step, host))
    }

    /// Телефон с экраном на 30 кадров в секунду. true: остальные правила сейчас не нужны.
    pub(super) fn adapt_phone_30(&mut self, frame: f64, is_busy: bool, host: &mut dyn Host) -> bool {
        if self.quality.is_half_rate || host.level() > 0 || host.is_sharpness_chosen() {
            self.slow_screen.slow_windows = 0;
            self.quality.is_capped_30 = false;
            self.slow_screen.window.clear();
            return false;
        }
        if frame < 120. {
            push_limited(&mut self.slow_screen.window, frame, 200);
        }
        let sum: f64 = self.slow_screen.window.iter().sum();
        if sum < 1000. {
            return self.quality.is_capped_30 || (self.slow_screen.slow_windows > 0 && self.cadence.rate != 60);
        }
        let average = sum / self.slow_screen.window.len() as f64;
        let is_30 = is_mostly_30(&self.slow_screen.window, 0.85);
        self.slow_screen.window.clear();
        if self.quality.is_capped_30 {
            return self.keep_phone_30(average, is_30, is_busy, host);
        }
        if is_30 {
            return self.detect_phone_30(host);
        }
        self.slow_screen.slow_windows = 0;
        self.cadence.reset();
        false
    }

    /// Экран снова быстрее 30: возвращается к обычным правилам.
    fn leave_phone_30(&mut self, host: &mut dyn Host) {
        self.quality.is_capped_30 = false;
        (self.slow_screen.recover_windows, self.slow_screen.slow_windows) = (0, 0);
        self.cadence.reset();
        (self.phone.trial, self.phone.return_step) = (None, None);
        self.phone.useless_trials = 0;
        self.phone.forget_slow_steps();
        let work = self.whole_work();
        let mut step = self.quality.step;
        while work > 13. && step < MOBILE_START_STEP && self.work_at(work, step, host) > 13. {
            step += 1;
        }
        self.set_step(step, 300., host);
    }

    /// Подбирает чёткость под 30 кадров в секунду.
    fn fit_step_to_30(&mut self, average: f64, is_30: bool, is_busy: bool, host: &mut dyn Host) {
        let (work, step) = (self.whole_work(), self.quality.step);
        if !is_busy && (average > 38. || work > 26.) {
            self.slow_screen.overloaded_windows += 1;
            if self.slow_screen.overloaded_windows > 3 && step < MOBILE_RESOLUTION_STEPS.len() - 1 {
                self.slow_screen.overloaded_windows = 0;
                self.set_step(step + 1, 500., host);
            }
            return;
        }
        self.slow_screen.overloaded_windows = 0;
        let has_settled = self.now - self.quality.changed_at > if step < MOBILE_START_STEP { 6000. } else { 1500. };
        if is_30 && work > 0. && step > 1 && has_settled {
            let target = (1..step).find(|&sharper| self.work_at(work, sharper, host) <= 20.).unwrap_or(step);
            if target < step && self.may_resize(host) {
                self.set_step(target, 500., host);
            }
        }
    }

    /// Экран уже на 30 кадрах. false: дальше нужны обычные правила.
    fn keep_phone_30(&mut self, average: f64, is_30: bool, is_busy: bool, host: &mut dyn Host) -> bool {
        if average < 25. {
            self.slow_screen.recover_windows += 1;
            if self.slow_screen.recover_windows > 1 {
                self.leave_phone_30(host);
            }
            return self.quality.is_capped_30;
        }
        if self.slow_screen.recheck == Recheck::Asked {
            self.slow_screen.recheck = Recheck::Done;
            if self.cadence.rate == 60 {
                self.quality.is_capped_30 = false;
                self.slow_screen.slow_windows = 0;
                self.phone.forget_slow_steps();
                self.discard_samples(300.);
                return false;
            }
            self.cadence.rate = 30;
        }
        let is_smooth_for_long = self.samples.smooth_since.is_some_and(|since| self.now - since > 40000.);
        if self.slow_screen.recheck == Recheck::Waiting && !is_busy && is_smooth_for_long {
            self.slow_screen.recheck = Recheck::Asked;
            self.cadence.start(6);
            return true;
        }
        self.slow_screen.recover_windows = 0;
        self.fit_step_to_30(average, is_30, is_busy, host);
        true
    }

    /// Ровно 30 кадров: пробные кадры скажут, предел ли это экрана или нехватка сил.
    fn detect_phone_30(&mut self, host: &mut dyn Host) -> bool {
        if self.slow_screen.slow_windows == 0 {
            self.slow_screen.step_before = self.quality.step;
            self.slow_screen.economy_before = self.quality.economy;
        }
        self.slow_screen.slow_windows += 1;
        if self.cadence.rate == 60 {
            return false;
        }
        if self.slow_screen.slow_windows < 2 {
            return true;
        }
        if self.cadence.rate != 30 {
            self.cadence.start(3);
            return true;
        }
        let before = self.slow_screen.step_before;
        if before >= self.quality.step || self.may_resize(host) {
            self.slow_screen.recheck = Recheck::Waiting;
            self.quality.is_capped_30 = true;
            (self.slow_screen.recover_windows, self.slow_screen.overloaded_windows) = (0, 0);
            (self.phone.trial, self.phone.return_step) = (None, None);
            if self.quality.economy > self.slow_screen.economy_before {
                self.quality.economy = self.slow_screen.economy_before;
                host.set_economy(self.quality.economy);
            }
            self.set_step(self.quality.step.min(before), 500., host);
        }
        true
    }
}
