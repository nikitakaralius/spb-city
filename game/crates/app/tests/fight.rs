//! Оружие, люди и полиция в настоящем городе, без окна.

use app::game::Game;
use app::input::{InputEvent, MouseButton};
use app::launch::Command;
use app::native::hidden_game;
use app::parts::field::{Field, fork};
use app::parts::weapon::sight_of;
use play::people::Man;
use play::police::wanted::Crime;
use std::time::{Duration, Instant};
use world::physics::standing::CarId;

const SIZE: (u32, u32) = (320, 180);
const FRAME: f64 = 1. / 60.;
/// Открытая площадь: Дворцовая.
const SQUARE: &str = "--at 52,-60 --look 318,0";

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
    game.handle(&InputEvent::Captured(true));
    draw(&mut game, 60);
    game
}

fn draw(game: &mut Game, frames: u32) {
    for _ in 0..frames {
        let now = game.world.moment.now + FRAME * 1000.;
        game.step(now, FRAME);
        game.stage.renderer.read_frame();
    }
}

fn tap(game: &mut Game, code: &str) {
    game.handle(&InputEvent::KeyDown { code: code.into(), is_repeat: false });
    game.handle(&InputEvent::KeyUp { code: code.into() });
}

fn shoot(game: &mut Game) {
    game.handle(&InputEvent::MouseDown(MouseButton::Left));
    draw(game, 1);
    game.handle(&InputEvent::MouseUp(MouseButton::Left));
    draw(game, 20);
}

fn rounds(game: &Game) -> u32 {
    let gun = game.world.weapon.gun().expect("оружие на месте");
    gun.arsenal.rounds(gun.name().expect("оружие в руках")).loaded
}

fn aim_at(game: &mut Game, [x, y, height]: [f64; 3]) {
    let player = &mut game.world.player;
    let (dx, dy) = (x - player.x, y - player.y);
    player.yaw = dx.atan2(dy);
    player.pitch = (height - player.camera_height).atan2(dx.hypot(dy));
}

/// Ближайший прохожий на виду: кто и где.
fn nearest(game: &Game) -> Option<(Man, [f64; 3])> {
    let (player, around) = (&game.world.player, &game.world.people.around);
    let people = around.crowd.iter().filter_map(|&id| Some((id, around.folk.get(id)?)));
    let near = people.filter(|(id, man)| man.is_placed() && around.town.fallen(Man::Walker(*id)).is_none());
    let distance = |x: f64, y: f64| (x - player.x).hypot(y - player.y);
    let (id, man) = near.min_by(|(_, one), (_, two)| distance(one.x, one.y).total_cmp(&distance(two.x, two.y)))?;
    Some((Man::Walker(id), [man.x, man.y, man.z]))
}

fn level(game: &Game) -> usize {
    game.world.police.level()
}

#[test]
fn shoot_and_reload_on_square_spend_and_return_rounds() {
    // Arrange
    let mut game = open(SQUARE);
    let full = rounds(&game);

    // Act
    game.world.player.pitch = -0.4;
    let dust = game.world.props.particles.cloud.count();
    shoot(&mut game);
    let crumbs = game.world.props.particles.cloud.count();
    shoot(&mut game);
    let spent = rounds(&game);
    tap(&mut game, "KeyR");
    draw(&mut game, 200);

    // Assert
    assert_eq!((full - spent, rounds(&game)), (2, full));
    assert!(crumbs > dust, "пуля не выбила крошку");
    assert_eq!(level(&game), 0);
    assert_eq!(game.stage.renderer.take_errors(), Vec::<String>::new());
}

#[test]
fn aim_slows_walk_and_narrows_view() {
    // Arrange
    let mut game = open(SQUARE);
    let wide = sight_of(&game.world).zoom();

    // Act
    game.handle(&InputEvent::MouseDown(MouseButton::Right));
    draw(&mut game, 60);
    let aimed = sight_of(&game.world).zoom();
    let is_sight_only = game.world.weapon.gun().is_some_and(|gun| gun.hud.crosshair.opacity == 0.);
    game.handle(&InputEvent::MouseUp(MouseButton::Right));
    draw(&mut game, 60);

    // Assert
    assert!(aimed > wide * 1.05, "приближение было {wide}, стало {aimed}");
    assert!(is_sight_only);
    assert!((sight_of(&game.world).zoom() - wide).abs() < 0.01);
}

#[test]
fn shoot_walker_falls_and_police_comes_after_player() {
    // Arrange
    let mut game = open("--at 320,-260 --look 120,0");
    draw(&mut game, 300);

    // Act
    let mut victim = None;
    for _ in 0..30 {
        let Some((man, [x, y, height])) = nearest(&game) else { break };
        aim_at(&mut game, [x, y, height + 1.1]);
        shoot(&mut game);
        if game.world.people.around.town.fallen(man).is_some() {
            victim = Some(man);
            break;
        }
        if rounds(&game) == 0 {
            tap(&mut game, "KeyR");
            draw(&mut game, 200);
        }
    }
    let wanted = level(&game);
    let mut most = 0;
    for _ in 0..40 {
        draw(&mut game, 60);
        most = most.max(game.world.police.police.as_ref().map_or(0, |police| police.patrol.alive().count()));
    }

    // Assert
    assert!(victim.is_some(), "никто не упал");
    assert!(wanted >= 1, "звёзд нет");
    assert!(most >= 1, "полиция не пришла");
    assert_eq!(game.stage.renderer.take_errors(), Vec::<String>::new());
}

fn accuse(game: &mut Game, times: usize) {
    let mut random = fork(&mut game.world.random);
    Field::new(&mut game.world).with_police(&mut random, |police, beat| (0..times).for_each(|_| police.accuse(beat, Crime::Police)));
}

#[test]
fn drive_wanted_player_is_chased_by_police_cars() {
    // Arrange
    let mut game = open("--at 201.375,-311.5 --look 258,0 --time 14:00 --weather clear");
    draw(&mut game, 200);
    let parked = game.world.car.vehicle.own.parked.and_then(|id| game.world.streets.standing.get(id)).copied().expect("машину привезли");
    (game.world.player.x, game.world.player.y) = (parked.x, parked.y);
    tap(&mut game, "KeyF");
    draw(&mut game, 30);
    accuse(&mut game, 3);

    // Act
    let mut starts: Vec<(CarId, f64, f64)> = Vec::new();
    let mut driven = 0f64;
    for _ in 0..3600 {
        if driven > 30. {
            break;
        }
        draw(&mut game, 1);
        let unit = game.world.police.police.as_ref().and_then(|police| police.chase.units().first());
        let Some((id, car)) = unit.and_then(|unit| Some((unit.car, game.world.streets.standing.get(unit.car)?))) else { continue };
        if !starts.iter().any(|&(known, ..)| known == id) {
            starts.push((id, car.x, car.y));
        }
        let start = starts.iter().find(|&&(known, ..)| known == id);
        driven = start.map_or(driven, |&(_, x, y)| driven.max((car.x - x).hypot(car.y - y)));
    }

    // Assert
    assert!(driven > 30., "полицейская машина проехала {driven}");
    assert_eq!(game.stage.renderer.take_errors(), Vec::<String>::new());
}

#[test]
fn stand_still_under_police_fire_player_dies_and_comes_back() {
    // Arrange
    let mut game = open("--at 320,-260 --look 120,0");
    draw(&mut game, 120);
    accuse(&mut game, 3);

    // Act
    let (mut died, mut is_back) = (false, false);
    for _ in 0..240 {
        draw(&mut game, 30);
        let dead = game.world.player.health.life.dead_time() > 0.;
        is_back |= died && !dead;
        died |= dead;
        if is_back {
            break;
        }
    }

    // Assert
    assert!(died, "полиция не убила");
    assert!(is_back, "игрок не ожил");
    assert_eq!(level(&game), 0);
}

#[test]
fn fire_grapple_at_facade_pulls_player_to_it() {
    // Arrange
    let mut game = open("--at 320,-260 --look 120,35");
    let (x, y, height) = (game.world.player.x, game.world.player.y, game.world.player.eye_height);

    // Act
    tap(&mut game, "KeyQ");
    draw(&mut game, 5);
    let is_hooked = game.world.player.feet.grapple().anchor().is_some();
    game.handle(&InputEvent::KeyDown { code: "KeyW".into(), is_repeat: false });
    draw(&mut game, 40);

    // Assert
    let player = &game.world.player;
    assert!(is_hooked, "крюк не зацепился");
    assert!(player.eye_height > height + 2., "высота была {height}, стала {}", player.eye_height);
    assert!((player.x - x).hypot(player.y - y) > 2.);
}
