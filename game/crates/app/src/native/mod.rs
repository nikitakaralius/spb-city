//! Вход для программы на компьютере: окно, снимок и замер.

mod bench;
pub mod capture;
mod platform;
mod shot;
mod window;

use crate::game::{Game, WindowSize, open_city};
use crate::launch::{Command, FirstPage, HELP};
use crate::platform::{Platform, ShortMemory, Storage};
use gpu::draw::Renderer;
use render::shared_uniforms::SharedUniforms;
use std::process::ExitCode;
use std::rc::Rc;

pub use platform::{DiskStorage, FolderFiles, NativeHome, SystemClock, SystemSpeakers, ThreadPool};

/// Платформа этого компьютера. is_lasting: помнить выбор игрока между запусками.
fn platform_of(command: &Command, is_lasting: bool) -> Result<Platform, String> {
    let files = FolderFiles::find(command.files.as_deref())?;
    let speakers = SystemSpeakers(files.folder().join("sounds"));
    Ok(Platform {
        clock: Rc::new(SystemClock::default()),
        files: Rc::new(files),
        speakers: is_lasting.then(|| Rc::new(speakers) as _),
        storage: if is_lasting { Rc::new(DiskStorage::open()) } else { Rc::new(ShortMemory::default()) },
        threads: Rc::new(ThreadPool::new()),
        is_mobile: false,
        is_on_battery: platform::watch_battery(),
        screen_rate: None,
        home: Rc::new(NativeHome::new(is_lasting)),
    })
}

/// Игра без окна. has_governor: подбирать уровень по скорости, если его не назвали.
pub fn hidden_game(command: &Command, size: (u32, u32), has_governor: bool) -> Result<Game, String> {
    hidden_game_with(command, size, has_governor, Rc::new(ShortMemory::default()))
}

/// То же с данной памятью: так проверяют, что игра помнит между запусками.
pub fn hidden_game_with(command: &Command, size: (u32, u32), has_governor: bool, storage: Rc<dyn Storage>) -> Result<Game, String> {
    let platform = Platform { storage, ..platform_of(command, false)? };
    let shared = SharedUniforms::default();
    let renderer = pollster::block_on(Renderer::headless(size.0, size.1, shared.all())).map_err(|error| error.to_string())?;
    let city = open_city(&*platform.files)?.ok_or("карта города не прочиталась")?;
    let window = WindowSize { width: size.0.into(), height: size.1.into(), pixel_ratio: 1. };
    let mut options = command.options.clone();
    options.is_quality_fixed |= !has_governor;
    options.first_page.get_or_insert(FirstPage::Bare);
    // съёмка и проверки сами ни к кому не подключаются
    options.server.get_or_insert_default();
    Ok(Game::new(renderer, shared, city, platform, options, window))
}

fn run(command: &Command) -> Result<(), String> {
    if command.is_help {
        println!("{HELP}");
        return Ok(());
    }
    match &command.shot {
        Some(path) => shot::take(command, path),
        None if command.options.is_bench && command.is_hidden => bench::run_hidden(command),
        None => window::open(command),
    }
}

pub fn main() -> ExitCode {
    match Command::parse(std::env::args().skip(1)).and_then(|command| run(&command)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(reason) => {
            eprintln!("{reason}");
            ExitCode::FAILURE
        }
    }
}
