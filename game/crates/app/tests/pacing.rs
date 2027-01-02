//! Регулятор и расписание на выдуманных прогонах решают то же, что в старой игре. Эталон снимает `game/tools/pacing-reference.ts`.

use app::pacing::governor::{Governor, Host, Setup};
use app::pacing::{Chore, Pacer, PacerState};
use serde::Deserialize;

#[derive(Deserialize)]
struct Reference {
    governor: Vec<GovernorRun>,
    scheduler: Vec<SchedulerRun>,
}

#[derive(Deserialize)]
struct GovernorRun {
    seed: u32,
    decisions: Vec<(serde_json::Value, String, Vec<f64>)>,
}

#[derive(Deserialize)]
struct SchedulerRun {
    seed: u32,
    answers: Vec<f64>,
}

fn reference() -> Reference {
    serde_json::from_str(include_str!("pacing.json")).expect("эталон лежит рядом")
}

struct Dice(u32);

impl Dice {
    fn roll(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        f64::from(self.0) / 4294967296.
    }
}

#[derive(Clone, Copy)]
struct Segment {
    refresh: f64,
    load: f64,
    is_building: bool,
    is_queued: bool,
    is_loading: bool,
    is_ready: bool,
    is_busy: bool,
    is_calm: bool,
    is_90: bool,
}

struct Page {
    level: usize,
    scale: f64,
    economy: u8,
    is_half: bool,
    is_weak: bool,
    gpu_power: f64,
    segment: Segment,
    frame: u32,
    decisions: Vec<(u32, String, Vec<f64>)>,
}

impl Page {
    fn note(&mut self, name: &str, numbers: &[f64]) {
        self.decisions.push((self.frame, name.to_owned(), numbers.to_vec()));
    }

    fn gpu_time(&self) -> f64 {
        self.gpu_power
            * self.segment.load
            * [1., 2.1, 2.3, 3.][self.level]
            * (0.2 + 0.8 * self.scale * self.scale)
            * (1. - 0.15 * f64::from(self.economy))
    }
}

impl Host for Page {
    fn level(&self) -> usize {
        self.level
    }
    fn pixel_ratio(&self) -> f64 {
        2.
    }
    fn sharpness_of(&self, level: usize) -> f64 {
        [1., 1.5, 2., 2.][level]
    }
    fn is_sharpness_chosen(&self) -> bool {
        false
    }
    fn is_weak(&self) -> bool {
        self.is_weak && self.level == 0
    }
    fn is_ready(&self) -> bool {
        self.segment.is_ready
    }
    fn is_busy(&self) -> bool {
        self.segment.is_busy
    }
    fn is_building(&self) -> bool {
        self.segment.is_building
    }
    fn is_queued(&self) -> bool {
        self.segment.is_queued
    }
    fn is_loading(&self) -> bool {
        self.segment.is_loading
    }
    fn is_calm(&self) -> bool {
        self.segment.is_calm
    }
    fn is_90_hz(&self) -> bool {
        self.segment.is_90
    }
    fn set_level(&mut self, level: usize, scale: f64) {
        (self.level, self.scale, self.economy) = (level, scale, 0);
        self.note("level", &[level as f64, scale]);
    }
    fn set_scale(&mut self, scale: f64) {
        self.scale = scale;
        self.note("scale", &[scale]);
    }
    fn set_economy(&mut self, economy: u8) {
        self.economy = economy;
        self.note("economy", &[economy.into()]);
    }
    fn set_half_rate(&mut self, is_half: bool) {
        self.is_half = is_half;
        self.note("half", &[f64::from(u8::from(is_half))]);
    }
    fn prepare(&mut self, level: usize) {
        self.note("prepare", &[level as f64]);
    }
    fn remember_level(&mut self, _: usize) {}
}

fn play_governor(seed: u32) -> Vec<(u32, String, Vec<f64>)> {
    let mut dice = Dice(seed);
    let mut now = 1000.;
    let is_mobile = dice.roll() < 0.6;
    let has_timer = dice.roll() < 0.7;
    let level = if is_mobile || dice.roll() < 0.5 { 0 } else { 1 + (dice.roll() * 3.) as usize };
    let is_weak = dice.roll() < 0.2;
    let is_apple_desktop = dice.roll() < 0.3;
    let gpu_power = 2. + dice.roll() * 30.;
    let cpu_power = 2. + dice.roll() * 14.;
    let segment = Segment {
        refresh: 1000. / 60.,
        load: 1.,
        is_building: false,
        is_queued: false,
        is_loading: false,
        is_ready: true,
        is_busy: false,
        is_calm: true,
        is_90: false,
    };
    let mut page = Page { level, scale: 1., economy: 0, is_half: false, is_weak, gpu_power, segment, frame: 0, decisions: vec![] };
    let setup = Setup { is_mobile, has_timer, is_auto: true, is_apple_desktop, ..Setup::default() };
    let mut governor = Governor::new(setup, now);
    governor.start(&page);
    for _ in 0..14 {
        let count = 60 + (dice.roll() * 1400.) as u32;
        page.segment = Segment {
            refresh: 1000. / [60., 60., 120., 90., 30.][(dice.roll() * 5.) as usize],
            load: 0.3 + dice.roll() * 1.7,
            is_building: dice.roll() < 0.15,
            is_queued: dice.roll() < 0.15,
            is_loading: dice.roll() < 0.2,
            is_ready: dice.roll() < 0.9,
            is_busy: dice.roll() < 0.1,
            is_calm: dice.roll() < 0.8,
            is_90: dice.roll() < 0.1,
        };
        let is_active = dice.roll() < 0.9;
        let act = dice.roll();
        if act < 0.05 {
            governor.reset(now, &mut page);
        } else if act < 0.1 {
            governor.set_auto(dice.roll() < 0.7, now);
        }
        for _ in 0..count {
            let cpu = cpu_power * page.segment.load * [1., 1.45, 1.7, 1.9][page.level] * (0.8 + dice.roll() * 0.4);
            let began = now;
            now += cpu;
            governor.submitted(now - began);
            if has_timer {
                governor.answered(page.gpu_time());
            }
            governor.worked(cpu);
            let work = cpu.max(page.gpu_time()).max(if page.is_half { 28. } else { 1. });
            let refresh = page.segment.refresh;
            let mut time = (work / refresh - 0.02).ceil() * refresh;
            if dice.roll() < 0.01 {
                time += dice.roll() * 260.;
            }
            now += (time - cpu).max(0.);
            governor.step(time, is_active, now, &mut page);
            page.frame += 1;
        }
        let state = governor.state();
        let flag = |is_on: bool| f64::from(u8::from(is_on));
        let numbers = [
            flag(state.is_half_rate),
            flag(state.is_capped_30),
            state.screen.into(),
            state.step as f64,
            state.economy.into(),
            state.gpu,
            state.cpu,
        ];
        page.note("state", &numbers);
    }
    page.decisions
}

#[test]
fn governor_invented_runs_decide_like_old_game() {
    // Arrange
    let runs = reference().governor;

    // Act
    let played: Vec<_> = runs.iter().map(|run| play_governor(run.seed)).collect();

    // Assert
    for (run, played) in runs.iter().zip(&played) {
        for (at, (was, is)) in run.decisions.iter().zip(played).enumerate() {
            assert_eq!((was.0.as_u64(), &was.1, &was.2), (Some(is.0.into()), &is.1, &is.2), "зерно {}, решение {at}", run.seed);
        }
        assert_eq!(run.decisions.len(), played.len(), "зерно {}", run.seed);
    }
}

fn play_pacer(seed: u32) -> Vec<f64> {
    const CHORES: [Chore; 6] = [Chore::People, Chore::Cars, Chore::Scenes, Chore::LooseProps, Chore::Animals, Chore::Effects];
    let mut dice = Dice(seed);
    let mut now = 1000.;
    let mut pacer = Pacer::default();
    let mut state = PacerState { is_adaptive: true, ..PacerState::default() };
    let (mut refresh, mut power) = (16.7_f64, 4.);
    let mut answers = vec![];
    for frame in 0..900 {
        if frame % 90 == 0 {
            state = PacerState { is_adaptive: dice.roll() < 0.9, is_heavy_scene: dice.roll() < 0.2, is_throttled: dice.roll() < 0.1 };
            refresh = [8.3, 16.7, 33.4, 21.][(dice.roll() * 4.) as usize];
            power = dice.roll() * 34.;
            if dice.roll() < 0.3 {
                pacer.refresh();
            }
        }
        let dt = (refresh * (0.9 + dice.roll() * 0.2) / 1000.).min(0.05);
        pacer.step(dt, now, state);
        let mut sum = f64::from(pacer.divisor());
        for (index, chore) in CHORES.into_iter().enumerate() {
            let is_forced = chore == Chore::Cars && dice.roll() < 0.05;
            let time = if is_forced { pacer.go_now(chore, dt) } else { pacer.go(chore, dt) };
            sum += time * (index + 2) as f64 * 10.;
        }
        if dice.roll() < 0.1 && pacer.job(Chore::Tile) {
            sum += 1000.;
        }
        sum += pacer.pending(Chore::Cars) * 3.;
        answers.push(sum);
        let work = power * (0.7 + dice.roll() * 0.6);
        now += work.max(refresh);
        pacer.work(work, now);
    }
    answers
}

#[test]
fn pacer_invented_runs_share_frames_like_old_game() {
    // Arrange
    let runs = reference().scheduler;

    // Act
    let played: Vec<_> = runs.iter().map(|run| play_pacer(run.seed)).collect();

    // Assert
    for (run, played) in runs.iter().zip(&played) {
        let other = run.answers.iter().zip(played).position(|(was, is)| was != is);
        assert_eq!(other, None, "зерно {}", run.seed);
    }
}
