use super::capture::{complaints, load};
use super::hidden_game;
use crate::bench::{Gauge, Leg, Machine, ROUTE_SECONDS, Report, shot_at};
use crate::game::Game;
use crate::launch::Command;
use std::collections::HashMap;
use std::rc::Rc;
use std::time::{Duration, Instant};

const USUAL_SIZE: (u32, u32) = (1920, 1080);
/// Город на месте старта достраивается не меньше и не больше этого, мс.
const SETTLE: (f64, f64) = (3000., 25_000.);

/// Столько кадров процессор готовит впрок, как с окном.
const AHEAD: usize = 2;
/// Дольше ответа видеокарты не ждут.
const LONGEST_WAIT: Duration = Duration::from_secs(1);

enum Stage {
    Settle { from: f64 },
    Fly { from: f64, last: f64 },
}

/// Ведёт камеру по пути замера и записывает каждый кадр.
pub struct Bench {
    stage: Stage,
    frames: Vec<Gauge>,
    /// какой по счёту нарисованный кадр какой записи отвечает
    drawn: HashMap<u64, usize>,
    loading: f64,
}

impl Bench {
    /// now: миллисекунды с запуска, когда место старта стало видно.
    pub fn new(now: f64) -> Self {
        Self { stage: Stage::Settle { from: now }, frames: vec![], drawn: HashMap::new(), loading: now / 1000. }
    }

    fn lead(game: &mut Game, seconds: f64) -> Leg {
        let shot = shot_at(seconds);
        let ground = game.world.ground.height(shot.x, shot.y, 30.).unwrap_or(0.);
        game.world.player.lead([shot.x, shot.y, ground + shot.height], shot.yaw, shot.pitch);
        shot.leg
    }

    /// Один кадр. false: проезд закончен.
    pub fn frame(&mut self, game: &mut Game, now: f64) -> bool {
        self.listen(game);
        match self.stage {
            Stage::Settle { from } => {
                Self::lead(game, 0.);
                game.frame(now);
                let waited = now - from;
                if waited >= SETTLE.0 && (game.left() == 0 || waited >= SETTLE.1) {
                    game.log_gpu_times();
                    self.stage = Stage::Fly { from: now, last: now };
                }
            }
            Stage::Fly { from, last } => {
                let seconds = (now - from) / 1000.;
                if seconds > ROUTE_SECONDS {
                    return false;
                }
                let leg = Self::lead(game, seconds);
                let clock = Rc::clone(&game.world.platform.clock);
                let started = clock.now();
                if !game.frame(now) {
                    return true;
                }
                let work = clock.now() - started;
                if now > last {
                    self.drawn.insert(game.drawn(), self.frames.len());
                    self.frames.push(Gauge { leg, time: now - last, work, gpu: None });
                }
                self.stage = Stage::Fly { from, last: now };
            }
        }
        true
    }

    fn listen(&mut self, game: &mut Game) {
        for (drawn, time) in game.gpu_times() {
            if let Some(&at) = self.drawn.get(&drawn) {
                self.frames[at].gpu = Some(time);
            }
        }
    }

    pub fn finish(mut self, game: &mut Game) -> Report {
        wait_for_gpu(game, 0);
        self.listen(game);
        let window = game.window();
        let graphics = &game.stage.scene.graphics;
        let machine = Machine {
            build: env!("CARGO_PKG_VERSION").to_owned(),
            gpu: game.stage.renderer.gpu_name().to_owned(),
            screen: format!("{} на {}, плотность {}", window.width, window.height, window.pixel_ratio),
            quality: graphics.requested,
            sharpness: graphics.resolution_scale,
            loading: self.loading,
        };
        Report::new(self.frames, machine)
    }
}

/// Печатает итог: человеку в поток ошибок, строку JSON в обычный вывод.
pub fn tell(report: &Report) -> Result<(), String> {
    eprintln!(
        "{}: {:.0} кадров в секунду (улица {:.0}, полёт {:.0}), кадр обычно {:.1} мс, 95 из 100 до {:.1}, рывков {}",
        report.verdict(),
        report.fps,
        report.fps_street,
        report.fps_sky,
        report.frame.usual,
        report.frame.slow,
        report.hitches
    );
    println!("{}", serde_json::to_string(report).map_err(|error| error.to_string())?);
    Ok(())
}

/// Ждёт, пока видеокарта закончит всё, кроме стольких кадров.
fn wait_for_gpu(game: &mut Game, most: usize) {
    let started = Instant::now();
    while game.unfinished() > most && started.elapsed() < LONGEST_WAIT {
        std::thread::sleep(Duration::from_micros(100));
    }
}

/// Замер без окна: кадры идут один за другим, экран их не держит.
pub fn run_hidden(command: &Command) -> Result<(), String> {
    let mut game = hidden_game(command, command.size.unwrap_or(USUAL_SIZE), true)?;
    let clock = Rc::clone(&game.world.platform.clock);
    load(&mut game, |game| {
        Bench::lead(game, 0.);
        game.frame(clock.now());
    })?;
    game.lift_veil();
    let mut bench = Bench::new(clock.now());
    while bench.frame(&mut game, clock.now()) {
        wait_for_gpu(&mut game, AHEAD);
    }
    tell(&bench.finish(&mut game))?;
    let errors = complaints(&game);
    if errors.is_empty() { Ok(()) } else { Err(format!("Видеокарта жалуется:\n{}", errors.join("\n"))) }
}
