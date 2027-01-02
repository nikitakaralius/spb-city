use super::capture::{complaints, load, save};
use super::hidden_game;
use crate::launch::{Command, FirstPage};
use std::path::Path;

const USUAL_SIZE: (u32, u32) = (1280, 720);
/// За столько кадров сходятся сглаживание, экспозиция и тени.
const USUAL_FRAMES: u32 = 90;
/// Шаг времени съёмки: от запуска к запуску одинаковый.
const STEP: f64 = 1. / 60.;

/// Снимает один кадр без окна.
pub fn take(command: &Command, path: &str) -> Result<(), String> {
    let mut game = hidden_game(command, command.size.unwrap_or(USUAL_SIZE), false)?;
    let mut now = 0.;
    let mut draw = |game: &mut crate::game::Game| {
        now += STEP * 1000.;
        game.step(now, STEP);
    };
    let loading = load(&mut game, &mut draw)?;
    if command.options.first_page == Some(FirstPage::Start) {
        game.world.left = 0;
    } else {
        game.lift_veil();
    }
    for _ in 0..command.frames.unwrap_or(USUAL_FRAMES) {
        draw(&mut game);
        game.stage.renderer.wait_pipelines();
        game.stage.renderer.read_frame();
    }
    let picture = game.stage.renderer.read_frame().ok_or("кадр не прочитался")?;
    save(Path::new(path), &picture)?;
    println!("{path}: {}x{}, кадров загрузки {loading}", picture.width, picture.height);
    let errors = complaints(&game);
    if errors.is_empty() { Ok(()) } else { Err(format!("Видеокарта жалуется:\n{}", errors.join("\n"))) }
}
