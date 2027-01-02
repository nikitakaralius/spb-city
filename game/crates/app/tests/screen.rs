//! Экран внутри игры: что нажали, то и случилось.

use app::game::Game;
use app::input::{InputEvent, MouseButton};
use app::launch::Command;
use app::native::hidden_game;
use app::screen::pages::Page;
use play::net::nickname;
use render::sky::WeatherKind;
use render::time_of_day::TimeOfDay;
use shared::motion::PlayerMode;

const SIZE: (u32, u32) = (1280, 720);
const RETURN_BUTTON: [f64; 2] = [800., 628.];

fn open(args: &str) -> Game {
    let line = format!("--mute --seed 1 --time day --weather clear {args}");
    let command = Command::parse(line.split_whitespace().map(str::to_owned)).expect("строка запуска верная");
    hidden_game(&command, SIZE, false).expect("видеокарта и карта города на месте")
}

fn draw(game: &mut Game, frames: u32) {
    for _ in 0..frames {
        let now = game.world.moment.now + 1000. / 60.;
        game.step(now, 1. / 60.);
        game.stage.renderer.read_frame();
    }
}

fn draw_until(game: &mut Game, is_done: impl Fn(&Game) -> bool) {
    while !is_done(game) {
        draw(game, 1);
    }
}

fn press(game: &mut Game, code: &str) {
    game.handle(&InputEvent::KeyDown { code: code.into(), is_repeat: false });
    game.handle(&InputEvent::KeyUp { code: code.into() });
    draw(game, 1);
}

fn click(game: &mut Game, x: f64, y: f64) {
    game.handle(&InputEvent::Point { x, y });
    game.handle(&InputEvent::MouseDown(MouseButton::Left));
    game.handle(&InputEvent::MouseUp(MouseButton::Left));
    draw(game, 1);
}

#[test]
fn press_tab_opens_menu_and_gives_mouse_back() {
    // Arrange
    let mut game = open("--screen game");
    game.world.input.wants_capture = true;
    draw(&mut game, 1);

    // Act
    press(&mut game, "Tab");
    let in_menu = (game.world.screen.page(), game.world.input.wants_capture);
    press(&mut game, "Tab");

    // Assert
    assert_eq!(in_menu, (Page::Menu, false));
    assert_eq!((game.world.screen.page(), game.world.input.wants_capture), (Page::Game, true));
}

#[test]
fn press_city_keys_change_time_weather_and_water() {
    // Arrange
    let mut game = open("--screen game");
    draw(&mut game, 1);

    // Act
    press(&mut game, "KeyT");
    press(&mut game, "KeyR");
    press(&mut game, "KeyU");
    press(&mut game, "KeyN");

    // Assert
    let outdoors = &game.world.outdoors;
    assert_ne!(outdoors.day.time(), TimeOfDay::Day);
    assert_ne!(outdoors.weather(), WeatherKind::Clear);
    assert!(outdoors.flood.is_flooding());
    assert!(game.world.ground.palace_bridge.is_raising());
}

#[test]
fn click_open_map_moves_player_there() {
    // Arrange
    let mut game = open("--screen game");
    draw(&mut game, 1);
    let from = [game.world.player.x, game.world.player.y];
    press(&mut game, "KeyM");
    let was_open = game.world.is_map_open;

    // Act
    click(&mut game, 740., 360.);
    draw_until(&mut game, |game| game.world.player.body.jump().is_none());

    // Assert
    let player = &game.world.player;
    assert!(was_open && !game.world.is_map_open);
    assert!(player.x > from[0] + 20. && (player.y - from[1]).abs() < 5., "перенесли из {from:?} в {:?}", [player.x, player.y]);
    assert_eq!(player.mode, PlayerMode::Walk);
}

#[test]
fn press_play_while_loading_waits_and_then_remembers_name() {
    // Arrange
    // без сервера имя не спрашивают; по этому адресу никого нет
    let mut game = open("--screen start --server ws://127.0.0.1:9");
    draw(&mut game, 1);

    // Act
    click(&mut game, 640., 564.);
    press(&mut game, "Enter");
    let too_early = game.world.screen.page();
    game.world.left = 0;
    draw(&mut game, 1);
    // поехала даль: кнопка уже никуда не девается
    game.world.left = 2;
    draw(&mut game, 1);
    click(&mut game, 640., 564.);
    game.handle(&InputEvent::Text("Никита".into()));
    press(&mut game, "Enter");

    // Assert
    assert_eq!(too_early, Page::Start);
    assert_eq!(game.world.screen.page(), Page::Game);
    assert!(!game.world.holds_veil);
    assert_eq!(game.world.platform.storage.get(nickname::KEY).as_deref(), Some("Никита"));
}

#[test]
fn choose_boat_and_car_in_menu_changes_ride_and_model() {
    // Arrange
    let mut game = open("--screen game");
    draw(&mut game, 2);
    let before = game.world.car.vehicle.car.garage.profile.id;
    press(&mut game, "Tab");

    // Act
    click(&mut game, 639., 241.);
    draw(&mut game, 1);
    if game.world.screen.page() == Page::Game {
        press(&mut game, "Tab");
    }
    click(&mut game, 732., 149.);
    draw(&mut game, 1);
    draw_until(&mut game, |game| game.world.player.body.jump().is_none());

    // Assert
    assert_eq!(game.world.screen.page(), Page::Game);
    assert_eq!(game.world.player.mode, PlayerMode::Boat);
    assert_ne!(game.world.car.vehicle.car.garage.profile.id, before);
}

#[test]
fn press_return_after_walk_brings_player_back_to_street_and_time() {
    // Arrange
    let mut game = open("--at -1502,830 --time night --screen game");
    while game.left() > 0 {
        draw(&mut game, 1);
    }
    game.lift_veil();
    draw(&mut game, 300);
    let from = [game.world.player.x, game.world.player.y];
    game.world.screen.enter(false);
    game.world.outdoors.set_time(TimeOfDay::Day);
    (game.world.player.x, game.world.player.y) = (52., -60.);
    draw(&mut game, 1);

    // Act
    click(&mut game, RETURN_BUTTON[0], RETURN_BUTTON[1]);
    draw_until(&mut game, |game| game.world.player.body.jump().is_none());

    // Assert
    let player = &game.world.player;
    assert_eq!(game.world.screen.page(), Page::Game);
    assert_eq!(game.world.outdoors.day.time(), TimeOfDay::Night);
    assert!((player.x - from[0]).hypot(player.y - from[1]) < 5., "ушли из {from:?}, вернулись в {:?}", [player.x, player.y]);
}

#[test]
fn open_with_boat_flag_near_river_starts_on_water() {
    // Arrange, Act
    let mut game = open("--at 52,-60 --boat --screen game");
    draw(&mut game, 1);
    draw_until(&mut game, |game| game.world.player.body.jump().is_none());

    // Assert
    assert_eq!(game.world.player.mode, PlayerMode::Boat);
}
