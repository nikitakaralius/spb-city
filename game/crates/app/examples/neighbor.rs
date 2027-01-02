//! Вторая игра для проверки страницы: программа без окна стоит в городе и слушается строк из stdin.
//! cargo run -p app --example neighbor -- --server ws://127.0.0.1:5190/play --at 52,-60 --screen game
//! Строки: `down MouseLeft`, `up KeyW`, `aim восток,север,высота`, `shot файл.png`. В ответ каждые 0,2 с печатает, что у неё происходит.

use app::game::Game;
use app::input::{InputEvent, MouseButton};
use app::launch::Command;
use app::native::{capture, hidden_game};
use std::io::BufRead;
use std::path::Path;
use std::sync::mpsc;
use std::time::{Duration, Instant};

const SIZE: (u32, u32) = (960, 540);
const FRAME: Duration = Duration::from_micros(16_667);
const NEWS_EVERY: Duration = Duration::from_millis(200);

fn event_of(code: &str, is_down: bool) -> InputEvent {
    match (code, is_down) {
        ("MouseLeft", true) => InputEvent::MouseDown(MouseButton::Left),
        ("MouseLeft", false) => InputEvent::MouseUp(MouseButton::Left),
        (code, true) => InputEvent::KeyDown { code: code.into(), is_repeat: false },
        (code, false) => InputEvent::KeyUp { code: code.into() },
    }
}

fn aim(game: &mut Game, place: &str) {
    let numbers: Vec<f64> = place.split(',').map(|number| number.parse().expect("три числа через запятую")).collect();
    let player = &mut game.world.player;
    let (dx, dy, up) = (numbers[0] - player.x, numbers[1] - player.y, numbers[2] - player.camera_height);
    (player.yaw, player.pitch) = (dx.atan2(dy), up.atan2(dx.hypot(dy)));
}

fn obey(game: &mut Game, line: &str) {
    let (word, rest) = line.split_once(' ').expect("слово и к нему что-то ещё");
    match word {
        "down" => game.handle(&event_of(rest, true)),
        "up" => game.handle(&event_of(rest, false)),
        "aim" => aim(game, rest),
        "shot" => {
            let picture = game.stage.renderer.read_frame().expect("кадр нарисован");
            capture::save(Path::new(rest), &picture).expect("снимок записался");
        }
        _ => panic!("соседка не знает слова {word}"),
    }
}

fn main() {
    let command = Command::parse(std::env::args().skip(1)).expect("строка запуска верная");
    let mut game = hidden_game(&command, SIZE, false).expect("видеокарта и карта города на месте");
    game.world.platform.storage.set(play::net::nickname::KEY, "Программа");
    capture::load(&mut game, |game| {
        let now = game.world.moment.now + 16.;
        game.step(now, 0.016);
        game.stage.renderer.wait_pipelines();
    })
    .expect("город догрузился");
    game.lift_veil();
    game.handle(&InputEvent::Captured(true));
    let (sender, lines) = mpsc::channel();
    std::thread::spawn(move || {
        for line in std::io::stdin().lock().lines().map_while(Result::ok) {
            if sender.send(line).is_err() {
                return;
            }
        }
    });
    let (mut last, mut told) = (Instant::now(), Instant::now());
    loop {
        std::thread::sleep(FRAME.saturating_sub(last.elapsed()));
        let passed = last.elapsed().as_secs_f64();
        last = Instant::now();
        game.step(game.world.moment.now + 1000. * passed, passed.min(0.1));
        game.stage.renderer.read_frame();
        loop {
            match lines.try_recv() {
                Ok(line) => obey(&mut game, &line),
                Err(mpsc::TryRecvError::Empty) => break,
                // страница ушла, соседке тоже пора
                Err(mpsc::TryRecvError::Disconnected) => return,
            }
        }
        if told.elapsed() >= NEWS_EVERY {
            told = Instant::now();
            println!("{}", app::spy::describe(&game));
        }
    }
}
