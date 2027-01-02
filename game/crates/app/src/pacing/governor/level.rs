use super::desktop::{Previous, Simpler, Trial};
use super::{Governor, Host, LONG_AGO, Window};

impl Governor {
    /// Упрощать было нечего, но видеокарта всё ещё перегружена: разрешает попробовать снова, каждый раз реже.
    pub(super) fn retry_when_stuck(&mut self, window: &Window, host: &dyn Host) {
        if !self.quality.is_stuck {
            self.desktop.stuck_since = self.now;
            return;
        }
        let Window { median: frame, gpu, cpu, .. } = *window;
        let is_gpu_bound = if gpu > 0. { gpu > 18. && gpu > frame * 0.4 } else { cpu < frame * 0.5 };
        let retries = self.desktop.stuck_retries;
        if !self.setup.is_mobile
            && retries < 6
            && self.quality.step < self.last_step(host)
            && frame > 28.
            && is_gpu_bound
            && self.now - self.desktop.stuck_since > 3000. * f64::from(1 << retries)
        {
            self.desktop.stuck_retries += 1;
            self.quality.is_stuck = false;
            self.desktop.reverted_at = LONG_AGO;
            self.desktop.trial = None;
            self.samples.bad_windows = 0;
        }
    }

    /// Решение по окну кадров на компьютере и на телефоне с повышенным уровнем.
    pub(super) fn adapt_level(&mut self, window: &Window, is_loading: bool, host: &mut dyn Host) {
        let is_half = self.quality.is_half_rate;
        let rate = if is_half { 2. } else { 1. };
        if !self.setup.is_mobile && !is_loading && self.adapt_desktop_30(window, host) {
            return;
        }
        let is_rough = window.median >= 18.4 * rate || window.slow_share > 0.15;
        if is_loading && is_rough {
            return;
        }
        if window.median > 20.5 * rate || window.slow_share > if is_half { 0.12 } else { 0.35 } {
            self.adapt_to_slow_window(window, host);
            return;
        }
        self.samples.bad_windows = 0;
        self.desktop.previous = None;
        if is_rough {
            self.samples.good_windows = 0;
            return;
        }
        if self.setup.is_mobile && self.now - self.samples.stall_at < 4000. {
            return;
        }
        self.samples.good_windows += 1;
        if is_half {
            self.improve_half_rate(window, host);
            return;
        }
        self.relax_limits(window.gpu, host);
        if !self.restore_detail(window.gpu, host) {
            self.raise_level(window, host);
        }
    }

    fn adapt_to_slow_window(&mut self, window: &Window, host: &mut dyn Host) {
        let Window { median: frame, gpu, cpu, .. } = *window;
        self.samples.good_windows = 0;
        if self.quality.is_stuck {
            return;
        }
        self.samples.bad_windows += 1;
        let is_plain = gpu == 0. || gpu > 9. || cpu > 11. || self.setup.is_mobile;
        if self.samples.bad_windows < if is_plain { 1 } else { 3 } {
            return;
        }
        self.samples.bad_windows = 0;
        let is_useless = |previous: &Previous| frame > previous.frame * 0.92 && cpu < 7. && gpu > 0. && gpu < 7.;
        if let Some(previous) = self.desktop.previous.filter(is_useless) {
            self.desktop.previous = None;
            self.quality.level_limit = previous.level;
            self.switch_level(previous.level, previous.step, host);
            self.quality.is_stuck = true;
            return;
        }
        self.desktop.was_downgraded = true;
        self.downgrade(window, host);
    }

    /// Через кадр и всё гладко: добавляет чёткость или возвращает полную частоту.
    fn improve_half_rate(&mut self, window: &Window, host: &mut dyn Host) {
        let Window { gpu, cpu, .. } = *window;
        let step = self.quality.step;
        let has_reserve = if gpu > 0. { gpu < 14. } else { step > 2 && cpu < 14. };
        if step > 0 && self.samples.good_windows > 8 && !host.is_sharpness_chosen() && has_reserve {
            self.samples.good_windows = 0;
            self.quality.step -= 1;
            self.apply_scale(host);
            self.discard_samples(600.);
            return;
        }
        let wait = if gpu > 0. { 20000. } else { 60000. } * f64::from(1 + self.quality.half_rate_exits * 3);
        if self.quality.half_rate_exits < 2 && cpu < 9. && (gpu == 0. || gpu < 10.) && self.now - self.quality.half_rate_since > wait {
            self.quality.half_rate_exits += 1;
            self.set_half_rate(host, false);
            self.discard_samples(900.);
        }
    }

    /// Долго гладко: снимает прежние запреты на повышение уровня.
    fn relax_limits(&mut self, gpu: f64, host: &mut dyn Host) {
        let (good, level) = (self.samples.good_windows, host.level());
        if self.quality.is_auto && good == 25 && !self.setup.has_timer && !self.setup.is_mobile {
            host.remember_level(level);
        }
        if good == 70 && self.quality.level_limit < 3 && self.desktop.limit_raises == 0 {
            self.desktop.limit_raises = 1;
            self.quality.level_limit += 1;
            self.desktop.blind_upgrades = self.desktop.blind_upgrades.min(level);
        }
        let is_blind = gpu == 0. && !self.setup.is_mobile && self.quality.is_auto;
        if is_blind
            && self.quality.step == 0
            && self.quality.economy == 0
            && self.desktop.limit_raises < 2
            && (self.quality.level_limit < 3 || self.desktop.was_downgraded)
            && good >= if self.desktop.limit_raises > 0 { 50 } else { 22 }
        {
            self.desktop.limit_raises += 1;
            self.quality.level_limit = self.quality.level_limit.max(level + 1).min(3);
            (self.desktop.was_downgraded, self.quality.is_stuck) = (false, false);
            self.desktop.blind_upgrades = self.desktop.blind_upgrades.min(level);
        }
    }

    /// Возвращает эффекты или чёткость, если хватит запаса. true: вернул.
    fn restore_detail(&mut self, gpu: f64, host: &mut dyn Host) -> bool {
        let (is_mobile, step) = (self.setup.is_mobile, self.quality.step);
        if step == 0 && self.quality.economy == 0 {
            return false;
        }
        let most = match (is_mobile, gpu > 0.) {
            (true, _) => 6,
            (false, true) => 2,
            (false, false) => 1,
        };
        let wait = match self.desktop.recoveries {
            0 if gpu > 0. || is_mobile => 6,
            0 => 15,
            _ if is_mobile => 10,
            _ => 20,
        };
        let sharper = self.pixel_load(host.level(), step.saturating_sub(1), host) / self.pixel_load(host.level(), step, host);
        let budget = if is_mobile { 11. } else { self.gpu_budget() + 1. };
        if self.desktop.recoveries >= most || self.samples.good_windows <= wait || (gpu > 0. && gpu * sharper >= budget) {
            return false;
        }
        self.samples.good_windows = 0;
        self.desktop.recoveries += 1;
        if self.quality.economy > 0 {
            self.quality.economy -= 1;
            host.set_economy(self.quality.economy);
        } else {
            self.quality.step -= 1;
            self.apply_scale(host);
        }
        self.discard_samples(600.);
        true
    }

    fn raise_level(&mut self, window: &Window, host: &mut dyn Host) {
        let Window { median: frame, gpu, cpu, .. } = *window;
        let level = host.level();
        if !self.quality.is_auto || self.quality.economy > 0 || level >= self.limit() || host.is_busy() {
            return;
        }
        if gpu > 0. {
            if let Some((level, step)) = self.pick_upgrade(gpu, cpu, host) {
                self.switch_level(level, step, host);
            }
        } else if !self.setup.is_mobile
            && !self.desktop.was_downgraded
            && self.samples.good_windows as usize >= 4 + self.desktop.blind_upgrades * 3
            && self.estimate_cpu(cpu, level + 1, host) < self.cpu_budget()
            && frame < 17.6
        {
            self.desktop.blind_upgrades += 1;
            self.switch_level(level + 1, 0, host);
        }
    }

    /// Опускает уровень и запоминает прежний, чтобы вернуться, если станет хуже.
    fn lower_level(&mut self, cpu: f64, frame: f64, host: &mut dyn Host) {
        let now = Previous { level: host.level(), step: self.quality.step, frame };
        let back = self.desktop.previous.filter(|previous| frame > previous.frame * 0.92).unwrap_or(now);
        let mut level = host.level() - 1;
        while level > 0 && cpu > 11. && self.estimate_cpu(cpu, level, host) > 11. {
            level -= 1;
        }
        self.quality.level_limit = level;
        self.switch_level(level, 0, host);
        self.desktop.previous = Some(back);
    }

    /// Кадр слишком долгий: убирает чёткость, уровень или эффекты, смотря что тормозит.
    fn downgrade(&mut self, window: &Window, host: &mut dyn Host) {
        let Window { median: frame, gpu, cpu, .. } = *window;
        let (is_mobile, is_half, step) = (self.setup.is_mobile, self.quality.is_half_rate, self.quality.step);
        let is_sharpness_ours = !host.is_sharpness_chosen();
        let is_sharpness_useless = if gpu > 0. { gpu < frame * 0.4 } else { cpu > frame * 0.55 };
        if is_mobile && !is_half && (step > 2 || !is_sharpness_ours || is_sharpness_useless) {
            self.set_half_rate(host, true);
            self.discard_samples(900.);
            return;
        }
        let is_cpu_bound = if gpu > 0. { gpu < frame * 0.5 } else { cpu > frame * 0.5 };
        let was_mostly_30 = self.is_mostly_30();
        let last = self.last_step(host);
        let may_blur = (is_mobile && !is_half) || (!is_cpu_bound && self.now - self.desktop.reverted_at > 60000.);
        if may_blur && step < last && is_sharpness_ours {
            if !is_mobile {
                self.desktop.trial = Some(Trial { before: Simpler::Blur(step), frame, was_mostly_30 });
            }
            self.quality.step = if !is_mobile && frame > 30. { last } else { step + 1 };
            self.apply_scale(host);
            self.discard_samples(500.);
        } else if self.quality.is_auto && host.level() > 0 {
            self.lower_level(cpu, frame, host);
        } else if host.level() == 0 && self.quality.economy < 2 {
            let economy = self.quality.economy;
            if !is_mobile {
                self.desktop.trial = Some(Trial { before: Simpler::Economy(economy), frame, was_mostly_30 });
            }
            self.quality.economy = if !is_mobile && frame > 40. { 2 } else { economy + 1 };
            host.set_economy(self.quality.economy);
            self.discard_samples(700.);
        } else {
            self.quality.is_stuck = true;
        }
    }
}
