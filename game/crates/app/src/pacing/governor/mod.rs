//! Регулятор: по времени кадра меняет уровень, чёткость и экономию. Правила те же, что у старой игры.

mod cadence;
mod desktop;
mod desktop_loading;
mod level;
mod phone;
mod phone_loading;
mod phone_slow_screen;
mod samples;
mod start;
mod steps;
#[cfg(test)]
mod tests;

use cadence::Cadence;
use desktop::Desktop;
use phone::Phone;
use phone_slow_screen::PhoneSlowScreen;
use samples::{Samples, is_mostly_30, median, push_limited};
use start::Probe;
use steps::{MOBILE_SLOW_STEP, MOBILE_START_STEP, steps_for};

/// Давно в прошлом: отсчёт от события, которого ещё не было.
const LONG_AGO: f64 = -1_000_000_000.;

/// Что игра рассказывает регулятору и чем даёт управлять.
pub trait Host {
    /// выбранный уровень, от 0 до 3
    fn level(&self) -> usize;
    /// точек экрана на точку окна
    fn pixel_ratio(&self) -> f64;
    /// чёткость, с которой рисует этот уровень
    fn sharpness_of(&self, level: usize) -> f64;
    /// чёткость выбрал игрок
    fn is_sharpness_chosen(&self) -> bool;
    /// устройство слабое, и уровень нулевой
    fn is_weak(&self) -> bool;
    /// всё, что в кадре, уже можно рисовать
    fn is_ready(&self) -> bool;
    /// не время менять уровень: перенос, метро
    fn is_busy(&self) -> bool;
    /// строятся плитки вокруг
    fn is_building(&self) -> bool;
    /// ждут шейдеров
    fn is_queued(&self) -> bool;
    /// грузятся сетки
    fn is_loading(&self) -> bool;
    /// смена размера картинки пройдёт незаметно
    fn is_calm(&self) -> bool;
    /// экран показывает 90 кадров в секунду
    fn is_90_hz(&self) -> bool;

    fn set_level(&mut self, level: usize, scale: f64);
    fn set_scale(&mut self, scale: f64);
    fn set_economy(&mut self, economy: u8);
    fn set_half_rate(&mut self, is_half: bool);
    /// скоро включится этот уровень
    fn prepare(&mut self, level: usize);
    /// на этом уровне долго всё гладко: с него начать в следующий раз
    fn remember_level(&mut self, level: usize);
}

/// Какое устройство и чем начинать.
#[derive(Clone, Copy, Debug, Default)]
pub struct Setup {
    pub is_mobile: bool,
    /// видеокарта отвечает, сколько заняла
    pub has_timer: bool,
    /// уровень подбирает регулятор
    pub is_auto: bool,
    /// ничего не менять
    pub is_fixed: bool,
    pub is_apple_desktop: bool,
    /// на каком уровне закончили в прошлый раз
    pub remembered_level: Option<usize>,
    /// частота экрана, если окно её знает
    pub screen_rate: Option<f64>,
}

/// Что сейчас включено.
#[derive(Clone, Debug)]
struct Quality {
    is_auto: bool,
    /// ступень чёткости, 0 самая резкая
    step: usize,
    economy: u8,
    level_limit: usize,
    /// упрощать больше нечего
    is_stuck: bool,
    is_half_rate: bool,
    half_rate_since: f64,
    half_rate_exits: u32,
    /// экран сам держит 30 кадров в секунду
    is_capped_30: bool,
    running_since: Option<f64>,
    changed_at: f64,
}

/// Итоги одного окна замеров, миллисекунды.
#[derive(Clone, Copy, Debug)]
struct Window {
    median: f64,
    gpu: f64,
    cpu: f64,
    mean: f64,
    slow_share: f64,
}

pub struct Governor {
    setup: Setup,
    pub is_on_battery: bool,
    steps: [&'static [f64]; 4],
    /// миллисекунды этого шага
    now: f64,
    cadence: Cadence,
    samples: Samples,
    quality: Quality,
    desktop: Desktop,
    phone: Phone,
    slow_screen: PhoneSlowScreen,
    probe: Probe,
}

/// Что решил регулятор, для строки состояния.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GovernorState {
    pub is_auto: bool,
    pub is_half_rate: bool,
    pub is_capped_30: bool,
    /// частота экрана, которую показала проба; 0: неизвестна
    pub screen: u32,
    pub step: usize,
    pub economy: u8,
    pub gpu: f64,
    pub cpu: f64,
}

impl Governor {
    pub fn new(setup: Setup, now: f64) -> Self {
        let mut governor = Self {
            setup,
            is_on_battery: false,
            steps: steps_for(setup.is_mobile),
            now,
            cadence: Cadence::new(setup.screen_rate),
            samples: Samples::default(),
            quality: Quality {
                is_auto: setup.is_auto,
                step: 0,
                economy: 0,
                level_limit: 3,
                is_stuck: false,
                is_half_rate: false,
                half_rate_since: 0.,
                half_rate_exits: 0,
                is_capped_30: false,
                running_since: None,
                changed_at: 0.,
            },
            desktop: Desktop::default(),
            phone: Phone::default(),
            slow_screen: PhoneSlowScreen::default(),
            probe: Probe::default(),
        };
        governor.plan_start_without_timer();
        governor
    }

    /// Смотрит, с какой чёткости начинает это устройство.
    pub fn start(&mut self, host: &dyn Host) {
        self.quality.step = self.start_step(host);
    }

    pub fn state(&self) -> GovernorState {
        GovernorState {
            is_auto: self.quality.is_auto,
            is_half_rate: self.quality.is_half_rate,
            is_capped_30: self.quality.is_capped_30,
            screen: self.cadence.rate,
            step: self.quality.step,
            economy: self.quality.economy,
            gpu: self.samples.gpu_median(),
            cpu: median(&self.samples.cpu),
        }
    }

    /// Этот кадр не рисуют: идёт проба экрана.
    pub fn is_skipping(&self) -> bool {
        self.cadence.is_on()
    }

    /// Подбирать уровень или оставить выбор игроку.
    pub fn set_auto(&mut self, is_auto: bool, now: f64) {
        self.now = now;
        self.quality.is_auto = is_auto;
        self.desktop.trial = None;
        self.desktop.previous = None;
        (self.quality.is_capped_30, self.desktop.has_restored_at_30) = (false, false);
        self.cadence.reset();
        self.desktop.reverted_at = LONG_AGO;
        self.quality.level_limit = 3;
        self.desktop.blind_upgrades = 0;
        (self.quality.is_stuck, self.desktop.was_downgraded) = (false, false);
        self.discard_samples(300.);
    }

    /// Сколько кадр отправлял работу видеокарте.
    pub fn submitted(&mut self, milliseconds: f64) {
        push_limited(&mut self.samples.submit, milliseconds, 24);
    }

    /// Ответ видеокарты: сколько заняла.
    pub fn answered(&mut self, milliseconds: f64) {
        if milliseconds > 0.02 && milliseconds < 500. {
            push_limited(&mut self.samples.gpu, milliseconds, 24);
        }
    }

    /// Сколько кадр занял процессор.
    pub fn worked(&mut self, milliseconds: f64) {
        push_limited(&mut self.samples.cpu, milliseconds, 30);
    }

    /// Игрок сменил уровень или устройство оказалось слабым: всё сначала.
    pub fn reset(&mut self, now: f64, host: &mut dyn Host) {
        self.now = now;
        self.forget(host);
        self.quality.running_since = Some(now);
        self.quality.is_stuck = false;
        self.discard_samples(1200.);
    }

    fn forget(&mut self, host: &mut dyn Host) {
        self.phone.forget();
        self.quality.changed_at = self.now;
        self.phone.half_checked_at = Some(self.now);
        (self.quality.is_capped_30, self.desktop.has_restored_at_30) = (false, false);
        self.cadence.reset();
        self.desktop.reverted_at = LONG_AGO;
        self.desktop.stuck_retries = 0;
        (self.desktop.trial, self.desktop.previous) = (None, None);
        (self.desktop.recoveries, self.quality.economy) = (0, 0);
        self.quality.step = self.start_step(host);
        if self.quality.is_half_rate {
            self.set_half_rate(host, false);
        }
        self.quality.half_rate_exits = 0;
        if host.is_weak() {
            self.set_half_rate(host, true);
        }
    }

    /// Кадр занял столько. is_active: город открыт и игрок в нём.
    pub fn step(&mut self, measured: f64, is_active: bool, now: f64, host: &mut dyn Host) {
        self.now = now;
        let frame = self.ignore_skipped_refresh(measured, host);
        if self.setup.is_mobile {
            self.track_hitches(frame, is_active, host);
        }
        if !is_active || frame > 1200. || self.setup.is_fixed {
            self.samples.smooth_since = None;
            self.cadence.stop();
            return;
        }
        if self.feed_cadence(frame, host) {
            return;
        }
        self.samples.smooth_since.get_or_insert(now);
        self.phone.half_checked_at.get_or_insert(now);
        push_limited(&mut self.samples.recent, frame, 24);
        self.quality.running_since.get_or_insert(now);
        if self.apply_planned_start(host) {
            return;
        }
        let is_loading = self.is_city_loading(host);
        if self.setup.is_mobile && self.handle_phone_frame(frame, is_loading, host) {
            return;
        }
        if is_loading && !self.can_judge_while_loading(host) {
            self.adapt_desktop_while_loading(frame, host);
            return;
        }
        if std::mem::take(&mut self.desktop.was_busy) {
            self.samples.busy.clear();
            self.samples.gpu.clear();
        }
        if self.samples.collect(frame, now) {
            self.adapt_to_window(is_loading, host);
        }
    }

    /// На экране 90 Гц кадр через один длится 22 мс: если работы на нём мало, это не перегрузка.
    fn ignore_skipped_refresh(&self, frame: f64, host: &dyn Host) -> f64 {
        if frame > 19. && frame < 25.5 && host.is_90_hz() {
            let gpu = self.samples.gpu_median();
            if gpu > 0. && gpu.max(median(&self.samples.cpu)) < 15. {
                return 16.7;
            }
        }
        frame
    }

    fn running_for(&self) -> f64 {
        self.now - self.quality.running_since.unwrap_or(0.)
    }

    /// Город подгружается в первые секунды после входа или смены уровня.
    fn is_city_loading(&self, host: &dyn Host) -> bool {
        (host.is_queued() && self.running_for() < 20000.) || (host.is_building() && self.running_for() < 14000.)
    }

    /// Видеокарта меряется отдельно, поэтому загрузка не мешает судить о кадре.
    fn can_judge_while_loading(&self, host: &dyn Host) -> bool {
        self.setup.has_timer
            && host.level() == 0
            && self.quality.is_auto
            && host.is_ready()
            && !host.is_building()
            && self.running_for() > 1500.
    }

    fn adapt_to_window(&mut self, is_loading: bool, host: &mut dyn Host) {
        let window = self.summarize();
        self.retry_when_stuck(&window, host);
        self.samples.close_window(window.median);
        if self.setup.is_mobile && host.level() == 0 {
            self.adapt_phone(&window, host);
        } else {
            self.adapt_level(&window, is_loading, host);
        }
    }

    fn summarize(&self) -> Window {
        let frames = &self.samples.window;
        let slow = if self.quality.is_half_rate { 44. } else { 24. };
        let chosen = samples::frames_for_mean(frames, self.setup.is_mobile);
        Window {
            median: median(frames),
            gpu: self.samples.gpu_median(),
            cpu: median(&self.samples.cpu),
            mean: chosen.iter().sum::<f64>() / chosen.len() as f64,
            slow_share: frames.iter().filter(|&&time| time > slow).count() as f64 / frames.len() as f64,
        }
    }

    /// Забывает замеры после перемены и пропускает кадры, пока картинка устаканивается.
    fn discard_samples(&mut self, pause: f64) {
        self.samples.clear_window();
        self.samples.gpu.clear();
        self.samples.cpu.clear();
        self.samples.ignore_until = self.now + pause;
    }

    /// Сколько на самом деле занимает кадр без ожидания экрана; 0: неизвестно.
    fn whole_work(&self) -> f64 {
        if self.setup.has_timer && self.samples.gpu.len() > 5 { self.samples.gpu_median().max(median(&self.samples.cpu)) } else { 0. }
    }

    /// Ступень чёткости, с которой начинает устройство.
    fn start_step(&self, host: &dyn Host) -> usize {
        match self.setup.is_mobile && host.level() == 0 && !host.is_sharpness_chosen() {
            true if host.is_weak() => MOBILE_SLOW_STEP,
            true => MOBILE_START_STEP,
            false => 0,
        }
    }

    fn apply_scale(&self, host: &mut dyn Host) {
        host.set_scale(self.steps[host.level()].get(self.quality.step).copied().unwrap_or(1.));
    }

    fn last_step(&self, host: &dyn Host) -> usize {
        self.steps[host.level()].len() - 1
    }

    /// Показывать каждый второй кадр.
    fn set_half_rate(&mut self, host: &mut dyn Host, is_on: bool) {
        self.quality.is_half_rate = is_on;
        self.quality.half_rate_since = self.now;
        host.set_half_rate(is_on);
    }

    /// Меняет уровень и даёт картинке время устояться.
    fn switch_level(&mut self, level: usize, step: usize, host: &mut dyn Host) {
        if level > host.level() {
            self.samples.baseline = Some(median(&self.samples.recent)).filter(|time| *time > 0.);
        }
        host.set_level(level, self.steps[level][step]);
        self.forget(host);
        self.quality.step = step;
        self.quality.economy = 0;
        self.quality.is_stuck = false;
        self.quality.running_since = Some(self.now);
        self.discard_samples(if level > 1 { 2600. } else { 1800. });
    }

    fn is_mostly_30(&self) -> bool {
        is_mostly_30(&self.samples.last_window, 0.7)
    }
}
