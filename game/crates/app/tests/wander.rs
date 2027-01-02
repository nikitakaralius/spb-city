//! Игрок жмёт что попало: ходит, ездит, стреляет, плавает, летает, открывает меню и карту.
//! Сломать игру так нельзя. `SPB_WANDER=600` гоняет её столько секунд игры вместо обычных, `SPB_WANDER_SEED` меняет путь.

mod common;

use app::game::Game;
use app::input::{InputEvent, MouseButton};
use app::world::Request;
use common::{key, listen, load, open, release};
use render::sky::WeatherKind;
use render::time_of_day::TimeOfDay;
use shared::random::{Random, SeededRandom};
use world::player::{Arrival, VIEWPOINTS};

const USUAL_SECONDS: f64 = 15.;
const FRAMES_PER_SECOND: u32 = 60;
const KEYS: [&str; 46] = [
    "KeyW",
    "KeyW",
    "KeyW",
    "KeyW",
    "KeyA",
    "KeyS",
    "KeyD",
    "KeyF",
    "KeyF",
    "KeyE",
    "KeyR",
    "KeyQ",
    "KeyC",
    "KeyX",
    "KeyZ",
    "KeyV",
    "KeyG",
    "KeyH",
    "KeyI",
    "KeyJ",
    "KeyL",
    "KeyM",
    "KeyN",
    "KeyO",
    "KeyP",
    "KeyT",
    "KeyU",
    "KeyY",
    "KeyB",
    "Space",
    "Space",
    "ShiftLeft",
    "Tab",
    "Escape",
    "Escape",
    "Enter",
    "Backspace",
    "Slash",
    "Digit1",
    "Digit2",
    "Digit3",
    "Digit4",
    "Equal",
    "Minus",
    "ArrowUp",
    "ArrowLeft",
];
const WEATHERS: [WeatherKind; 5] = [WeatherKind::Clear, WeatherKind::Rain, WeatherKind::Storm, WeatherKind::Snow, WeatherKind::Cloud];
const TIMES: [TimeOfDay; 4] = [TimeOfDay::Day, TimeOfDay::Night, TimeOfDay::Winter, TimeOfDay::Dusk];

fn from_environment(name: &str) -> Option<f64> {
    std::env::var(name).ok()?.parse().ok()
}

fn pick<T: Copy>(random: &mut SeededRandom, list: &[T]) -> T {
    list[(random.unit() * list.len() as f64) as usize]
}

/// Одно случайное действие.
fn meddle(game: &mut Game, random: &mut SeededRandom, held: &mut Vec<&'static str>) -> String {
    let choice = random.unit();
    if choice < 0.5 {
        let code = pick(random, &KEYS);
        held.push(code);
        game.handle(&key(code));
        code.to_owned()
    } else if choice < 0.62 {
        held.drain(..).for_each(|code| game.handle(&release(code)));
        "отпустил всё".to_owned()
    } else if choice < 0.8 {
        let button = pick(random, &[MouseButton::Left, MouseButton::Left, MouseButton::Right]);
        let at = [random.unit() * 1280., random.unit() * 720.];
        game.handle(&InputEvent::Point { x: at[0], y: at[1] });
        game.handle(&InputEvent::MouseDown(button));
        format!("{button:?} в {at:?}")
    } else if choice < 0.9 {
        [MouseButton::Left, MouseButton::Right].into_iter().for_each(|button| game.handle(&InputEvent::MouseUp(button)));
        "отпустил мышь".to_owned()
    } else if choice < 0.94 {
        let delta = random.unit() * 400. - 200.;
        game.handle(&InputEvent::Wheel(delta));
        format!("колесо {delta}")
    } else if choice < 0.96 {
        let spot = &VIEWPOINTS[(random.unit() * VIEWPOINTS.len() as f64) as usize];
        game.world.player.body.jump_to(Arrival::Walk { at: [spot.x, spot.y], yaw_degrees: spot.heading });
        format!("перенос {} {}", spot.x, spot.y)
    } else if choice < 0.98 {
        let weather = pick(random, &WEATHERS);
        game.world.outdoors.set_weather(weather);
        format!("{weather:?}")
    } else if choice < 0.99 {
        let time = pick(random, &TIMES);
        game.world.outdoors.set_time(time);
        format!("{time:?}")
    } else {
        let level = (random.unit() * 4.) as usize;
        game.world.ask(Request::Quality(Some(level)));
        format!("качество {level}")
    }
}

fn is_sane(game: &Game) -> bool {
    let (player, car) = (&game.world.player, &game.world.car.vehicle.state);
    [player.x, player.y, player.eye_height, player.yaw, player.pitch, car.x, car.y, car.ground, car.heading, car.speed]
        .iter()
        .all(|number| number.is_finite())
}

fn memory() -> String {
    let id = std::process::id().to_string();
    let answer = std::process::Command::new("ps").args(["-o", "rss=", "-p", &id]).output();
    answer.map_or_else(|_| "?".to_owned(), |answer| String::from_utf8_lossy(&answer.stdout).trim().to_owned())
}

#[test]
fn step_random_keys_and_clicks_keep_game_alive() {
    // Arrange
    let seconds = from_environment("SPB_WANDER");
    let seed = from_environment("SPB_WANDER_SEED").unwrap_or(7.) as u32;
    let mut random = SeededRandom::new(seed);
    let mut game = open(&format!("--seed {seed} --quality 1 --screen game"));
    load(&mut game);
    let mut sound = listen(&mut game);
    game.handle(&InputEvent::Captured(true));
    let mut held = vec![];

    // Act
    let frames = (seconds.unwrap_or(USUAL_SECONDS) * f64::from(FRAMES_PER_SECOND)) as u32;
    for frame in 0..frames {
        if frame % 12 == 0 {
            let done = meddle(&mut game, &mut random, &mut held);
            if seconds.is_some() {
                println!("{frame} {done}");
            }
        }
        let [dx, dy] = [random.unit() * 24. - 11.5, random.unit() * 8. - 4.];
        game.handle(&InputEvent::Look { dx, dy });
        sound.play(&mut game, 1);
        if game.take_exit() {
            println!("{frame}: попросил выйти");
        }
        if seconds.is_some() && frame % 1800 == 0 {
            let player = &game.world.player;
            println!("{frame}: память {} КБ, {:?} в {:.0} {:.0}", memory(), player.mode, player.x, player.y);
        }

        // Assert
        assert!(is_sane(&game), "кадр {frame}, {:?}", game.world.player.mode);
        assert_eq!(game.stage.renderer.take_errors(), Vec::<String>::new(), "кадр {frame}");
    }
}
