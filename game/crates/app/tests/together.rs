//! Две игры на одном местном сервере: видят друг друга, стреляют, один погибает и возвращается.

mod common;

use app::game::Game;
use app::input::{InputEvent, MouseButton};
use common::server::Server;
use common::{join, key, live, load, release, save};
use play::net::protocol::Mode;

const SIZE: (u32, u32) = (1280, 720);
const PLACE: &str = "--screen game --seed 1 --time 14:00 --weather clear --quality 2";

fn peers(game: &Game) -> Vec<(String, [f64; 2], Mode, u8)> {
    let session = game.world.net.session.as_ref().expect("игра подключилась");
    session.around().iter().map(|peer| (peer.name.clone(), [peer.place.x, peer.place.y], peer.place.mode, peer.walking.health)).collect()
}

fn aim_at(game: &mut Game, [x, y, height]: [f64; 3]) {
    let player = &mut game.world.player;
    let (dx, dy) = (x - player.x, y - player.y);
    player.yaw = dx.atan2(dy);
    player.pitch = (height - player.camera_height).atan2(dx.hypot(dy));
}

#[test]
fn two_games_see_each_other_shoot_and_victim_returns() {
    // Arrange
    let server = Server::start(1.);
    let mut ann = join(&format!("{PLACE} --at 52,-60 --look 318,0"), "Аня", &server.address(), SIZE);
    let mut boris = join(&format!("{PLACE} --at 45,-52 --look 138,0"), "Борис", &server.address(), SIZE);
    for game in [&mut ann, &mut boris] {
        load(game);
        game.handle(&InputEvent::Captured(true));
    }

    // Act: встретились
    live(&mut [&mut ann, &mut boris], 3., |_| {});
    let met = [peers(&ann), peers(&boris)];
    save(&mut ann, "net-met-ann.png");
    save(&mut boris, "net-met-boris.png");

    // Act: погоду меняет один, а видят оба
    boris.world.outdoors.set_time(render::time_of_day::TimeOfDay::Dusk);
    live(&mut [&mut ann, &mut boris], 2., |_| {});
    let daytime = ann.world.outdoors.day.time();

    // Act: стреляет, пока не убьёт
    let (mut is_killed, mut wounded) = (false, 100.);
    for _ in 0..40 {
        let (x, y, eyes) = (boris.world.player.x, boris.world.player.y, boris.world.player.eye_height);
        aim_at(&mut ann, [x, y, eyes - 0.5]);
        ann.handle(&InputEvent::MouseDown(MouseButton::Left));
        live(&mut [&mut ann, &mut boris], 0.1, |_| {});
        ann.handle(&InputEvent::MouseUp(MouseButton::Left));
        live(&mut [&mut ann, &mut boris], 0.3, |_| {});
        let life = &boris.world.player.health.life;
        if life.is_dead() {
            is_killed = true;
            break;
        }
        wounded = f64::min(wounded, life.value);
        if ann.world.weapon.gun().is_some_and(|gun| gun.name().is_some_and(|name| gun.arsenal.rounds(name).loaded == 0)) {
            ann.handle(&key("KeyR"));
            ann.handle(&release("KeyR"));
            live(&mut [&mut ann, &mut boris], 2.5, |_| {});
        }
    }
    live(&mut [&mut ann, &mut boris], 1., |_| {});
    save(&mut ann, "net-killed-ann.png");
    save(&mut boris, "net-killed-boris.png");
    let kills = ann.world.net.session.as_ref().map(|session| session.fight.kills);
    let mut back = None;
    live(&mut [&mut ann, &mut boris], 12., |games| {
        if back.is_none() && games[1].world.player.health.life.has_control() {
            back = Some(games[1].world.player.health.life.value);
        }
    });
    save(&mut boris, "net-back-boris.png");

    // Assert
    println!("встретились {met:?}, ранен до {wounded}, убито {kills:?}, вернулся {back:?}");
    assert_eq!(met.each_ref().map(|peers| peers.len()), [1, 1]);
    assert_eq!((met[0][0].0.as_str(), met[1][0].0.as_str()), ("Борис", "Аня"));
    let far = |one: [f64; 2], two: [f64; 2]| (one[0] - two[0]).hypot(one[1] - two[1]);
    assert!(far(met[0][0].1, [45., -52.]) < 1.5, "{met:?}");
    assert_eq!(daytime, render::time_of_day::TimeOfDay::Dusk);
    assert!(is_killed, "Борис жив: {wounded}");
    assert_eq!(kills, Some(1));
    assert_eq!(back, Some(100.));
    assert_eq!(peers(&ann)[0].3, 100);
}
