use super::samples::median;
use super::{Governor, Host, Setup};

/// Замер видеокарты до входа в город.
#[derive(Clone, Debug, Default)]
pub(super) struct Probe {
    started_at: Option<f64>,
    is_done: bool,
}

impl Governor {
    /// Без замера видеокарты начинает с уровня, на котором закончили в прошлый раз.
    pub(super) fn plan_start_without_timer(&mut self) {
        if self.setup.has_timer {
            return;
        }
        if let Some(level) = self.setup.remembered_level.filter(|level| (1..4).contains(level) && !self.setup.is_mobile) {
            self.desktop.planned_start = Some((level, 0));
            self.desktop.blind_upgrades = level;
        } else if self.setup.is_apple_desktop {
            self.desktop.planned_start = Some((1, 0));
        }
    }

    /// Меряет видеокарту, пока город закрыт заставкой. true: нужен ещё один кадр за ней.
    pub fn probe(&mut self, now: f64, host: &mut dyn Host) -> bool {
        self.now = now;
        let Setup { is_mobile, has_timer, is_fixed, .. } = self.setup;
        if !self.quality.is_auto || self.probe.is_done || !has_timer || is_mobile || is_fixed || self.is_on_battery {
            return false;
        }
        if self.probe.started_at.is_none() {
            self.probe.started_at = Some(now);
            self.discard_samples(0.);
        }
        if self.samples.gpu.len() <= 13 && now - self.probe.started_at.unwrap_or(now) <= 2500. {
            return true;
        }
        self.probe.is_done = true;
        let mut sorted = self.samples.gpu.clone();
        sorted.sort_by(f64::total_cmp);
        // быстрая четверть: первые кадры ещё догружают картинки
        if sorted.len() > 5
            && let Some((level, step)) = self.pick_upgrade(sorted[sorted.len() / 4], median(&self.samples.submit), host)
        {
            self.desktop.planned_start = Some((level, step));
            host.prepare(level);
        }
        false
    }

    /// После входа в город включает намеченный уровень. true: уровень сменился.
    pub(super) fn apply_planned_start(&mut self, host: &mut dyn Host) -> bool {
        let Some((planned, step)) = self.desktop.planned_start else { return false };
        if !host.is_ready() || self.running_for() <= 700. || self.samples.cpu.len() <= 19 {
            return false;
        }
        self.desktop.planned_start = None;
        if !self.quality.is_auto || host.level() > 0 || planned > self.limit() {
            return false;
        }
        let cpu = median(&self.samples.cpu);
        let mut level = planned;
        while level > 0 && self.estimate_cpu(cpu, level, host) > self.cpu_budget() {
            level -= 1;
        }
        if level == 0 {
            return false;
        }
        self.switch_level(level, if level == planned { step } else { 0 }, host);
        true
    }
}
