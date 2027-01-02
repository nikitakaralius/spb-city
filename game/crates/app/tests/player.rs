//! Игрок в настоящем городе, без окна: те же клавиши, что в игре.

use app::game::Game;
use app::input::InputEvent;
use app::launch::Command;
use app::native::hidden_game;
use app::world::World;
use shared::motion::{PlayerMode, Stance};
use std::collections::HashMap;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

const SIZE: (u32, u32) = (320, 180);
const FRAME: f64 = 1. / 60.;

fn open(place: &str) -> Game {
    let command = Command::parse(format!("--mute --seed 1 --quality 0 --screen game {place}").split_whitespace().map(str::to_owned));
    let mut game = hidden_game(&command.expect("строка запуска верная"), SIZE, false).expect("видеокарта и карта города на месте");
    let started = Instant::now();
    while game.left() > 0 && started.elapsed() < Duration::from_secs(120) {
        draw(&mut game, 1);
        std::thread::sleep(Duration::from_millis(2));
    }
    assert_eq!(game.left(), 0, "город не построился");
    game.lift_veil();
    draw(&mut game, 30);
    game
}

fn draw(game: &mut Game, frames: u32) {
    for _ in 0..frames {
        let now = game.world.moment.now + FRAME * 1000.;
        game.step(now, FRAME);
        game.stage.renderer.read_frame();
    }
}

fn press(game: &mut Game, code: &str) {
    game.handle(&InputEvent::KeyDown { code: code.into(), is_repeat: false });
}

fn release(game: &mut Game, code: &str) {
    game.handle(&InputEvent::KeyUp { code: code.into() });
}

fn hold(game: &mut Game, codes: &[&str], frames: u32) {
    codes.iter().for_each(|code| press(game, code));
    draw(game, frames);
    codes.iter().for_each(|code| release(game, code));
}

fn place(world: &World) -> [f64; 2] {
    [world.player.x, world.player.y]
}

fn distance([x, y]: [f64; 2], [to_x, to_y]: [f64; 2]) -> f64 {
    f64::hypot(x - to_x, y - to_y)
}

/// Открытая площадь: Дворцовая.
const SQUARE: &str = "--at 52,-60 --look 318,0";

#[test]
fn walk_and_run_on_square_move_at_old_speeds() {
    // Arrange
    let mut game = open(SQUARE);
    let start = place(&game.world);

    // Act
    hold(&mut game, &["KeyW"], 120);
    let walked = distance(start, place(&game.world));
    draw(&mut game, 60);
    let middle = place(&game.world);
    hold(&mut game, &["KeyW", "ShiftLeft"], 120);
    let run = distance(middle, place(&game.world));

    // Assert
    assert!((6. ..9.).contains(&walked), "за две секунды прошёл {walked}");
    assert!(run > walked * 1.8, "за две секунды пробежал {run}");
    assert_eq!(game.world.player.mode, PlayerMode::Walk);
    assert_eq!(game.stage.renderer.take_errors(), Vec::<String>::new());
}

#[test]
fn jump_and_crouch_move_eyes_and_return() {
    // Arrange
    let mut game = open(SQUARE);
    let standing = game.world.player.camera_height;

    // Act
    press(&mut game, "Space");
    draw(&mut game, 8);
    release(&mut game, "Space");
    let in_jump = (game.world.player.is_in_air, game.world.player.eye_height - standing);
    draw(&mut game, 60);
    let after_jump = game.world.player.is_in_air;
    hold(&mut game, &["KeyC"], 40);
    let crouched = (game.world.player.feet.stance(), standing - game.world.player.camera_height);
    hold(&mut game, &["KeyC"], 40);

    // Assert
    assert!(in_jump.0 && in_jump.1 > 0.3, "в прыжке {in_jump:?}");
    assert!(!after_jump);
    assert!(crouched.0 == Stance::Crouch && crouched.1 > 0.5, "присел {crouched:?}");
    assert!((game.world.player.camera_height - standing).abs() < 0.05);
}

#[test]
fn boat_key_near_river_boards_sails_and_returns_ashore() {
    // Arrange
    let mut game = open(SQUARE);
    press(&mut game, "KeyB");
    release(&mut game, "KeyB");
    let started = Instant::now();
    while game.world.player.mode != PlayerMode::Boat && started.elapsed() < Duration::from_secs(120) {
        draw(&mut game, 1);
        std::thread::sleep(Duration::from_millis(2));
    }
    let (mode, start) = (game.world.player.mode, place(&game.world));

    // Act
    // под конец на пути может встать чужое судно, поэтому важна лучшая скорость за всё время
    press(&mut game, "KeyW");
    let mut fastest = 0_f64;
    for _ in 0..180 {
        draw(&mut game, 1);
        fastest = fastest.max(game.world.outdoors.boat_speed.unwrap_or_default());
    }
    release(&mut game, "KeyW");
    let sailed = distance(start, place(&game.world));
    let pose = game.world.player.boat_pose();
    press(&mut game, "KeyG");
    draw(&mut game, 30);

    // Assert
    assert_eq!(mode, PlayerMode::Boat);
    assert!(sailed > 8. && fastest > 4., "проплыл {sailed}, скорость {fastest}");
    assert!(pose.is_some());
    assert_eq!(game.world.player.mode, PlayerMode::Walk);
    assert!(!game.world.ground.is_water(game.world.player.x, game.world.player.y));
}

#[test]
fn roof_dropped_onto_by_glider_carries_player_until_descend_key() {
    // Arrange: крыша под точкой, где она точно есть
    let mut game = open("--at 120,-420 --look 90,0");
    let [x, y] = place(&game.world);
    let roof = (0..4000).find_map(|step| {
        let at = [x + f64::from(step % 80) * 3. - 120., y + f64::from(step / 80) * 3. - 75.];
        app::parts::player::roof_at(&game.world, at).filter(|&height| height > 8.).map(|height| [at[0], at[1], height])
    });
    let spot = roof.expect("рядом есть крыша");

    // Act
    app::parts::player::act(&mut game.world, 0., Default::default(), |body, moment| body.stand_on_roof(moment, spot));
    draw(&mut game, 5);
    let on_roof = (game.world.player.mode, game.world.player.eye_height - spot[2]);
    let label = game.world.player.nearby.action.map(|action| action.label());
    press(&mut game, "KeyE");
    draw(&mut game, 5);

    // Assert
    assert_eq!((on_roof.0, label), (PlayerMode::Roof, Some("Вниз")));
    assert!((on_roof.1 - 1.72).abs() < 0.5, "глаза над крышей {}", on_roof.1);
    assert_eq!(game.world.player.mode, PlayerMode::Walk);
    assert!(game.world.player.eye_height < 6.);
}

#[test]
fn jump_to_far_place_waits_for_tiles_and_arrives() {
    // Arrange
    let mut game = open(SQUARE);
    let target = [1560., -1180.];

    // Act
    game.world.player.body.jump_to(world::player::Arrival::Walk { at: target, yaw_degrees: 90. });
    let mut frames = 0;
    while game.world.player.body.jump().is_some() && frames < 2000 {
        draw(&mut game, 1);
        std::thread::sleep(Duration::from_millis(4));
        frames += 1;
    }

    // Assert
    assert!(frames > 1 && frames < 2000, "ждал {frames} кадров");
    assert!(distance(target, place(&game.world)) < 40.);
    let tile = shared::city::tile_index_at(game.world.player.x, game.world.player.y).expect("место в городе");
    assert!(game.world.town.around.shape(tile).is_some());
}

#[test]
fn hurt_to_death_lets_go_of_keys_and_revives() {
    // Arrange
    let mut game = open(SQUARE);
    press(&mut game, "KeyW");

    // Act
    game.world.player.change(|body, health, scene| health.hurt(body, scene, 1000., "Проверка"));
    draw(&mut game, 3);
    let (is_dead, is_idle) = (game.world.player.health.life.is_dead(), game.world.input.is_idle());
    let place_of_death = place(&game.world);
    press(&mut game, "KeyW");
    draw(&mut game, 30);
    let crawled = distance(place_of_death, place(&game.world));
    draw(&mut game, 60 * 12);

    // Assert
    assert!(is_dead && is_idle);
    assert!(crawled < 1., "мёртвый прошёл {crawled}");
    assert!(!game.world.player.health.life.is_dead());
}

#[test]
fn flood_on_the_square_puts_into_boat_and_back_on_feet() {
    // Arrange
    let mut game = open(SQUARE);
    press(&mut game, "KeyU");

    // Act
    draw(&mut game, 700);
    let in_flood = (game.world.player.mode, game.world.outdoors.flood.is_on_streets());
    press(&mut game, "KeyU");
    draw(&mut game, 700);

    // Assert
    assert_eq!(in_flood, (PlayerMode::Boat, true));
    assert_eq!(game.world.player.mode, PlayerMode::Walk);
}

#[test]
fn open_at_the_wall_steps_away_and_keeps_asked_pitch() {
    // Act
    let game = open("--at 1135,-1040 --look 20,8");

    // Assert
    let player = &game.world.player;
    assert!(distance(place(&game.world), [1133.667, -1038.004]) < 0.01, "{:?}", place(&game.world));
    assert!((player.yaw.to_degrees() + 40.).abs() < 0.01);
    assert!((player.pitch.to_degrees() - 8.).abs() < 0.01);
}

#[test]
fn run_past_people_on_fast_screen_keeps_them_in_place() {
    // Arrange: на быстром экране толпу считают не каждый кадр
    const FAST_FRAME: f64 = 1. / 120.;
    let mut game = open("--at 300,-349 --look 104,0");
    let step = |game: &mut Game| {
        let now = game.world.moment.now + FAST_FRAME * 1000.;
        game.step(now, FAST_FRAME);
        game.stage.renderer.read_frame();
    };
    (0..360).for_each(|_| step(&mut game));
    let started = Instant::now();
    while game.world.people.drawn_places().count() < 5 && started.elapsed() < Duration::from_secs(120) {
        step(&mut game);
    }
    let mut last: HashMap<_, _> = game.world.people.drawn_places().collect();
    let (mut seen, mut longest) = (0, 0_f64);

    // Act
    press(&mut game, "KeyW");
    press(&mut game, "ShiftLeft");
    for _ in 0..480 {
        step(&mut game);
        let places: HashMap<_, _> = game.world.people.drawn_places().collect();
        for (person, place) in &places {
            if let Some(&before) = last.get(person) {
                seen += 1;
                longest = longest.max(distance(before, *place));
            }
        }
        last = places;
    }

    // Assert
    println!("сдвигов {seen}, самый длинный {longest:.3} м");
    assert!(seen > 500, "рядом почти никого: {seen}");
    assert!(longest < 0.25, "человек прыгнул на {longest:.2} м");
}

#[test]
fn choose_frame_limit_waits_for_screen_only_with_limit() {
    // Arrange
    let mut games = ["1", "2"].map(|limit| open(&format!("{SQUARE} --settings {{\"fps\":{limit}}}")));
    for game in &games {
        game.world.platform.is_on_battery.store(false, Ordering::Relaxed);
    }

    // Act
    let playing = games.each_ref().map(Game::is_unlimited);
    games.iter_mut().for_each(|game| game.world.is_map_open = true);
    let on_map = games.each_ref().map(Game::is_unlimited);

    // Assert
    assert_eq!((playing, on_map), ([false, true], [false, false]));
}
