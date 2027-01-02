//! Те же прогоны и те же решения, что в `client/tests/engine/frame-governor.test.ts`.

use super::{Governor, Host, Setup};
use Decision::{Economy, HalfRate, Level, Prepare, Scale};

const FRAME: f64 = 1000. / 60.;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Decision {
    Prepare(usize),
    Level(usize, f64),
    Scale(f64),
    Economy(u8),
    HalfRate(bool),
}

/// Игра, у которой время кадра зависит от уровня и чёткости. Помнит, что и на каком кадре решил регулятор.
struct Page {
    level: usize,
    scale: f64,
    economy: u8,
    is_weak: bool,
    frames: u32,
    decisions: Vec<(u32, Decision)>,
}

impl Page {
    fn new(level: usize) -> Self {
        Self { level, scale: 1., economy: 0, is_weak: false, frames: 0, decisions: vec![] }
    }

    fn note(&mut self, decision: Decision) {
        self.decisions.push((self.frames, decision));
    }
}

impl Host for Page {
    fn level(&self) -> usize {
        self.level
    }
    fn pixel_ratio(&self) -> f64 {
        1.
    }
    fn sharpness_of(&self, _: usize) -> f64 {
        1.
    }
    fn is_sharpness_chosen(&self) -> bool {
        false
    }
    fn is_weak(&self) -> bool {
        self.is_weak
    }
    fn is_ready(&self) -> bool {
        true
    }
    fn is_busy(&self) -> bool {
        false
    }
    fn is_building(&self) -> bool {
        false
    }
    fn is_queued(&self) -> bool {
        false
    }
    fn is_loading(&self) -> bool {
        false
    }
    fn is_calm(&self) -> bool {
        true
    }
    fn is_90_hz(&self) -> bool {
        false
    }
    fn set_level(&mut self, level: usize, scale: f64) {
        (self.level, self.scale) = (level, scale);
        self.note(Level(level, scale));
    }
    fn set_scale(&mut self, scale: f64) {
        self.scale = scale;
        self.note(Scale(scale));
    }
    fn set_economy(&mut self, economy: u8) {
        self.economy = economy;
        self.note(Economy(economy));
    }
    fn set_half_rate(&mut self, is_half: bool) {
        self.note(HalfRate(is_half));
    }
    fn prepare(&mut self, level: usize) {
        self.note(Prepare(level));
    }
    fn remember_level(&mut self, _: usize) {}
}

type Cost = fn(&Page) -> f64;

struct Run {
    page: Page,
    governor: Governor,
    now: f64,
    frame: Cost,
    gpu: Option<Cost>,
    cpu: f64,
}

impl Run {
    fn new(page: Page, is_mobile: bool, frame: Cost, gpu: Option<Cost>) -> Self {
        let setup = Setup { is_mobile, has_timer: gpu.is_some(), is_auto: true, ..Setup::default() };
        let mut governor = Governor::new(setup, 1000.);
        governor.start(&page);
        Self { governor, page, now: 1000., frame, gpu, cpu: 3. }
    }

    fn run(&mut self, count: u32) {
        for _ in 0..count {
            let time = (self.frame)(&self.page);
            self.now += self.cpu;
            self.governor.submitted(self.cpu);
            if let Some(gpu) = self.gpu {
                self.governor.answered(gpu(&self.page));
            }
            self.governor.worked(self.cpu);
            self.now += time - self.cpu;
            self.governor.step(time, true, self.now, &mut self.page);
            self.page.frames += 1;
        }
    }
}

#[test]
fn probe_fast_gpu_before_entry_prepares_best_level_and_turns_it_on() {
    // Arrange
    let mut run = Run::new(Page::new(0), false, |_| FRAME, Some(|_| 3.));

    // Act
    while run.governor.probe(run.now, &mut run.page) {
        run.now += 2.;
        run.governor.submitted(2.);
        run.governor.answered(3.);
        run.now += 30.;
    }
    run.run(120);

    // Assert
    assert_eq!(run.page.decisions, [(0, Prepare(3)), (39, Level(3, 1.))]);
}

#[test]
fn step_smooth_desktop_without_timer_climbs_level_by_level() {
    // Arrange
    let mut run = Run::new(Page::new(0), false, |_| FRAME, None);

    // Act
    run.run(4000);

    // Assert
    assert_eq!(run.page.decisions, [(159, Level(1, 1.)), (546, Level(2, 1.)), (1102, Level(3, 1.))]);
}

fn heavy_gpu(page: &Page) -> f64 {
    26. * [1., 2.1][page.level] * (0.2 + 0.8 * page.scale * page.scale) * (1. - 0.15 * f64::from(page.economy))
}

#[test]
fn step_overloaded_desktop_lowers_sharpness_then_level() {
    // Arrange
    let mut run = Run::new(Page::new(1), false, |page| FRAME.max(heavy_gpu(page)), Some(heavy_gpu));

    // Act
    run.run(3000);

    // Assert
    assert_eq!(run.page.decisions, [(16, Scale(0.75)), (93, Level(0, 1.)), (197, Scale(0.85))]);
}

#[test]
fn step_desktop_screen_holds_30_keeps_sharpness_and_waits() {
    // Arrange
    let mut run = Run::new(Page::new(0), false, |_| FRAME * 2., Some(|_| 12.));

    // Act
    run.run(600);

    // Assert
    assert_eq!(run.page.decisions, [(29, Economy(0)), (29, Scale(1.))]);
    let state = run.governor.state();
    assert!(state.is_capped_30 && state.screen == 30);
}

#[test]
fn step_window_knows_screen_rate_answers_without_measuring() {
    // Arrange
    let page = Page::new(0);
    let setup = Setup { has_timer: true, is_auto: true, screen_rate: Some(60.), ..Setup::default() };
    let governor = Governor::new(setup, 1000.);
    let mut run = Run { governor, ..Run::new(page, false, |_| FRAME * 2., Some(|_| 12.)) };

    // Act
    run.run(40);

    // Assert
    let state = run.governor.state();
    assert!(!state.is_capped_30 && state.screen == 60);
}

#[test]
fn step_smooth_phone_sharpens_step_by_step() {
    // Arrange
    let mut run = Run::new(Page::new(0), true, |_| FRAME, Some(|_| 5.));

    // Act
    run.run(3000);

    // Assert
    assert_eq!(run.governor.state().step, 1);
    assert_eq!(run.page.decisions, [(159, Scale(0.79)), (355, Scale(0.86)), (550, Scale(0.93)), (746, Scale(1.))]);
}

#[test]
fn step_slow_phone_saves_then_halves_frame_rate() {
    // Arrange
    let mut run = Run::new(Page::new(0), true, |page| 27. - f64::from(page.economy), Some(|_| 10.));
    run.cpu = 20.;

    // Act
    run.run(3000);

    // Assert
    assert_eq!(run.page.decisions, [(67, Economy(1)), (723, HalfRate(true))]);
}

#[test]
fn step_phone_recovered_after_slow_step_returns_to_last_smooth_step() {
    // Arrange
    let gpu: Cost = |page| 26. * page.scale * page.scale;
    let mut run = Run::new(Page::new(0), true, |page| FRAME.max(26. * page.scale * page.scale), Some(gpu));

    // Act
    run.run(4000);

    // Assert
    assert_eq!(run.page.decisions, [(69, Scale(0.6)), (751, Scale(0.66))]);
}

#[test]
fn step_phone_screen_holds_30_keeps_sharpness() {
    // Arrange
    let mut run = Run::new(Page::new(0), true, |_| FRAME * 2., Some(|_| 12.));

    // Act
    run.run(1500);

    // Assert
    let state = run.governor.state();
    assert!(state.is_capped_30 && state.screen == 30 && !state.is_half_rate);
    assert_eq!(run.page.decisions, [(152, Scale(0.93)), (332, Scale(1.))]);
}

#[test]
fn reset_weak_phone_halves_frame_rate_at_low_sharpness() {
    // Arrange
    let mut run = Run::new(Page { is_weak: true, ..Page::new(0) }, true, |_| FRAME, Some(|_| 5.));

    // Act
    run.governor.reset(1000., &mut run.page);

    // Assert
    assert_eq!(run.governor.state().step, 7);
    assert_eq!(run.page.decisions, [(0, HalfRate(true))]);
}
