//! Игра целиком, без окна.

use app::game::{Game, WindowSize};
use app::input::{InputEvent, MouseButton};
use app::launch::Command;
use app::native::hidden_game;
use app::world::Request;
use render::settings::Setting;

fn open(args: &str) -> Game {
    let command = Command::parse(args.split_whitespace().map(str::to_owned)).expect("строка запуска верная");
    hidden_game(&command, (320, 180), false).expect("видеокарта и карта города на месте")
}

fn draw(game: &mut Game, frames: u32) {
    for _ in 0..frames {
        let now = game.world.moment.now + 1000. / 60.;
        game.step(now, 1. / 60.);
        game.stage.renderer.read_frame();
    }
}

fn press(code: &str) -> InputEvent {
    InputEvent::KeyDown { code: code.into(), is_repeat: false }
}

#[test]
fn frame_window_resized_and_quality_switched_keeps_drawing() {
    // Arrange
    let mut game = open("--mute --seed 1 --at 52,-60,40 --look 300,-10 --effects full");
    let size = |width, height, pixel_ratio| WindowSize { width, height, pixel_ratio };

    // Act
    draw(&mut game, 2);
    let mut pictures = vec![];
    for (window, level) in [(size(1920., 1080., 2.), 3), (size(300., 700., 1.), 0), (size(1., 1., 1.), 1), (size(640., 360., 1.5), 2)] {
        game.resize(window);
        game.world.ask(Request::Quality(Some(level)));
        draw(&mut game, 3);
        let picture = game.stage.renderer.read_frame().expect("кадр нарисован");
        pictures.push((picture.width, picture.height, game.stage.scene.graphics.requested));
    }

    // Assert
    assert_eq!(pictures, [(3840, 2160, 3), (300, 700, 0), (1, 1, 1), (960, 540, 2)]);
    assert_eq!(game.stage.renderer.take_errors(), Vec::<String>::new());
}

#[test]
fn ask_settings_remembers_choice_until_reset() {
    // Arrange
    let mut game = open("--mute --seed 1 --at 52,-60,40");
    let saved = |game: &Game, key| game.world.platform.storage.get(key);

    // Act
    game.world.ask(Request::Quality(Some(2)));
    game.world.ask(Request::Setting(Setting::FieldOfView, 1.2));
    draw(&mut game, 1);
    let chosen = (saved(&game, "spbgr"), saved(&game, "spbgs"));
    game.world.ask(Request::ResetSettings);
    game.world.ask(Request::Quality(None));
    draw(&mut game, 1);

    // Assert
    assert_eq!(chosen, (Some("2".to_owned()), Some(r#"{"fov":1.2}"#.to_owned())));
    assert_eq!((saved(&game, "spbgr"), saved(&game, "spbgs")), (None, None));
    assert!(game.stage.scene.graphics.is_auto);
}

#[test]
fn step_flying_player_moves_while_key_is_held() {
    // Arrange
    let mut game = open("--mute --seed 1 --at 52,-60,40");
    let y = |game: &Game| game.world.player.y;
    let start = y(&game);

    // Act
    game.handle(&press("KeyW"));
    draw(&mut game, 30);
    let flown = y(&game) - start;
    game.handle(&InputEvent::Focused(false));
    draw(&mut game, 60);
    let stopped = y(&game);
    draw(&mut game, 30);

    // Assert
    assert!(flown > 2., "пролетел {flown}");
    assert!(y(&game) - stopped < 0.5, "после потери внимания летит дальше");
}

#[test]
fn handle_mouse_looks_around_after_capture() {
    // Arrange
    let mut game = open("--mute --seed 1 --at 52,-60,40");

    // Act
    game.handle(&InputEvent::MouseDown(MouseButton::Left));
    let wants = game.world.input.wants_capture;
    game.handle(&InputEvent::Captured(true));
    game.handle(&InputEvent::Look { dx: 100., dy: -50. });
    draw(&mut game, 1);

    // Assert
    assert!(wants);
    let player = &game.world.player;
    assert!((player.yaw - 0.21).abs() < 1e-9 && (player.pitch - 0.105).abs() < 1e-9, "{} {}", player.yaw, player.pitch);
}
