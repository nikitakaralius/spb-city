//! Улицы в игре целиком, без окна: машины едут, трамвай везёт, кортеж проезжает. Картинки ложатся в папку для проверок.

use std::path::Path;
use std::time::{Duration, Instant};

use app::game::Game;
use app::launch::Command;
use app::native::hidden_game;
use app::screen::command::Command as Wish;
use app::screen::map::search::CityEvent;
use shared::motion::PlayerMode;

const LONGEST_LOAD: Duration = Duration::from_secs(180);

fn open(args: &str) -> Game {
    let command = Command::parse(args.split_whitespace().map(str::to_owned)).expect("строка запуска верная");
    let mut game = hidden_game(&command, (1280, 720), false).expect("видеокарта и карта города на месте");
    load(&mut game);
    game.lift_veil();
    game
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
fn live_streets_are_open_cars_trams_and_ships_move() {
    // Arrange
    let mut game = open("--mute --seed 1 --at 800,-460 --look 110,0 --time 14:00 --weather clear --quality 2");
    draw(&mut game, 120);
    let places = |game: &Game| game.world.streets.traffic.cars().iter().map(|car| (car.id, [car.x, car.y])).collect::<Vec<_>>();
    let before = places(&game);

    // Act
    draw(&mut game, 300);

    // Assert
    save(&mut game, "streets-nevsky.png");
    let after = places(&game);
    let moved =
        before.iter().filter(|(id, at)| after.iter().any(|(other, now)| id == other && (now[0] - at[0]).hypot(now[1] - at[1]) > 5.));
    let moved = moved.count();
    // трамвай появляется наугад, на это даётся минута игры
    for _ in 0..3600 {
        if !game.world.streets.trams.trams.is_empty() {
            break;
        }
        draw(&mut game, 1);
    }
    let streets = &game.world.streets;
    println!(
        "машин {}, сдвинулись {moved}, трамваев {}, судов {}, у причалов {}",
        after.len(),
        streets.trams.trams.len(),
        streets.ships.ships.len(),
        streets.ships.moored.len()
    );
    assert!(after.len() > 20 && moved > 10);
    assert!(!streets.trams.trams.is_empty() && streets.ships.moored.len() > 10);
    assert_eq!(game.stage.renderer.take_errors(), Vec::<String>::new());
}

#[test]
fn live_streets_are_in_battle_only_standing_cars_remain() {
    // Arrange
    let mut game = open("--mute --seed 1 --battle --at 800,-460 --look 110,0 --time 14:00 --weather clear --quality 1");

    // Act
    draw(&mut game, 60);

    // Assert
    let streets = &game.world.streets;
    assert_eq!((streets.traffic.cars().len(), streets.trams.trams.len()), (0, 0));
    assert_eq!((streets.ships.ships.len(), streets.ships.moored.len()), (0, 0));
}

#[test]
fn step_tram_is_called_from_menu_player_rides_it() {
    // Arrange
    let mut game = open("--mute --seed 1 --at 1100,150 --look 0,0 --time 14:00 --weather clear --quality 2");

    // Act
    game.world.screen.ask(Wish::Event(CityEvent::Tram));
    draw(&mut game, 30);
    let start = [game.world.player.x, game.world.player.y];
    draw(&mut game, 1200);
    save(&mut game, "streets-tram.png");

    // Assert
    let player = &game.world.player;
    let ridden = (player.x - start[0]).hypot(player.y - start[1]);
    println!("проехал {ridden:.1} м");
    assert_eq!(player.mode, PlayerMode::Tram);
    assert!(ridden > 15.);
    assert_eq!(game.stage.renderer.take_errors(), Vec::<String>::new());
}

#[test]
fn step_motorcade_is_called_from_menu_it_passes_with_siren() {
    // Arrange
    let mut game = open("--mute --seed 1 --at 700.8,-424.2 --look 106,1 --time 20:00 --weather clear --quality 2");
    draw(&mut game, 60);

    // Act
    game.world.screen.ask(Wish::Event(CityEvent::Motorcade));
    let mut nearest = f64::INFINITY;
    let mut is_saved = false;
    for _ in 0..900 {
        draw(&mut game, 1);
        let siren = game.world.streets.siren.map_or(f64::INFINITY, |siren| siren.distance);
        nearest = nearest.min(siren);
        if siren < 28. && !is_saved {
            is_saved = true;
            save(&mut game, "streets-motorcade.png");
        }
    }

    // Assert
    println!("кортеж подъехал на {nearest:.1} м");
    assert!(nearest < 30.);
}
