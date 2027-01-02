//! Игрок жмёт что попало и пересаживается на что попало: игра не должна падать, терять числа и копить память.
//!
//! Слово `wheel` после минут держит игрока за рулём.
//!
//! `cargo run --release -p app --example wander -- зерно минут [--battle и другие поля запуска]`. Время игры идёт так быстро, как успевает компьютер.

use app::game::{Game, WindowSize};
use app::input::{InputEvent, MouseButton};
use app::launch::Command;
use app::native::hidden_game;
use app::screen::command::Command as Wish;
use app::screen::pages::Page;
use shared::motion::PlayerMode;
use shared::random::{Random, SeededRandom};
use std::collections::BTreeMap;
use std::time::{Duration, Instant};

const SIZE: (u32, u32) = (480, 270);
const FRAME: f64 = 1. / 20.;
const REPORT: f64 = 300.;
const KEYS: &str = "KeyW KeyW KeyW KeyW KeyA KeyS KeyD ShiftLeft Space Space KeyC ControlLeft KeyE KeyE KeyE KeyF KeyF KeyQ \
    KeyR KeyJ KeyB KeyG KeyZ KeyX KeyI KeyL KeyM KeyT KeyN KeyY KeyU KeyV KeyH KeyO KeyP KeyK Tab Escape Backspace Slash \
    Enter Minus Equal Digit1 Digit2 Digit3 Digit4 Digit5 ArrowUp ArrowLeft Backquote KeyW KeyW KeyD";
const WORDS: [&str; 8] = ["невский 28", "исаак", "метро", "кортеж", "трамвай", "ё", "салют", "Никита"];

const WHEEL_KEYS: &str =
    "KeyW KeyW KeyW KeyW KeyW KeyA KeyD KeyA KeyD KeyS Space KeyC KeyL Backspace KeyX KeyT KeyR ArrowUp ArrowLeft ArrowRight";

struct Hands {
    keys: Vec<&'static str>,
    random: SeededRandom,
    /// клавиша и сколько кадров её ещё держать
    held: Vec<(&'static str, u32)>,
    pulled: Option<(MouseButton, u32)>,
}

impl Hands {
    fn chance(&mut self, odds: f64) -> bool {
        self.random.unit() < odds
    }

    fn below(&mut self, most: usize) -> usize {
        ((self.random.unit() * most as f64) as usize).min(most - 1)
    }

    fn press(&mut self, game: &mut Game) {
        let index = self.below(self.keys.len());
        let code = self.keys[index];
        let frames = if self.chance(0.5) { 1 } else { 1 + self.below(200) as u32 };
        game.handle(&InputEvent::KeyDown { code: code.into(), is_repeat: self.held.iter().any(|(held, _)| *held == code) });
        self.held.push((code, frames));
    }

    fn lift(&mut self, game: &mut Game) {
        self.held.iter_mut().for_each(|(_, frames)| *frames -= 1);
        for (code, _) in self.held.extract_if(.., |(_, frames)| *frames == 0) {
            game.handle(&InputEvent::KeyUp { code: code.into() });
        }
        if let Some((button, frames)) = self.pulled {
            self.pulled = (frames > 0).then(|| (button, frames - 1));
            if frames == 0 {
                game.handle(&InputEvent::MouseUp(button));
            }
        }
    }

    fn click(&mut self, game: &mut Game) {
        let [x, y] = [game.window().width, game.window().height].map(|side| side * self.random.unit());
        game.handle(&InputEvent::Point { x, y });
        if self.pulled.is_none() {
            let button = [MouseButton::Left, MouseButton::Left, MouseButton::Right, MouseButton::Middle][self.below(4)];
            game.handle(&InputEvent::MouseDown(button));
            self.pulled = Some((button, self.below(40) as u32));
        }
    }

    /// Окно забирает и отпускает мышь, как просит игра.
    fn follow_capture(game: &mut Game) {
        let wants = game.world.input.wants_capture;
        if wants != game.world.input.is_captured {
            game.handle(&InputEvent::Captured(wants));
        }
    }

    fn drive(&mut self, game: &mut Game) {
        self.lift(game);
        Self::follow_capture(game);
        if self.chance(0.02) {
            Self::board(game);
        }
        if self.chance(0.15) {
            self.press(game);
        }
    }

    /// Ведёт игрока к его машине и сажает, если он не за рулём.
    fn board(game: &mut Game) {
        let world = &mut game.world;
        let parked = world.car.vehicle.own.parked.and_then(|id| world.streets.standing.get(id)).copied();
        if let Some(car) = parked.filter(|_| world.player.mode == PlayerMode::Walk) {
            (world.player.x, world.player.y) = (car.x, car.y);
            game.handle(&InputEvent::KeyDown { code: "KeyF".into(), is_repeat: false });
            game.handle(&InputEvent::KeyUp { code: "KeyF".into() });
        }
    }

    fn fidget(&mut self, game: &mut Game) {
        self.lift(game);
        Self::follow_capture(game);
        if self.chance(0.1) {
            self.press(game);
        }
        if self.chance(0.05) {
            self.click(game);
        }
        if game.world.input.is_captured && self.chance(0.5) {
            let [dx, dy] = [0; 2].map(|_| (self.random.unit() - 0.5) * 120.);
            game.handle(&InputEvent::Look { dx, dy });
        }
        if self.chance(0.01) {
            let down = (self.random.unit() - 0.5) * 400.;
            game.handle(&InputEvent::Wheel(down));
        }
        if game.world.screen.page() != Page::Game && self.chance(0.05) {
            let text = WORDS[self.below(WORDS.len())];
            game.handle(&InputEvent::Text(text.into()));
        }
        if self.chance(0.001) {
            let rides = [PlayerMode::Car, PlayerMode::Car, PlayerMode::Tram, PlayerMode::Plane, PlayerMode::Boat, PlayerMode::Walk];
            game.world.screen.ask(Wish::Mode(rides[self.below(rides.len())]));
        }
        if self.chance(0.0005) {
            game.handle(&InputEvent::Focused(false));
            game.sleep(true);
            game.sleep(false);
            game.handle(&InputEvent::Focused(true));
        }
        if self.chance(0.0005) {
            let [width, height] = [320 + self.below(400), 180 + self.below(300)].map(|side| side as f64);
            game.resize(WindowSize { width, height, pixel_ratio: 1. });
        }
    }
}

/// Память процесса, мегабайты.
fn memory() -> f64 {
    let pid = std::process::id().to_string();
    let answer = std::process::Command::new("ps").args(["-o", "rss=", "-p", &pid]).output().expect("ps отвечает");
    String::from_utf8_lossy(&answer.stdout).trim().parse::<f64>().unwrap_or_default() / 1024.
}

fn check_numbers(game: &Game) {
    let player = &game.world.player;
    let numbers = [player.x, player.y, player.eye_height, player.camera_height, player.yaw, player.pitch, player.ground];
    assert!(numbers.iter().all(|number| number.is_finite()), "числа игрока пропали: {numbers:?}, режим {:?}", player.mode);
    assert!(player.eye_height > -30., "провалился на {}, режим {:?}", player.eye_height, player.mode);
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [seed, minutes] = [0, 1].map(|index| args[index].parse::<u32>().expect("сначала зерно, потом минуты"));
    let alone = ["--mute", "--quality", "0", "--screen", "game", "--server", "", "--seed", &args[0]].map(str::to_owned);
    let command =
        Command::parse(alone.into_iter().chain(args[2..].iter().filter(|word| *word != "wheel").cloned())).expect("строка запуска верная");
    let is_driver = args.get(2).is_some_and(|word| word == "wheel");
    let mut game = hidden_game(&command, SIZE, false).expect("видеокарта и карта города на месте");
    while game.left() > 0 {
        game.step(game.world.moment.now + 16., 0.016);
        std::thread::sleep(Duration::from_millis(2));
    }
    game.lift_veil();
    let mut hands = Hands {
        keys: if is_driver { WHEEL_KEYS } else { KEYS }.split(' ').collect(),
        random: SeededRandom::new(seed),
        held: vec![],
        pulled: None,
    };
    let (mut passed, mut next_report, started) = (0., REPORT, Instant::now());
    let mut modes: BTreeMap<String, u32> = BTreeMap::new();
    let (mut driven, mut hits) = (0f64, 0);
    println!("зерно {seed}: в начале {:.0} МБ", memory());
    while passed < f64::from(minutes) * 60. {
        if is_driver {
            hands.drive(&mut game);
        } else {
            hands.fidget(&mut game);
        }
        game.step(game.world.moment.now + FRAME * 1000., FRAME);
        check_numbers(&game);
        *modes.entry(format!("{:?}", game.world.player.mode)).or_default() += 1;
        passed += FRAME;
        driven = driven.max(game.world.car.vehicle.distance);
        hits = hits.max(game.world.car.vehicle.hits);
        if passed >= next_report {
            next_report += REPORT;
            let errors = game.stage.renderer.take_errors();
            println!(
                "зерно {seed}: {:.0} мин, {:.0} МБ, {:.0} с, {modes:?}, проехал {driven:.0} м, ударов {hits}",
                passed / 60.,
                memory(),
                started.elapsed().as_secs_f64()
            );
            assert!(errors.is_empty(), "видеокарта ругается: {errors:?}");
        }
    }
}
