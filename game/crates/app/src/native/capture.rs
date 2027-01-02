use crate::game::Game;
use gpu::draw::Snapshot;
use std::fs::File;
use std::io::BufWriter;
use std::path::Path;
use std::time::{Duration, Instant};

/// Дольше этого город вокруг одного места не грузится.
pub const LONGEST_LOAD: Duration = Duration::from_secs(180);
/// Дольше ответа видеокарты не ждут.
const LONGEST_WAIT: Duration = Duration::from_secs(1);
/// Столько кадров подряд догружать нечего: новые сетки успели попросить свои шейдеры.
const QUIET_FRAMES: u32 = 12;

/// Ждёт, пока видеокарта закончит всё, кроме стольких кадров.
pub fn wait_for_gpu(game: &mut Game, most: usize) {
    let started = Instant::now();
    while game.unfinished() > most && started.elapsed() < LONGEST_WAIT {
        std::thread::sleep(Duration::from_micros(100));
    }
}

/// Рисует кадры, пока всё вокруг игрока не встанет на место. Ответ: сколько их было.
pub fn load(game: &mut Game, mut draw: impl FnMut(&mut Game)) -> Result<u32, String> {
    let started = Instant::now();
    let (mut frames, mut quiet) = (0, 0);
    while quiet < QUIET_FRAMES {
        draw(game);
        wait_for_gpu(game, 0);
        frames += 1;
        let left = game.left();
        quiet = if left == 0 { quiet + 1 } else { 0 };
        if started.elapsed() > LONGEST_LOAD {
            return Err(format!("За {} с окружение не догрузилось, осталось {left}", LONGEST_LOAD.as_secs()));
        }
        if left > 0 {
            std::thread::sleep(Duration::from_millis(1));
        }
    }
    Ok(frames)
}

/// Жалобы видеокарты, одинаковые один раз.
pub fn complaints(game: &Game) -> Vec<String> {
    let mut errors = game.stage.renderer.take_errors();
    errors.sort();
    errors.dedup();
    errors
}

pub fn save(path: &Path, picture: &Snapshot) -> Result<(), String> {
    let explain = |error: &dyn std::fmt::Display| format!("{}: {error}", path.display());
    let file = File::create(path).map_err(|error| explain(&error))?;
    let mut encoder = png::Encoder::new(BufWriter::new(file), picture.width, picture.height);
    encoder.set_color(png::ColorType::Rgba);
    let mut bytes = picture.bytes.clone();
    bytes.as_chunks_mut::<4>().0.iter_mut().for_each(|dot| dot[3] = 255);
    encoder.write_header().and_then(|mut writer| writer.write_image_data(&bytes)).map_err(|error| explain(&error))
}
