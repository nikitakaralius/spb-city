//! Общее для сценариев: город без окна, кадры, клавиши и звук в память.
#![allow(dead_code, reason = "каждый сценарий берёт своё")]

pub mod server;

use std::path::Path;
use std::rc::Rc;
use std::time::{Duration, Instant};

use app::game::Game;
use app::input::InputEvent;
use app::launch::Command;
use app::native::hidden_game;
use sound::files::{Folder, Library};
use sound::graph::{Context, Studio};

const LONGEST_LOAD: Duration = Duration::from_secs(180);
const RATE: f64 = 48_000.;
const FRAME: f64 = 1. / 60.;
const LONGEST_STEP: f64 = 0.1;

/// Город без сервера: к чужой игре проверки не подключаются.
pub fn open(args: &str) -> Game {
    let alone = ["--server".to_owned(), String::new()];
    let command = Command::parse(args.split_whitespace().map(str::to_owned).chain(alone)).expect("строка запуска верная");
    hidden_game(&command, (1280, 720), false).expect("видеокарта и карта города на месте")
}

/// Город с местным сервером, игрока зовут `name`.
pub fn join(args: &str, name: &str, server: &str, size: (u32, u32)) -> Game {
    let asked = ["--server".to_owned(), server.to_owned()];
    let command = Command::parse(args.split_whitespace().map(str::to_owned).chain(asked)).expect("строка запуска верная");
    let game = hidden_game(&command, size, false).expect("видеокарта и карта города на месте");
    game.world.platform.storage.set(play::net::nickname::KEY, name);
    game
}

/// Несколько игр идут вместе по настоящим часам: у сервера время своё. На занятом компьютере кадры длиннее шага игры,
/// поэтому секунды считаются пройденные игрой.
pub fn live(games: &mut [&mut Game], seconds: f64, mut watch: impl FnMut(&mut [&mut Game])) {
    let (mut last, mut played) = (Instant::now(), 0.);
    while played < seconds {
        let passed = last.elapsed().as_secs_f64();
        if passed < FRAME {
            std::thread::sleep(Duration::from_secs_f64(FRAME - passed));
            continue;
        }
        last = Instant::now();
        let dt = passed.min(LONGEST_STEP);
        played += dt;
        for game in games.iter_mut() {
            let now = game.world.moment.now + 1000. * passed;
            game.step(now, dt);
            game.stage.renderer.read_frame();
        }
        watch(games);
    }
}

pub fn draw(game: &mut Game, frames: u32) {
    for _ in 0..frames {
        let now = game.world.moment.now + 1000. * FRAME;
        game.step(now, FRAME);
        game.stage.renderer.wait_pipelines();
        game.stage.renderer.read_frame();
    }
}

pub fn load(game: &mut Game) {
    build(game);
    game.lift_veil();
}

/// Ждёт город, но картинку входа не убирает.
pub fn build(game: &mut Game) {
    let (started, mut quiet) = (Instant::now(), 0);
    while quiet < 12 {
        draw(game, 1);
        quiet = if game.left() == 0 { quiet + 1 } else { 0 };
        assert!(started.elapsed() < LONGEST_LOAD, "окружение не догрузилось, осталось {}", game.left());
        std::thread::sleep(Duration::from_millis(1));
    }
}

pub fn key(code: &str) -> InputEvent {
    InputEvent::KeyDown { code: code.into(), is_repeat: false }
}

pub fn release(code: &str) -> InputEvent {
    InputEvent::KeyUp { code: code.into() }
}

pub fn save(game: &mut Game, name: &str) {
    let picture = game.stage.renderer.read_frame().expect("кадр нарисован");
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let mut encoder = png::Encoder::new(std::fs::File::create(&path).unwrap(), picture.width, picture.height);
    encoder.set_color(png::ColorType::Rgba);
    let bytes: Vec<u8> = picture.bytes.as_chunks::<4>().0.iter().flat_map(|&[red, green, blue, _]| [red, green, blue, 255]).collect();
    encoder.write_header().and_then(|mut writer| writer.write_image_data(&bytes)).unwrap();
    println!("{}", path.display());
}

/// Подводит игрока к привезённой машине и сажает за руль.
pub fn board(game: &mut Game) {
    let parked = game.world.car.vehicle.own.parked.and_then(|id| game.world.streets.standing.get(id)).copied();
    let parked = parked.expect("машину привезли");
    (game.world.player.x, game.world.player.y) = (parked.x, parked.y);
    game.handle(&key("KeyF"));
}

/// Громкость куска: средняя по мощности и самый высокий отсчёт.
#[derive(Clone, Copy, Debug)]
pub struct Heard {
    pub loudness: f64,
    pub peak: f64,
}

/// Звук игры, посчитанный в память вместо колонок.
pub struct Listening(Studio);

pub fn listen(game: &mut Game) -> Listening {
    let (context, studio) = Context::offline(RATE);
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../client/sounds");
    let files = Rc::new(Library::new(&context, Folder(folder)));
    game.world.sound.start(context, files);
    Listening(studio)
}

impl Listening {
    /// Рисует кадры и слушает их.
    pub fn play(&mut self, game: &mut Game, frames: u32) -> Heard {
        let (mut power, mut count, mut peak) = (0., 0., 0f64);
        for _ in 0..frames {
            draw(game, 1);
            for sample in self.0.render((RATE * FRAME) as usize).into_iter().flatten().map(f64::from) {
                assert!(sample.is_finite());
                power += sample * sample;
                count += 1.;
                peak = peak.max(sample.abs());
            }
        }
        Heard { loudness: (power / count).sqrt(), peak }
    }
}
