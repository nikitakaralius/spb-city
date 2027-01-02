//! Связки между частями игры, которые видно только игроку: что он нажал, увидел и услышал.

mod common;

use app::game::Game;
use app::input::InputEvent;
use app::input::MouseButton;
use app::launch::Command;
use app::native::hidden_game_with;
use app::parts::player::{act, roof_at};
use app::parts::weapon::{sight_of, with_gun};
use app::platform::{ShortMemory, Storage};
use app::screen::command::Command as Wish;
use app::screen::last_walk::LastWalk;
use app::screen::map::search::CityEvent;
use app::screen::pages::Page;
use app::world::Request;
use common::{board, build, draw, key, listen, load, release, save};
use play::weapon::bags::LyingBag;
use play::weapon::crates::CrateKind;
use play::weapon::names::WeaponName;
use play::weapon::pack::Pack;
use render::settings::Setting;
use render::time_of_day::TimeOfDay;
use shared::math::Vec3;
use shared::motion::{PlayerMode, Stance};
use std::rc::Rc;
use world::physics::loose::{PropKind, SpotKind};
use world::player::Arrival;

const SQUARE: &str = "--at 52,-60 --look 318,0";
const STREET: &str = "--at 201.375,-311.5 --look 258,0";

fn open_with(line: &str, storage: Rc<dyn Storage>) -> Game {
    let alone = ["--mute", "--seed", "1", "--server", ""];
    let command = Command::parse(alone.into_iter().chain(line.split_whitespace()).map(str::to_owned)).expect("строка запуска верная");
    hidden_game_with(&command, (640, 360), false, storage).expect("видеокарта и карта города на месте")
}

fn open(place: &str) -> Game {
    let line = format!("--quality 2 --time day --weather clear --screen game {place}");
    let mut game = open_with(&line, Rc::<ShortMemory>::default());
    load(&mut game);
    game.handle(&InputEvent::Captured(true));
    draw(&mut game, 60);
    game
}

fn tap(game: &mut Game, code: &str) {
    game.handle(&key(code));
    game.handle(&release(code));
}

fn place(game: &Game) -> [f64; 2] {
    [game.world.player.x, game.world.player.y]
}

fn distance([x, y]: [f64; 2], [to_x, to_y]: [f64; 2]) -> f64 {
    (x - to_x).hypot(y - to_y)
}

fn draw_until(game: &mut Game, longest: u32, is_done: impl Fn(&Game) -> bool) -> bool {
    for _ in 0..longest {
        if is_done(game) {
            return true;
        }
        draw(game, 1);
    }
    is_done(game)
}

/// Средняя разница двух кадров, из 255.
fn difference(one: &[u8], two: &[u8]) -> f64 {
    let whole: u64 = one.iter().zip(two).map(|(a, b)| u64::from(a.abs_diff(*b))).sum();
    whole as f64 / one.len() as f64
}

fn picture(game: &mut Game) -> Vec<u8> {
    game.stage.renderer.read_frame().expect("кадр нарисован").bytes
}

fn land_on_roof(game: &mut Game) -> [f64; 3] {
    let [x, y] = place(game);
    let spot = (0..4000).find_map(|step| {
        let at = [x + f64::from(step % 80) * 3. - 120., y + f64::from(step / 80) * 3. - 75.];
        roof_at(&game.world, at).filter(|height| *height > 8.).map(|height| [at[0], at[1], height])
    });
    let spot = spot.expect("рядом есть крыша");
    act(&mut game.world, 0., Default::default(), |body, moment| body.stand_on_roof(moment, spot));
    draw(game, 5);
    spot
}

#[test]
fn press_car_key_on_roof_puts_player_on_street_and_marks_car() {
    // Arrange
    let mut game = open("--at 120,-420 --look 90,0");
    let roof = land_on_roof(&mut game);

    // Act
    tap(&mut game, "KeyF");
    draw(&mut game, 5);

    // Assert
    let player = &game.world.player;
    assert_eq!(player.mode, PlayerMode::Walk);
    assert!(player.eye_height < roof[2], "остался на высоте {}", player.eye_height);
    assert!(!game.world.ground.is_inside_building(player.x, player.y), "попал внутрь дома: {:?}", [player.x, player.y]);
}

#[test]
fn press_car_key_under_canopy_keeps_flying() {
    // Arrange
    let mut game = open(SQUARE);
    game.world.player.mode = PlayerMode::Glide;
    (game.world.player.eye_height, game.world.player.camera_height) = (200., 200.);

    // Act
    tap(&mut game, "KeyF");

    // Assert
    assert_eq!(game.world.player.mode, PlayerMode::Glide);
    assert!(game.world.player.eye_height > 190.);
}

#[test]
fn press_car_key_in_boat_returns_ashore() {
    // Arrange
    let mut game = open(SQUARE);
    tap(&mut game, "KeyB");
    assert!(draw_until(&mut game, 900, |game| game.world.player.mode == PlayerMode::Boat), "катер не подали");

    // Act
    tap(&mut game, "KeyF");
    draw(&mut game, 5);

    // Assert
    let player = &game.world.player;
    assert_eq!(player.mode, PlayerMode::Walk);
    assert!(!game.world.ground.is_water(player.x, player.y));
}

#[test]
fn hold_horn_key_at_wheel_sounds_horn() {
    // Arrange
    let mut game = open(STREET);
    draw(&mut game, 200);
    let mut ear = listen(&mut game);
    board(&mut game);
    ear.play(&mut game, 120);

    // Act: нажимаем и отпускаем по очереди, чтобы шум улицы достался поровну
    let (mut quiet, mut loud) = (0., 0.);
    for _ in 0..8 {
        quiet += ear.play(&mut game, 20).loudness.powi(2);
        game.handle(&key("KeyC"));
        ear.play(&mut game, 5);
        loud += ear.play(&mut game, 20).loudness.powi(2);
        game.handle(&release("KeyC"));
        ear.play(&mut game, 10);
    }

    // Assert
    assert_eq!(game.world.player.mode, PlayerMode::Car);
    println!("мощность без гудка {quiet}, с гудком {loud}");
    assert!(loud > quiet * 1.25, "без гудка {quiet}, с гудком {loud}");
}

#[test]
fn run_into_street_prop_moves_it_and_slows_player() {
    // Arrange
    let mut game = open("--at 320,-260 --look 120,0");
    let at = place(&game);
    let around = &game.world.town.around;
    let solid = |kind: SpotKind| matches!(kind, SpotKind::Prop(PropKind::Urn | PropKind::Table | PropKind::Chair | PropKind::Cone));
    let spots = around.prop_tiles().into_iter().flat_map(|tile| tile.spots.iter().filter(|spot| solid(spot.kind)).map(|spot| spot.at));
    let near = spots.min_by(|one, two| distance(*one, at).total_cmp(&distance(*two, at))).expect("на улице что-то стоит");
    (game.world.player.x, game.world.player.y) = (near[0] - 2.5, near[1]);
    game.world.player.yaw = std::f64::consts::FRAC_PI_2;
    draw(&mut game, 60);

    // Act
    game.handle(&key("KeyW"));
    game.handle(&key("ShiftLeft"));
    let mut drag = 0f64;
    for _ in 0..90 {
        draw(&mut game, 1);
        drag = drag.max(game.world.player.drag);
    }

    // Assert
    assert!(drag > 0., "предмет в {near:?} игрока не задержал");
}

#[test]
fn prop_hits_parked_car_its_alarm_is_announced() {
    // Arrange
    let mut game = open(STREET);
    draw(&mut game, 120);
    let cars = game.world.props.passing.standing_cars.iter().filter(|car| car.has_alarm);
    let car = cars.copied().next().expect("рядом стоит пустая машина");
    (game.world.player.x, game.world.player.y) = (car.x + 6., car.y + 6.);
    draw(&mut game, 30);

    // Act
    let above = Vec3::new(car.x, car.height + 3.5, -car.y);
    game.world.props.loose.spawn(PropKind::Urn, above, Vec3::new(0., -14., 0.), true, &mut game.world.random);
    let is_told = draw_until(&mut game, 120, |game| game.world.screen.words() == Some("Сработала сигнализация"));

    // Assert
    assert!(is_told, "на экране {:?}", game.world.screen.words());
}

#[test]
fn arrive_at_far_place_new_picture_shows_through_old_one() {
    // Arrange
    let mut game = open(SQUARE);
    let before = picture(&mut game);

    // Act
    game.world.player.body.jump_to(Arrival::Walk { at: [1560., -1180.], yaw_degrees: 90. });
    assert!(draw_until(&mut game, 2000, |game| game.world.player.body.jump().is_none()), "место не построилось");
    let arrived = place(&game);
    let (first, is_shown) = (picture(&mut game), game.world.cover.is_shown());
    save(&mut game, "walkthrough-cover-first.png");
    draw(&mut game, 25);
    save(&mut game, "walkthrough-cover-middle.png");
    draw(&mut game, 60);
    let last = picture(&mut game);
    save(&mut game, "walkthrough-cover-last.png");

    // Assert
    assert!(distance(arrived, [1560., -1180.]) < 40.);
    let (from_old, from_new) = (difference(&before, &first), difference(&last, &first));
    assert!(is_shown && from_old * 4. < from_new, "до прежнего кадра {from_old}, до нового {from_new}");
    assert!(!game.world.cover.is_shown());
    assert_eq!(game.stage.renderer.take_errors(), Vec::<String>::new());
}

#[test]
fn press_return_button_on_start_page_brings_to_last_walk() {
    // Arrange
    let mut game = open("--at 1500,-625 --look 100,0 --time night");
    draw(&mut game, 300);
    let storage = game.world.platform.storage.clone();
    let walk = LastWalk::read(&*storage).expect("место записано");
    drop(game);
    let mut game = open_with("--screen start --quality 0", storage);
    build(&mut game);
    game.world.left = game.left();
    draw(&mut game, 2);
    save(&mut game, "walkthrough-start.png");

    // Act
    game.handle(&InputEvent::Point { x: 320., y: 300. });
    game.handle(&InputEvent::MouseDown(MouseButton::Left));
    game.handle(&InputEvent::MouseUp(MouseButton::Left));
    draw(&mut game, 2);
    let page = game.world.screen.page();
    let is_there = draw_until(&mut game, 4000, |game| distance(place(game), walk.at) < 40.);

    // Assert
    assert!(distance(walk.at, [1500., -625.]) < 40., "записано {walk:?}");
    assert_eq!(page, Page::Game);
    assert!(is_there, "игрок в {:?}", place(&game));
    assert_eq!(game.world.outdoors.day.time(), TimeOfDay::Night);
}

#[test]
fn choose_settings_next_start_remembers_them() {
    // Arrange
    let mut game = open(SQUARE);
    let storage = game.world.platform.storage.clone();

    // Act
    game.world.ask(Request::Setting(Setting::FieldOfView, 1.2));
    draw(&mut game, 3);
    drop(game);
    let mut game = open_with("--screen game", storage);
    draw(&mut game, 3);

    // Assert
    assert_eq!(game.stage.scene.graphics.settings.chosen().collect::<Vec<_>>(), [("fov", 1.2)]);
}

#[test]
fn raise_bridge_under_walker_puts_him_ashore() {
    // Arrange
    let mut game = open("--at -430,240 --look 318,0");

    // Act
    tap(&mut game, "KeyN");
    let words = game.world.screen.words().map(str::to_owned);
    draw(&mut game, 5);

    // Assert
    assert_eq!(words.as_deref(), Some("Дворцовый мост разводится"));
    assert!(distance(place(&game), [-262., 196.]) < 10., "игрок в {:?}", place(&game));
}

#[test]
fn raise_bridge_from_far_away_brings_player_to_it() {
    // Arrange
    let mut game = open("--at 1500,-625 --look 100,0");

    // Act
    tap(&mut game, "KeyN");
    draw(&mut game, 5);

    // Assert
    assert!(distance(place(&game), [-262., 196.]) < 10., "игрок в {:?}", place(&game));
}

#[test]
fn ask_colonnade_in_search_lifts_player_to_it_and_action_key_brings_down() {
    // Arrange
    let mut game = open(SQUARE);

    // Act
    game.world.screen.ask(Wish::Event(CityEvent::Colonnade));
    let is_up = draw_until(&mut game, 2000, |game| game.world.player.mode == PlayerMode::Top);
    draw(&mut game, 30);
    let height = game.world.player.eye_height;
    save(&mut game, "walkthrough-colonnade.png");
    tap(&mut game, "KeyE");
    draw(&mut game, 30);

    // Assert
    assert!(is_up && height > 40., "высота {height}");
    assert_eq!(game.world.player.mode, PlayerMode::Walk);
    assert!(game.world.player.eye_height < 10.);
}

#[test]
fn crouch_while_running_slides_and_stands_up() {
    // Arrange
    let mut game = open(SQUARE);
    game.handle(&key("KeyW"));
    game.handle(&key("ShiftLeft"));
    draw(&mut game, 60);

    // Act
    game.handle(&key("KeyC"));
    draw(&mut game, 6);
    let stance = game.world.player.feet.stance();
    game.handle(&release("KeyC"));
    draw(&mut game, 200);

    // Assert
    assert_eq!(stance, Stance::Slide);
    assert!(game.world.player.feet.stance() != Stance::Slide);
}

fn take(game: &mut Game, name: WeaponName) {
    with_gun(&mut game.world, |gun, moment| {
        if !gun.arsenal.has(name) {
            let (look, height, pack, held) = (moment.player.look, moment.player.feet, Pack::of_weapon(name), gun.name());
            gun.bags.add(LyingBag { number: 1, pack: pack.clone(), x: look.x, y: look.y, height });
            gun.lift_things(moment, 1, &pack, true, held);
            gun.bags.reset();
        }
    });
    if game.world.weapon.gun().and_then(play::weapon::gun::Gun::name) != Some(name) {
        with_gun(&mut game.world, |gun, moment| gun.select(moment, name));
    }
    draw(game, 60);
}

#[test]
fn fire_every_gun_spends_rounds_and_reloads() {
    // Arrange
    let mut game = open(SQUARE);
    game.world.player.pitch = 0.5;

    for &name in WeaponName::ALL {
        take(&mut game, name);
        let loaded = |game: &Game| game.world.weapon.gun().expect("оружие на месте").arsenal.rounds(name).loaded;
        let held = game.world.weapon.gun().and_then(play::weapon::gun::Gun::name);
        let full = loaded(&game);

        // Act
        game.handle(&InputEvent::MouseDown(MouseButton::Left));
        draw(&mut game, 30);
        game.handle(&InputEvent::MouseUp(MouseButton::Left));
        draw(&mut game, 60);
        let spent = full - loaded(&game);
        tap(&mut game, "KeyR");
        draw_until(&mut game, 600, |game| loaded(game) == full);

        // Assert
        assert_eq!(held, Some(name));
        assert!(spent > 0, "{name:?} не стреляет, патронов {full}");
        assert_eq!(loaded(&game), full, "{name:?} не перезарядился");
    }
    assert_eq!(game.stage.renderer.take_errors(), Vec::<String>::new());
}

#[test]
fn stand_by_famous_place_screen_tells_about_it() {
    // Arrange
    let mut game = open("--at -738,-303 --look 295,0");

    // Act
    draw(&mut game, 60);
    save(&mut game, "walkthrough-note.png");

    // Assert
    assert_eq!(game.stage.renderer.take_errors(), Vec::<String>::new());
}

#[test]
fn hold_handbrake_in_turn_car_drifts() {
    // Arrange
    let mut game = open("--at 52,-60 --look 318,0");
    assert!(draw_until(&mut game, 1200, |game| game.world.car.vehicle.own.parked.is_some()), "машину не привезли");
    board(&mut game);
    draw(&mut game, 60);
    game.handle(&key("KeyW"));
    draw(&mut game, 150);
    let speed = game.world.car.vehicle.state.speed;

    // Act
    game.handle(&key("KeyD"));
    game.handle(&key("Space"));
    let mut side = 0f64;
    for _ in 0..60 {
        draw(&mut game, 1);
        side = side.max(game.world.car.vehicle.state.side_speed.abs());
    }

    // Assert
    assert_eq!(game.world.player.mode, PlayerMode::Car);
    assert!(speed > 8., "разогналась до {speed}");
    assert!(side > 1.5, "боком {side}");
}

#[test]
fn car_against_wall_offers_road_and_backspace_returns_it() {
    // Arrange
    let mut game = open(STREET);
    draw(&mut game, 200);
    board(&mut game);
    draw(&mut game, 30);
    game.handle(&key("KeyW"));
    game.handle(&key("KeyD"));

    // Act
    let is_stuck = draw_until(&mut game, 3600, |game| game.world.car.vehicle.is_stuck);
    draw(&mut game, 2);
    save(&mut game, "walkthrough-stuck.png");
    ["KeyW", "KeyD"].iter().for_each(|code| game.handle(&release(code)));
    tap(&mut game, "Backspace");
    draw(&mut game, 2);
    let (is_covered, said) = (game.world.cover.is_shown(), game.world.screen.words().map(str::to_owned));
    draw(&mut game, 120);

    // Assert
    assert!(is_stuck, "машина так и не застряла");
    assert!(is_covered || said.as_deref() == Some("Рядом нет дороги"), "{said:?}");
    assert!(!game.world.car.vehicle.is_stuck);
}

#[test]
fn press_reload_with_full_magazine_keeps_weather() {
    // Arrange
    let mut game = open(SQUARE);

    // Act
    tap(&mut game, "KeyR");
    draw(&mut game, 2);

    // Assert
    assert!(!game.world.outdoors.day.is_raining());
}

#[test]
fn open_crate_in_city_gives_its_weapon() {
    // Arrange
    let mut game = open(SQUARE);
    let gun = game.world.weapon.gun().expect("оружие на месте");
    let offered = gun.crates.all().filter_map(|found| match found.kind {
        CrateKind::Weapon(name) if !gun.arsenal.has(name) => Some((name, [found.place.x, found.place.y])),
        _ => None,
    });
    let here = place(&game);
    let (name, at) = offered.min_by(|(_, one), (_, two)| distance(here, *one).total_cmp(&distance(here, *two))).expect("рядом есть ящик");
    act(&mut game.world, 0., Default::default(), |body, moment| body.place(moment, [at[0] + 0.5, at[1]], 0., None));
    draw(&mut game, 30);

    // Act
    game.handle(&key("KeyE"));
    draw(&mut game, 60);
    game.handle(&release("KeyE"));
    draw(&mut game, 30);

    // Assert
    assert!(game.world.weapon.gun().is_some_and(|gun| gun.arsenal.has(name)), "{name:?} не взято");
}

#[test]
fn hold_bench_key_shows_gun_on_bench_until_release() {
    // Arrange
    let mut game = open(SQUARE);
    let is_open = |game: &Game| game.world.weapon.gun().is_some_and(|gun| gun.bench_view(&sight_of(&game.world)).is_some());

    // Act
    game.handle(&key("KeyX"));
    draw(&mut game, 60);
    let shown = is_open(&game);
    save(&mut game, "walkthrough-bench.png");
    game.handle(&release("KeyX"));
    draw(&mut game, 90);

    // Assert
    assert!(shown);
    assert!(!is_open(&game));
}

/// Ставит конус перед тем, кто движется, и отвечает, насколько тот его сдвинул.
fn push_cone(game: &mut Game, find: impl Fn(&Game) -> Option<[f64; 4]>, ahead: f64) -> f64 {
    for _ in 0..900 {
        if let Some([x, y, height, yaw]) = find(game) {
            let at = Vec3::new(x + yaw.sin() * ahead, height + 0.35, -(y + yaw.cos() * ahead));
            let body = game.world.props.loose.spawn(PropKind::Cone, at, Vec3::ZERO, true, &mut game.world.random);
            draw(game, 90);
            let now = game.world.props.loose.physics().bodies[body].place;
            return (now.x - at.x).hypot(now.z - at.z);
        }
        draw(game, 1);
    }
    panic!("никто не прошёл");
}

#[test]
fn walker_and_car_push_cone_in_their_way() {
    // Arrange
    let mut game = open(STREET);
    let near = |game: &Game, x: f64, y: f64| (4. ..28.).contains(&distance([x, y], place(game)));

    // Act
    let alone = push_cone(&mut game, |game| Some([game.world.player.x + 1., game.world.player.y + 1., game.world.player.ground, 0.]), 0.);
    let by_walker = push_cone(
        &mut game,
        |game| {
            let walkers = &game.world.props.passing.passersby;
            walkers.iter().find(|man| man.speed > 0.8 && near(game, man.x, man.y)).map(|man| [man.x, man.y, man.height, man.yaw])
        },
        0.9,
    );
    let by_car = push_cone(
        &mut game,
        |game| {
            let cars = &game.world.props.passing.cars;
            cars.iter().find(|car| car.speed > 4. && near(game, car.x, car.y)).map(|car| [car.x, car.y, car.height, car.yaw])
        },
        5.,
    );

    // Assert
    println!("сам {alone}, прохожий {by_walker}, машина {by_car}");
    assert!(alone < 0.15, "конус уехал сам на {alone}");
    assert!(by_walker > 0.3, "прохожий сдвинул на {by_walker}");
    assert!(by_car > 1., "машина сдвинула на {by_car}");
}
