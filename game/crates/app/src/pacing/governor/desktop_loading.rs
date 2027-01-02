use super::samples::{median, push_limited};
use super::{Governor, Host};

impl Governor {
    /// Компьютер подгружает город: обычные окна не годятся, решения только по серединному времени.
    pub(super) fn adapt_desktop_while_loading(&mut self, frame: f64, host: &mut dyn Host) {
        self.samples.window.clear();
        self.samples.window_time = 0.;
        self.samples.ignore_until = self.samples.ignore_until.max(self.now + 350.);
        self.desktop.was_busy = true;
        push_limited(&mut self.samples.busy, frame, 40);
        let busy = median(&self.samples.busy);
        let (count, running) = (self.samples.busy.len(), self.running_for());
        if self.quality.is_auto && host.level() > 0 {
            if count > 23 && running > 1200. && busy > 22_f64.max(self.samples.baseline() * 1.25) {
                self.lower_while_loading(busy, host);
            }
            return;
        }
        if self.desktop.reverted_at > 0. && self.now - self.desktop.reverted_at < 60000. {
            return;
        }
        let is_gpu_slow = !self.setup.has_timer || self.samples.gpu_median() > 18.;
        if count > 17 && running > 1500. && busy > 26. && is_gpu_slow && !host.is_sharpness_chosen() {
            self.blur_while_loading(busy, host);
        }
    }

    /// На повышенном уровне: убирает чёткость, а если мало, то и уровень.
    fn lower_while_loading(&mut self, busy: f64, host: &mut dyn Host) {
        let last = self.last_step(host);
        let (gpu, cpu) = (self.samples.gpu_median(), median(&self.samples.cpu));
        let is_gpu_bound = if self.setup.has_timer { gpu > 14. } else { cpu < busy * 0.5 };
        if busy < 34. && self.quality.step < last && !host.is_sharpness_chosen() && is_gpu_bound {
            self.quality.step = if busy > 27. { last } else { self.quality.step + 1 };
            self.apply_scale(host);
        } else if busy > 24_f64.max(self.samples.baseline() * 1.25) {
            self.quality.level_limit = host.level() - 1;
            self.switch_level(self.quality.level_limit, 0, host);
        } else {
            return;
        }
        self.desktop.was_downgraded = true;
        self.forget_busy();
    }

    /// На нулевом уровне: убирает чёткость и возвращает, если это не помогло.
    fn blur_while_loading(&mut self, busy: f64, host: &mut dyn Host) {
        if let Some((_, step)) = self.desktop.busy_downgrade.filter(|(frame, _)| busy > frame * 0.9) {
            self.quality.step = step;
            self.apply_scale(host);
            self.desktop.reverted_at = self.now;
            self.desktop.busy_downgrade = None;
            self.forget_busy();
            return;
        }
        let last = self.last_step(host);
        if self.quality.step >= last {
            return;
        }
        self.desktop.busy_downgrade = Some((busy, self.quality.step));
        self.quality.step = last.min(self.quality.step + 2);
        self.apply_scale(host);
        self.desktop.was_downgraded = true;
        self.forget_busy();
    }

    fn forget_busy(&mut self) {
        self.samples.busy.clear();
        self.samples.gpu.clear();
    }
}
