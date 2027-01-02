use super::steps::{MOBILE_SLOW_STEP, MOBILE_START_STEP};
use super::{Governor, Host, LONG_AGO, Window};
use render::quality::MOBILE_RESOLUTION_STEPS;

const LAST_STEP: usize = MOBILE_RESOLUTION_STEPS.len() - 1;

/// Решения на телефоне.
#[derive(Clone, Debug)]
pub(super) struct Phone {
    /// ступень, на которой было медленно: выше неё поднимаются осторожно
    pub slow_step: Option<usize>,
    /// резче этой ступени не поднимаются
    pub step_floor: usize,
    pub relapses: u32,
    pub relapses_by_step: [u32; MOBILE_RESOLUTION_STEPS.len()],
    pub relapsed_at: f64,
    /// упрощение, которое откатят, если кадр не ускорился
    pub trial: Option<PhoneTrial>,
    pub useful_trials: u32,
    pub useless_trials: u32,
    pub trial_failed_at: f64,
    pub economy_trials: u32,
    pub half_checked_at: Option<f64>,
    pub heavy_windows: u32,
    pub average_slow: f64,
    pub step_before_half: usize,
    pub half_rate_floor: usize,
    pub return_step: Option<usize>,
    pub returns: u32,
    pub loading_at: f64,
    pub slow_streak: u32,
    pub busy_smooth: u32,
    pub busy: Vec<f64>,
}

impl Default for Phone {
    fn default() -> Self {
        Self {
            slow_step: None,
            step_floor: 1,
            relapses: 0,
            relapses_by_step: Default::default(),
            relapsed_at: LONG_AGO,
            trial: None,
            useful_trials: 0,
            useless_trials: 0,
            trial_failed_at: LONG_AGO,
            economy_trials: 0,
            half_checked_at: None,
            heavy_windows: 0,
            average_slow: 0.,
            step_before_half: 0,
            half_rate_floor: 0,
            return_step: None,
            returns: 0,
            loading_at: 0.,
            slow_streak: 0,
            busy_smooth: 0,
            busy: vec![],
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Change {
    /// прежняя ступень чёткости
    Step(usize),
    /// новая экономия
    Economy(u8),
}

#[derive(Clone, Copy, Debug)]
pub(super) struct PhoneTrial {
    pub change: Change,
    pub frame: f64,
    pub total: f64,
    pub windows: u32,
}

impl PhoneTrial {
    fn new(change: Change, frame: f64) -> Self {
        Self { change, frame, total: 0., windows: 0 }
    }
}

impl Phone {
    /// Забывает, на каких ступенях было медленно.
    pub fn forget(&mut self) {
        (self.slow_step, self.trial, self.return_step) = (None, None, None);
        self.relapses_by_step = Default::default();
        self.step_floor = 1;
        (self.relapses, self.useful_trials, self.useless_trials) = (0, 0, 0);
        (self.economy_trials, self.heavy_windows) = (0, 0);
        self.trial_failed_at = LONG_AGO;
    }

    /// Самая мягкая из ступеней, на которых было гладко.
    fn note_smooth(&mut self, step: usize) {
        self.slow_step = Some(self.slow_step.map_or(step, |slow| slow.max(step)));
    }

    pub fn note_relapse(&mut self, step: usize) {
        self.relapses_by_step[step] += 1;
        if self.relapses_by_step[step] > 1 {
            self.step_floor = self.step_floor.max(step + 1);
        }
    }
}

impl Governor {
    pub(super) fn set_step(&mut self, step: usize, pause: f64, host: &mut dyn Host) {
        self.phone.busy.clear();
        self.phone.busy_smooth = 0;
        if step != self.quality.step {
            self.quality.step = step;
            self.apply_scale(host);
        }
        self.quality.changed_at = self.now;
        self.discard_samples(pause);
    }

    pub(super) fn set_economy(&mut self, economy: u8, host: &mut dyn Host) {
        self.quality.economy = economy;
        host.set_economy(economy);
        self.discard_samples(700.);
    }

    /// Делает резче на ступень и запоминает, где было гладко.
    pub(super) fn sharpen(&mut self, host: &mut dyn Host) {
        self.phone.note_smooth(self.quality.step);
        self.set_step(self.quality.step - 1, 600., host);
    }

    /// Особые случаи телефона до обычных правил. true: кадр уже разобран.
    pub(super) fn handle_phone_frame(&mut self, frame: f64, is_loading: bool, host: &mut dyn Host) -> bool {
        if host.is_building() || host.is_queued() || host.is_loading() {
            self.phone.loading_at = self.now;
        }
        let is_handled = self.adapt_phone_30(frame, is_loading, host);
        if is_loading {
            if !is_handled {
                self.adapt_phone_while_loading(frame, host);
            }
            self.pause_samples();
            self.samples.clear_hitches();
            return true;
        }
        let is_lowest = host.level() == 0;
        let is_sharp = self.quality.step < MOBILE_SLOW_STEP;
        if self.samples.hitch_time > 800. && self.samples.hitches > 2 && is_lowest && is_sharp && !host.is_sharpness_chosen() {
            self.samples.clear_hitches();
            self.phone.returns = 0;
            (self.phone.slow_step, self.phone.trial) = (None, None);
            self.phone.return_step = Some(self.quality.step);
            self.set_step(MOBILE_SLOW_STEP, 500., host);
            return true;
        }
        if is_lowest && !is_sharp && host.is_queued() {
            self.pause_samples();
            return true;
        }
        if is_handled {
            self.samples.clear_window();
        }
        is_handled
    }

    fn pause_samples(&mut self) {
        self.samples.clear_window();
        self.samples.gpu.clear();
        self.samples.ignore_until = self.now + 1200.;
    }

    /// Решение по окну кадров на телефоне с нулевым уровнем.
    pub(super) fn adapt_phone(&mut self, window: &Window, host: &mut dyn Host) {
        if self.quality.is_half_rate {
            self.adapt_half_rate(window, host);
            return;
        }
        let mut frame = window.mean;
        if let Some(trial) = &mut self.phone.trial {
            trial.total += frame;
            trial.windows += 1;
            if trial.windows < if self.phone.useless_trials > 0 { 4 } else { 2 } {
                return;
            }
            frame = trial.total / f64::from(trial.windows);
            let trial = *trial;
            self.phone.trial = None;
            if self.judge_phone_trial(trial, frame, host) {
                return;
            }
        }
        if let Some(back) = self.phone.return_step
            && frame < 23.8
        {
            self.phone.returns += 1;
            if self.phone.returns > 2 {
                self.phone.return_step = None;
                self.set_step(back, 700., host);
                return;
            }
        }
        if frame > 18.9 {
            self.adapt_to_slow_frames(frame, window, host);
            return;
        }
        (self.samples.bad_windows, self.phone.heavy_windows, self.phone.average_slow) = (0, 0, 0.);
        if frame >= 18.4 || window.slow_share > 0.15 {
            self.samples.good_windows = 0;
        } else if self.now - self.samples.stall_at >= 4000. {
            self.sharpen_when_smooth(window.gpu, host);
        }
    }

    /// Телефон показывает каждый второй кадр.
    fn adapt_half_rate(&mut self, window: &Window, host: &mut dyn Host) {
        let step = self.quality.step;
        let is_sharpness_ours = !host.is_sharpness_chosen();
        if window.mean > 41. {
            self.samples.good_windows = 0;
            self.samples.bad_windows += 1;
            if self.samples.bad_windows <= 2 {
                return;
            }
            if host.is_weak() {
                if is_sharpness_ours && step < LAST_STEP {
                    self.phone.half_rate_floor = step + 1;
                    self.set_step(step + 1, 700., host);
                }
            } else if self.quality.economy < 2 {
                self.set_economy(self.quality.economy + 1, host);
            }
            return;
        }
        self.samples.bad_windows = 0;
        self.samples.good_windows += 1;
        let is_fast = !host.is_weak() && window.cpu < 10. && window.gpu < 20.;
        let wait = if self.quality.half_rate_exits < 3 { 25000. } else { 60000. };
        if is_fast && self.now - self.quality.half_rate_since > wait {
            self.quality.half_rate_exits += 1;
            self.set_half_rate(host, false);
            self.set_step(if is_sharpness_ours { step.max(self.phone.step_before_half) } else { step }, 900., host);
        } else if is_sharpness_ours && step > MOBILE_START_STEP.max(self.phone.half_rate_floor) && self.samples.good_windows > 8 {
            self.set_step(step - 1, 600., host);
        }
    }

    /// Помогло ли последнее упрощение; бесполезное откатывает. true: откатил.
    fn judge_phone_trial(&mut self, trial: PhoneTrial, frame: f64, host: &mut dyn Host) -> bool {
        let enough = if matches!(trial.change, Change::Economy(_)) { 0.97 } else { 0.9 };
        let is_useless = frame > 18.4 && frame > trial.frame * enough;
        match trial.change {
            Change::Economy(economy) if is_useless => {
                self.phone.economy_trials = 2;
                self.set_economy(economy - 1, host);
            }
            Change::Step(step) if is_useless => {
                self.phone.trial_failed_at = self.now;
                self.phone.useless_trials += 1;
                if frame > 40. {
                    self.phone.return_step = Some(step);
                    self.phone.returns = 0;
                } else {
                    self.set_step(step, 700., host);
                }
            }
            Change::Step(_) => {
                self.phone.useful_trials += 1;
                if self.phone.useful_trials > 2 {
                    self.phone.step_floor = self.quality.step;
                }
            }
            Change::Economy(_) => {}
        }
        is_useless
    }

    /// На более резкой ступени опять медленно: возвращается на гладкую и запоминает, что резче нельзя.
    fn relapse(&mut self, slow: usize, is_loading: bool, host: &mut dyn Host) {
        let step = self.quality.step;
        if is_loading {
            self.phone.note_relapse(step);
        } else {
            self.phone.relapses += 1;
            self.phone.step_floor = if self.phone.relapses > 1 { slow } else { slow.min(step + 1) };
        }
        self.set_step(if is_loading { slow.min(step + 2) } else { slow }, 700., host);
    }

    /// Медленно второе окно подряд: по очереди пробует чёткость, экономию и половинную частоту.
    fn adapt_to_slow_frames(&mut self, frame: f64, window: &Window, host: &mut dyn Host) {
        let is_loading = self.now - self.phone.loading_at < 1500.;
        self.samples.good_windows = 0;
        self.samples.bad_windows += 1;
        self.phone.average_slow += (frame - self.phone.average_slow) / f64::from(self.samples.bad_windows);
        if self.samples.bad_windows < if is_loading { 4 } else { 2 } {
            return;
        }
        let frame = self.phone.average_slow;
        let (step, is_sharpness_ours) = (self.quality.step, !host.is_sharpness_chosen());
        if let Some(slow) = self.phone.slow_step.filter(|slow| is_sharpness_ours && step < *slow) {
            self.relapse(slow, is_loading, host);
            return;
        }
        let is_gpu_bound = if window.gpu > 0. { window.gpu > frame * 0.6 } else { window.cpu < frame * 0.55 };
        let may_try = self.phone.useless_trials < 2 && self.now - self.phone.trial_failed_at > 60000.;
        if is_sharpness_ours && step < LAST_STEP && may_try && is_gpu_bound {
            self.phone.slow_step = None;
            self.phone.trial = Some(PhoneTrial::new(Change::Step(step), frame));
            self.set_step(LAST_STEP.min(step + 2), 700., host);
            return;
        }
        if self.quality.economy == 0 && self.phone.economy_trials < 2 {
            self.phone.economy_trials += 1;
            self.phone.trial = Some(PhoneTrial::new(Change::Economy(1), frame));
            self.set_economy(1, host);
            return;
        }
        if frame <= 23.8 || self.now - self.phone.half_checked_at.unwrap_or(0.) <= 15000. {
            self.phone.heavy_windows = 0;
            return;
        }
        self.phone.heavy_windows += 1;
        if self.phone.heavy_windows >= if is_loading { 10 } else { 5 } {
            self.phone.heavy_windows = 0;
            self.phone.step_before_half = step;
            self.set_half_rate(host, true);
            self.discard_samples(900.);
        }
    }

    /// Несколько гладких окон подряд: возвращает эффекты и добавляет чёткость.
    fn sharpen_when_smooth(&mut self, gpu: f64, host: &mut dyn Host) {
        let step = self.quality.step;
        self.samples.good_windows += 1;
        if self.now - self.quality.changed_at > 30000. && self.phone.slow_step.is_none_or(|slow| step < slow) {
            self.phone.slow_step = Some(step);
        }
        if self.quality.economy > 0 {
            if self.samples.good_windows > 10 {
                self.set_economy(self.quality.economy - 1, host);
            }
            return;
        }
        let was_trouble = self.phone.relapses > 0 || self.phone.useful_trials > 0;
        if host.is_sharpness_chosen()
            || step <= self.phone.step_floor
            || self.samples.good_windows <= if was_trouble { 14 } else { 3 }
            || gpu * self.pixel_load(0, step - 1, host) / self.pixel_load(0, step, host) >= 12.
        {
            return;
        }
        self.sharpen(host);
    }
}
