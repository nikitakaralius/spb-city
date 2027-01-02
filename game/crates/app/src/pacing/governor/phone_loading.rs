use super::samples::push_limited;
use super::{Governor, Host};

impl Governor {
    /// Чёткость сейчас можно менять незаметно для игрока.
    pub(super) fn may_resize(&self, host: &dyn Host) -> bool {
        !self.setup.is_mobile || host.is_calm()
    }

    /// Добавляет или убирает чёткость, пока телефон подгружает город.
    pub(super) fn adapt_phone_while_loading(&mut self, frame: f64, host: &mut dyn Host) {
        let is_simplified = self.phone.trial.is_some() || self.quality.is_half_rate || self.quality.economy > 0;
        if is_simplified || host.is_sharpness_chosen() || host.level() > 0 {
            return;
        }
        push_limited(&mut self.phone.busy, frame, 200);
        let sum: f64 = self.phone.busy.iter().sum();
        if sum < 1000. {
            return;
        }
        let count = self.phone.busy.len() as f64;
        let average = sum / count;
        let slow_share = self.phone.busy.iter().filter(|&&time| time > 24.).count() as f64 / count;
        self.phone.busy.clear();
        let step = self.quality.step;
        if let Some(slow) = self.phone.slow_step.filter(|slow| step < *slow && average > 20.) {
            self.phone.slow_streak += 1;
            if self.phone.slow_streak > 1 {
                self.phone.slow_streak = 0;
                self.phone.relapsed_at = self.now;
                self.phone.note_relapse(step);
                self.set_step(slow.min(step + 2), 700., host);
            }
            return;
        }
        self.phone.slow_streak = 0;
        if average > 18.4 || slow_share > 0.12 || self.now - self.samples.stall_at < 4000. {
            self.phone.busy_smooth = 0;
            return;
        }
        self.phone.busy_smooth += 1;
        if self.phone.busy_smooth >= if self.phone.relapses > 0 { 10 } else { 4 }
            && step > self.phone.step_floor
            && self.now - self.phone.relapsed_at >= 15000.
            && self.may_resize(host)
        {
            self.sharpen(host);
        }
    }
}
