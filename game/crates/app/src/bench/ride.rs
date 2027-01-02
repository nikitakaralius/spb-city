use super::{Gauge, Leg, Machine, ROUTE_SECONDS, Report, shot_at};
use crate::game::Game;
use std::collections::HashMap;
use std::rc::Rc;

/// Город на месте старта достраивается не меньше и не больше этого, мс.
const SETTLE: (f64, f64) = (3000., 25_000.);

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

    pub fn lead(game: &mut Game, seconds: f64) -> Leg {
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
                let (started, worked) = (clock.now(), clock.worked());
                if !game.frame(now) {
                    return true;
                }
                let work = clock.now() - started;
                let cpu = clock.worked().zip(worked).map(|(now, before)| now - before);
                if now > last {
                    self.drawn.insert(game.drawn(), self.frames.len());
                    self.frames.push(Gauge { leg, time: now - last, work, cpu, gpu: None });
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
