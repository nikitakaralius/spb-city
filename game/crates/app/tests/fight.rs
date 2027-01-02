//! Оружие, люди и полиция в настоящем городе, без окна.

use app::game::Game;
use app::input::{InputEvent, MouseButton};
use app::launch::Command;
use app::native::hidden_game;
use app::parts::weapon::sight_of;
use play::people::Man;
use std::time::{Duration, Instant};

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
