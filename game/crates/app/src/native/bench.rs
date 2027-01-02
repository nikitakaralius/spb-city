use super::capture::{LONGEST_LOAD, complaints, wait_for_gpu};
use super::hidden_game;
use crate::bench::{Bench, Report};
use crate::launch::Command;
use std::rc::Rc;

const USUAL_SIZE: (u32, u32) = (1920, 1080);
/// Столько кадров процессор готовит впрок, как с окном.
const AHEAD: usize = 2;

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

/// Замер без окна: кадры идут один за другим, экран их не держит.
pub fn run_hidden(command: &Command) -> Result<(), String> {
    let mut game = hidden_game(command, command.size.unwrap_or(USUAL_SIZE), true)?;
    let clock = Rc::clone(&game.world.platform.clock);
    while game.world.is_veiled {
        Bench::lead(&mut game, 0.);
        game.frame(clock.now());
        wait_for_gpu(&mut game, AHEAD);
        if clock.now() > LONGEST_LOAD.as_secs_f64() * 1000. {
            return Err(format!("Город не открылся, осталось {}", game.world.left));
        }
    }
    let mut bench = Bench::new(clock.now());
    while bench.frame(&mut game, clock.now()) {
        wait_for_gpu(&mut game, AHEAD);
    }
    wait_for_gpu(&mut game, 0);
    tell(&bench.finish(&mut game))?;
    let errors = complaints(&game);
    if errors.is_empty() { Ok(()) } else { Err(format!("Видеокарта жалуется:\n{}", errors.join("\n"))) }
}
