use super::{Governor, Host};
use render::quality::MOBILE_RESOLUTION_STEPS;

/// Во сколько раз уровень дороже нулевого для видеокарты и процессора.
const GPU_COST: [f64; 4] = [1., 2.1, 2.3, 3.];
const CPU_COST: [f64; 4] = [1., 1.45, 1.7, 1.9];

pub(super) const MOBILE_START_STEP: usize = 5;
pub(super) const MOBILE_SLOW_STEP: usize = 7;

/// Доли чёткости каждого уровня, от самой резкой.
pub(super) fn steps_for(is_mobile: bool) -> [&'static [f64]; 4] {
    [if is_mobile { &MOBILE_RESOLUTION_STEPS } else { &[1., 0.85, 0.7, 0.58] }, &[1., 0.87, 0.75], &[1., 0.87, 0.75], &[1., 0.87]]
}

impl Governor {
    /// Выше какого уровня подниматься нельзя.
    pub(super) fn limit(&self) -> usize {
        let most = match (self.setup.is_mobile, self.is_on_battery) {
            (true, _) => 0,
            (false, true) => 1,
            (false, false) => 3,
        };
        self.quality.level_limit.min(most)
    }

    pub(super) fn gpu_budget(&self) -> f64 {
        match (self.setup.is_mobile, self.is_on_battery) {
            (true, _) => 6.,
            (false, true) => 8.,
            (false, false) => 12.5,
        }
    }

    pub(super) fn cpu_budget(&self) -> f64 {
        if self.is_on_battery { 8. } else { 12. }
    }

    /// Относительное число точек на уровне при этой ступени чёткости.
    pub(super) fn pixel_load(&self, level: usize, step: usize, host: &dyn Host) -> f64 {
        let side = host.pixel_ratio().min(host.sharpness_of(level)) * self.steps[level][step];
        side * side
    }

    fn estimate_gpu(&self, time: f64, level: usize, step: usize, host: &dyn Host) -> f64 {
        let pixels = self.pixel_load(level, step, host) / self.pixel_load(host.level(), self.quality.step, host);
        time * GPU_COST[level] / GPU_COST[host.level()] * (0.2 + 0.8 * pixels)
    }

    /// Сколько процессор будет считать кадр на другом уровне.
    pub(super) fn estimate_cpu(&self, time: f64, level: usize, host: &dyn Host) -> f64 {
        time * CPU_COST[level] / CPU_COST[host.level()]
    }

    /// Самый высокий уровень и чёткость, которые потянут и видеокарта, и процессор.
    pub(super) fn pick_upgrade(&self, gpu: f64, cpu: f64, host: &dyn Host) -> Option<(usize, usize)> {
        let levels = (host.level() + 1..=self.limit()).rev();
        levels
            .filter(|&level| self.estimate_cpu(cpu, level, host) < self.cpu_budget())
            .flat_map(|level| (0..if level > 1 { 2 } else { 1 }).map(move |step| (level, step)))
            .find(|&(level, step)| self.estimate_gpu(gpu, level, step, host) < self.gpu_budget())
    }
}
