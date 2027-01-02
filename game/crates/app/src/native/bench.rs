use super::capture::{complaints, load};
use super::hidden_game;
use crate::bench::{Bench, Report};
use crate::game::Game;
use crate::launch::Command;
use std::rc::Rc;
use std::time::{Duration, Instant};

const USUAL_SIZE: (u32, u32) = (1920, 1080);
/// Столько кадров процессор готовит впрок, как с окном.
const AHEAD: usize = 2;
/// Дольше ответа видеокарты не ждут.
const LONGEST_WAIT: Duration = Duration::from_secs(1);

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
    wait_for_gpu(&mut game, 0);
    tell(&bench.finish(&mut game))?;
    let errors = complaints(&game);
    if errors.is_empty() { Ok(()) } else { Err(format!("Видеокарта жалуется:\n{}", errors.join("\n"))) }
}
