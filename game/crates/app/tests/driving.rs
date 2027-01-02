//! Езда в игре целиком, без окна: машину привозят, игрок садится, едет и выходит. Картинки ложатся в папку для проверок.

use std::path::Path;
use std::time::{Duration, Instant};

use app::game::Game;
use app::input::InputEvent;
use app::launch::Command;
use app::native::hidden_game;
use shared::motion::PlayerMode;

const LONGEST_LOAD: Duration = Duration::from_secs(120);

fn open(args: &str) -> Game {
    let command = Command::parse(args.split_whitespace().map(str::to_owned)).expect("строка запуска верная");
    hidden_game(&command, (1280, 720), false).expect("видеокарта и карта города на месте")
}

fn draw(game: &mut Game, frames: u32) {
    for _ in 0..frames {
        let now = game.world.moment.now + 1000. / 60.;
        game.step(now, 1. / 60.);
        game.stage.renderer.wait_pipelines();
        game.stage.renderer.read_frame();
    }
}

fn load(game: &mut Game) {
    let (started, mut quiet) = (Instant::now(), 0);
    while quiet < 12 {
        draw(game, 1);
        quiet = if game.left() == 0 { quiet + 1 } else { 0 };
        assert!(started.elapsed() < LONGEST_LOAD, "окружение не догрузилось, осталось {}", game.left());
        std::thread::sleep(Duration::from_millis(1));
    }
    game.lift_veil();
}

fn press(code: &str) -> InputEvent {
    InputEvent::KeyDown { code: code.into(), is_repeat: false }
}

fn save(game: &mut Game, name: &str) {
    let picture = game.stage.renderer.read_frame().expect("кадр нарисован");
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let mut encoder = png::Encoder::new(std::fs::File::create(&path).unwrap(), picture.width, picture.height);
    encoder.set_color(png::ColorType::Rgba);
    let bytes: Vec<u8> = picture.bytes.as_chunks::<4>().0.iter().flat_map(|&[red, green, blue, _]| [red, green, blue, 255]).collect();
    encoder.write_header().and_then(|mut writer| writer.write_image_data(&bytes)).unwrap();
    println!("{}", path.display());
}

#[test]
fn step_player_boards_delivered_car_drives_and_leaves_it() {
    // Arrange
    let mut game = open("--mute --seed 1 --at 201.375,-311.5 --look 258,0 --time 14:00 --weather clear --quality 2");
    load(&mut game);
    draw(&mut game, 200);
    let parked = game.world.car.vehicle.own.parked.and_then(|id| game.world.streets.standing.get(id)).copied().expect("машину привезли");

    // Act
    game.handle(&press("KeyF"));
    let advice = game.world.car.said.take();
    (game.world.player.x, game.world.player.y) = (parked.x, parked.y);
    game.handle(&press("KeyF"));
    draw(&mut game, 30);
    let boarded = game.world.player.mode;
    save(&mut game, "game-car-inside.png");
    game.handle(&press("KeyL"));
    game.handle(&press("KeyW"));
    draw(&mut game, 150);
    let driven = game.world.car.vehicle.distance;
    save(&mut game, "game-car-outside.png");
    game.handle(&InputEvent::KeyUp { code: "KeyW".into() });
    game.handle(&press("KeyF"));
    draw(&mut game, 30);
    save(&mut game, "game-car-left.png");

    // Assert
    assert!(advice.as_ref().is_some_and(|text| text.starts_with("Машина в ")), "{advice:?}");
    assert_eq!((boarded, game.world.player.mode), (PlayerMode::Car, PlayerMode::Walk));
    assert!(driven > 8., "проехал {driven}");
    assert_eq!(game.stage.renderer.take_errors(), Vec::<String>::new());
}
