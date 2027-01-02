//! Бой на местном сервере против его ботов: от самолёта до конца и обратно в город.

mod common;

use app::game::Game;
use app::input::{InputEvent, MouseButton};
use app::screen::command::Command;
use common::server::Server;
use common::{draw, join, key, live, load, release, save};
use play::battle::story::{Action, Screen};
use play::net::peers::Peer;
use play::net::protocol::{Mode, Phase};
use play::weapon::crates::{Crate, CrateKind, distance_to};
use world::player::Arrival;

const SIZE: (u32, u32) = (1280, 720);
const PLACE: &str = "--battle --screen game --seed 1 --quality 2";
/// Во столько раз круг сжимается быстрее настоящего.
const PACE: f64 = 2.5;

fn screen(game: &Game) -> Option<Screen> {
    game.world.battle.fight.as_ref().and_then(|fight| fight.story.screen())
}

fn phase(game: &Game) -> Option<Phase> {
    game.world.battle.fight.as_ref().and_then(|fight| fight.round.phase())
}

fn press(game: &mut Game, code: &str) {
    game.handle(&key(code));
    game.handle(&release(code));
}

fn point(game: &mut Game, [x, y]: [f64; 2]) {
    game.handle(&InputEvent::Point { x, y });
    live(&mut [game], 0.1, |_| {});
}

/// Идёт по часам, пока не наступит `is_ready`.
fn wait(game: &mut Game, longest: f64, mut is_ready: impl FnMut(&mut Game) -> bool) -> bool {
    let started = std::time::Instant::now();
    while started.elapsed().as_secs_f64() < longest {
        if is_ready(game) {
            return true;
        }
        live(&mut [game], 0.05, |_| {});
    }
    false
}

/// Держит путь к середине круга.
fn run_inside(game: &mut Game) {
    let now = game.world.net.time(game.world.moment.now);
    let Some(circle) = game.world.battle.fight.as_ref().and_then(|fight| fight.round.circle(now)) else { return };
    let player = &mut game.world.player;
    let (dx, dy) = (circle.x - player.x, circle.y - player.y);
    player.yaw = dx.atan2(dy);
    let is_far = dx.hypot(dy) > circle.radius * 0.5;
    game.handle(&if is_far { key("KeyW") } else { release("KeyW") });
}

#[test]
fn battle_against_bots_goes_from_plane_to_end() {
    // Arrange
    let server = Server::start(PACE);
    let mut game = join(PLACE, "Аня", &server.address(), SIZE);
    load(&mut game);
    game.handle(&InputEvent::Captured(true));

    // Act: сбор, все готовы
    assert!(wait(&mut game, 20., |game| screen(game) == Some(Screen::Gathering)), "{:?}", screen(&game));
    live(&mut [&mut game], 3., |_| {});
    save(&mut game, "battle-1-gathering.png");
    press(&mut game, "Enter");

    // Act: самолёт
    assert!(wait(&mut game, 30., |game| screen(game) == Some(Screen::Plane)), "{:?}", screen(&game));
    live(&mut [&mut game], 2., |_| {});
    save(&mut game, "battle-2-plane.png");
    live(&mut [&mut game], 4., |_| {});
    press(&mut game, "Space");
    assert!(wait(&mut game, 3., |game| screen(game) == Some(Screen::Air)), "{:?}", screen(&game));
    live(&mut [&mut game], 1., |_| {});
    save(&mut game, "battle-3-leap.png");

    // Act: параплан и земля. Раскрытый высоко, он унёс бы далеко за круг
    wait(&mut game, 20., |game| game.world.player.body.glide.flight().is_none_or(|flight| flight.above < 130.));
    press(&mut game, "Space");
    live(&mut [&mut game], 3., |_| {});
    save(&mut game, "battle-4-glider.png");
    let is_down = wait(&mut game, 90., |game| screen(game) == Some(Screen::Fight));
    println!("на земле {is_down}, {:?}, {:?}, погиб: {}", game.world.player.mode, phase(&game), game.world.player.health.life.cause);
    live(&mut [&mut game], 1., |_| {});
    save(&mut game, "battle-5-ground.png");

    // Act: бежит в круге, пока бой не кончится для него
    let mut seconds = 0;
    let mut has_zone_picture = false;
    let is_done = wait(&mut game, 200., |game| {
        run_inside(game);
        seconds += 1;
        if seconds == 100 {
            save(game, "battle-6-run.png");
        }
        if seconds % 100 == 0 {
            let fight = game.world.battle.fight.as_ref().unwrap();
            println!(
                "{} {:?} осталось {:?} здоровье {}",
                seconds / 20,
                screen(game),
                fight.round.data().map(|data| data.left),
                game.world.player.health.life.value
            );
        }
        if !has_zone_picture && game.world.battle.view.is_cold {
            has_zone_picture = true;
            save(game, "battle-7-cold.png");
        }
        matches!(screen(game), Some(Screen::Defeat | Screen::Victory | Screen::Over))
    });
    live(&mut [&mut game], 1.5, |_| {});
    save(&mut game, "battle-8-result.png");
    let result = game.world.battle.fight.as_ref().and_then(|fight| fight.round.result());
    println!("{is_done} {:?} {result:?}", screen(&game));

    // Act: смотрит за другими до конца боя и идёт в следующий. Если дожила до конца, смотреть уже не за кем
    let is_last = screen(&game) != Some(Screen::Defeat);
    press(&mut game, "Space");
    let is_watching = is_last || wait(&mut game, 5., |game| screen(game) == Some(Screen::Watch));
    live(&mut [&mut game], 2., |_| {});
    save(&mut game, "battle-9-watch.png");
    let is_over = wait(&mut game, 120., |game| phase(game) == Some(Phase::Over));
    save(&mut game, "battle-10-over.png");
    press(&mut game, "Enter");
    let is_back = wait(&mut game, 20., |game| screen(game) == Some(Screen::Gathering) && game.world.player.health.life.value == 100.);

    // Assert
    assert!(is_down && is_done && is_watching && is_over && is_back, "{is_down} {is_done} {is_watching} {is_over} {is_back}");
    assert!(result.is_some_and(|result| result.place >= 1), "{result:?}");
}

/// Ближайший ящик, который подходит под `fits`.
fn crate_near(game: &Game, fits: impl Fn(&Crate) -> bool) -> Option<[f64; 2]> {
    let (gun, player) = (game.world.weapon.gun()?, &game.world.player);
    let here = [player.x, player.y];
    let found = gun.crates.all().filter(|found| found.stock.as_ref().is_some_and(|stock| !stock.pack.is_empty()) && fits(found));
    let nearest = found.min_by(|one, two| distance_to(here, &one.place).total_cmp(&distance_to(here, &two.place)))?;
    Some([nearest.place.x, nearest.place.y])
}

/// Забирает всё из ящика: стоит у него и держит E.
fn empty_crate(game: &mut Game, [x, y]: [f64; 2]) {
    game.world.player.body.jump_to(Arrival::Walk { at: [x + 0.3, y], yaw_degrees: 0. });
    live(&mut [game], 1., |_| {});
    game.handle(&key("KeyE"));
    live(&mut [game], 0.9, |_| {});
    game.handle(&release("KeyE"));
    live(&mut [game], 0.4, |_| {});
}

fn is_armed(game: &Game) -> bool {
    game.world.weapon.gun().is_some_and(|gun| gun.name().is_some())
}

/// Обходит ящики, пока не найдёт нужное. До ящика у самой стены можно не дотянуться, второй раз к нему не идут.
fn loot(game: &mut Game, fits: impl Fn(&Crate) -> bool, is_enough: impl Fn(&Game) -> bool) {
    let mut tried: Vec<[f64; 2]> = vec![];
    while !is_enough(game) && tried.len() < 12 {
        match crate_near(game, |found| fits(found) && !tried.contains(&[found.place.x, found.place.y])) {
            Some(at) => {
                empty_crate(game, at);
                tried.push(at);
            }
            None => return,
        }
    }
}

/// Ближайший живой соперник.
fn rival(game: &Game) -> Option<[f64; 3]> {
    let player = &game.world.player;
    let away = |peer: &Peer| (peer.place.x - player.x).hypot(peer.place.y - player.y);
    let alive = game.world.net.session.as_ref()?.around().iter().filter(|peer| peer.walking.health > 0 && peer.place.mode == Mode::Walk);
    let Peer { place, .. } = alive.min_by(|one, two| away(one).total_cmp(&away(two)))?;
    Some([place.x, place.y, place.height])
}

/// Раненый уходит к ящику с аптечкой и лечится там.
fn recover(game: &mut Game) {
    if game.world.battle.view.healing.kits == 0 {
        match crate_near(game, |found| found.kind == CrateKind::Medkit) {
            Some(at) => empty_crate(game, at),
            None => return,
        }
    }
    press(game, "Digit4");
    wait(game, 6., |game| game.world.battle.view.healing.progress.is_none());
}

/// Сколько бойцов осталось и скольких выбил игрок.
fn score(game: &Game) -> (u8, u8) {
    let left = game.world.battle.fight.as_ref().and_then(|fight| fight.round.data()).map_or(0, |data| data.left);
    (left, game.world.net.session.as_ref().map_or(0, |session| session.fight.kills as u8))
}

/// Держится внутри круга подальше от всех.
fn hide(game: &mut Game) {
    let now = game.world.net.time(game.world.moment.now);
    let Some(circle) = game.world.battle.fight.as_ref().and_then(|fight| fight.round.circle(now)) else { return };
    let peers = game.world.net.session.as_ref().map_or_else(Vec::new, |session| session.around().to_vec());
    let room = |[x, y]: [f64; 2]| {
        peers
            .iter()
            .filter(|peer| peer.walking.health > 0)
            .map(|peer| (peer.place.x - x).hypot(peer.place.y - y))
            .fold(f64::INFINITY, f64::min)
    };
    let here = [game.world.player.x, game.world.player.y];
    if room(here) > 50. && circle.away(here) < circle.radius * 0.8 {
        live(&mut [game], 0.3, |_| {});
        return;
    }
    let around = (0..16).map(|turn| f64::from(turn) * std::f64::consts::FRAC_PI_8);
    let spots = around.map(|turn| [circle.x + turn.sin() * circle.radius * 0.7, circle.y + turn.cos() * circle.radius * 0.7]);
    if let Some(at) = spots.max_by(|one, two| room(*one).total_cmp(&room(*two))) {
        game.world.player.body.jump_to(Arrival::Walk { at, yaw_degrees: 0. });
        live(&mut [game], 0.5, |_| {});
    }
}

fn hunt(game: &mut Game) {
    if game.world.player.health.life.value < 75. {
        recover(game);
    }
    let Some([x, y, height]) = rival(game) else { return run_inside(game) };
    let player = &mut game.world.player;
    if (x - player.x).hypot(y - player.y) > 9. {
        player.body.jump_to(Arrival::Walk { at: [x + 3., y], yaw_degrees: 270. });
    }
    (player.yaw, player.pitch) =
        ((x - player.x).atan2(y - player.y), (height + 1.5 - player.camera_height).atan2((x - player.x).hypot(y - player.y)));
    game.handle(&InputEvent::MouseDown(MouseButton::Left));
    live(&mut [game], 0.1, |_| {});
    game.handle(&InputEvent::MouseUp(MouseButton::Left));
    let is_empty = game.world.weapon.gun().is_some_and(|gun| gun.name().is_some_and(|name| gun.arsenal.rounds(name).loaded == 0));
    if is_empty {
        press(game, "KeyR");
    }
}

#[test]
fn armed_player_rides_heals_fights_and_returns_to_city() {
    // Arrange
    let server = Server::start(2.);
    let mut game = join(PLACE, "Аня", &server.address(), SIZE);
    load(&mut game);
    game.handle(&InputEvent::Captured(true));
    assert!(wait(&mut game, 20., |game| screen(game) == Some(Screen::Gathering)), "{:?}", screen(&game));
    live(&mut [&mut game], 3., |_| {});

    // Act: вниз и к оружию
    press(&mut game, "Enter");
    assert!(wait(&mut game, 30., |game| screen(game) == Some(Screen::Plane)), "{:?}", screen(&game));
    live(&mut [&mut game], 5., |_| {});
    press(&mut game, "Space");
    assert!(wait(&mut game, 90., |game| screen(game) == Some(Screen::Fight)), "{:?}", screen(&game));
    live(&mut [&mut game], 1., |_| {});
    loot(&mut game, |found| matches!(found.kind, CrateKind::Weapon(_)), is_armed);
    let has_gun = is_armed(&game);
    loot(&mut game, |found| found.kind == CrateKind::Medkit, |game| game.world.battle.view.healing.kits > 2);
    let kits = game.world.battle.view.healing.kits;
    save(&mut game, "battle-armed.png");
    println!("оружие {has_gun}, аптечек {kits}");

    // Act: самокат
    let (body, fight) = (game.world.player.as_body(), game.world.battle.fight.as_ref().unwrap());
    let spots = fight.scooters.on_map(&body, 1., 400.);
    let scooter =
        spots.into_iter().min_by(|one, two| (one[0] - body.x).hypot(one[1] - body.y).total_cmp(&(two[0] - body.x).hypot(two[1] - body.y)));
    if let Some([x, y]) = scooter {
        game.world.player.body.jump_to(Arrival::Walk { at: [x + 0.6, y], yaw_degrees: 0. });
    }
    live(&mut [&mut game], 1., |_| {});
    press(&mut game, "KeyF");
    game.handle(&key("KeyW"));
    live(&mut [&mut game], 3., |_| {});
    save(&mut game, "battle-scooter.png");
    let charge = game.world.battle.view.charge;
    game.handle(&release("KeyW"));
    press(&mut game, "KeyF");
    live(&mut [&mut game], 0.5, |_| {});
    let is_off = game.world.battle.view.charge.is_none();

    // Act: бьётся до конца
    let mut least = 100.;
    let is_done = wait(&mut game, 300., |game| {
        let (left, kills) = score(game);
        if kills >= 3 && left > 3 {
            hide(game)
        } else {
            hunt(game)
        }
        least = f64::min(least, game.world.player.health.life.value);
        matches!(screen(game), Some(Screen::Defeat | Screen::Victory | Screen::Over))
    });
    live(&mut [&mut game], 1.5, |_| {});
    save(&mut game, "battle-victory.png");
    let result = game.world.battle.fight.as_ref().and_then(|fight| fight.round.result());
    println!("{is_done} {result:?}, самое малое здоровье {least}, салют {}", game.world.outdoors.salute_left);

    // Act: в город
    game.world.screen.ask(Command::Fight(Action::Leave));
    live(&mut [&mut game], 5., |_| {});
    save(&mut game, "battle-back-in-city.png");

    // Assert
    assert!(charge.is_some() && is_off, "самокат {charge:?}");
    assert!(has_gun && kits > 0 && is_done, "{has_gun} {kits} {is_done}");
    assert!(result.is_some_and(|result| result.kills > 0), "{result:?}");
    assert!(!game.world.launch.is_battle && game.world.battle.fight.is_none() && game.world.police.police.is_some());
    assert!(game.world.net.is_ready());
}

#[test]
fn battle_button_in_city_starts_battle_and_held_finish_button_ends_it() {
    // Arrange
    let server = Server::start(2.);
    let mut game = join("--screen menu --seed 1 --quality 2 --at 52,-60 --look 318,0", "Аня", &server.address(), SIZE);
    load(&mut game);
    live(&mut [&mut game], 3., |_| {});
    save(&mut game, "cross-1-city-menu.png");

    // Act: из города в бой
    point(&mut game, [955., 520.]);
    game.handle(&InputEvent::MouseDown(MouseButton::Left));
    game.handle(&InputEvent::MouseUp(MouseButton::Left));
    let is_gathering = wait(&mut game, 30., |game| screen(game) == Some(Screen::Gathering));
    live(&mut [&mut game], 2., |_| {});
    save(&mut game, "cross-2-gathering.png");
    press(&mut game, "Enter");
    let is_flying = wait(&mut game, 30., |game| screen(game) == Some(Screen::Plane));
    live(&mut [&mut game], 1., |_| {});
    press(&mut game, "KeyM");
    live(&mut [&mut game], 1., |_| {});
    save(&mut game, "cross-3-map.png");
    press(&mut game, "KeyM");

    // Act: кнопку «Завершить матч» держат
    press(&mut game, "Tab");
    live(&mut [&mut game], 1., |_| {});
    save(&mut game, "cross-4-menu.png");
    point(&mut game, [640., 383.]);
    game.handle(&InputEvent::MouseDown(MouseButton::Left));
    draw(&mut game, 30);
    save(&mut game, "cross-5-held.png");
    let is_early = phase(&game) == Some(Phase::Over);
    let is_over = wait(&mut game, 5., |game| phase(game) == Some(Phase::Over));
    game.handle(&InputEvent::MouseUp(MouseButton::Left));
    live(&mut [&mut game], 1., |_| {});
    save(&mut game, "cross-6-over.png");

    // Assert
    assert!(is_gathering && is_flying && !is_early && is_over, "{is_gathering} {is_flying} {is_early} {is_over}");
}
