//! Две игры в городе на местном сервере: истребитель, катапульта под параплан, чужая машина с пассажиром.

mod common;

use app::game::Game;
use app::input::InputEvent;
use common::server::Server;
use common::{board, join, key, live, load, release, save};
use play::net::protocol::Mode;
use shared::motion::PlayerMode;

const SIZE: (u32, u32) = (1280, 720);
const PLACE: &str = "--screen game --seed 1 --time 14:00 --weather clear --quality 2";

fn press(game: &mut Game, code: &str) {
    game.handle(&key(code));
    game.handle(&release(code));
}

fn seen(game: &Game) -> Option<Mode> {
    game.world.net.session.as_ref().and_then(|session| session.around().first()).map(|peer| peer.place.mode)
}

fn meet(server: &Server) -> (Game, Game) {
    let mut ann = join(&format!("{PLACE} --at 52,-60 --look 318,0"), "Аня", &server.address(), SIZE);
    let mut boris = join(&format!("{PLACE} --at 45,-52 --look 138,0"), "Борис", &server.address(), SIZE);
    for game in [&mut ann, &mut boris] {
        load(game);
        game.handle(&InputEvent::Captured(true));
    }
    live(&mut [&mut ann, &mut boris], 3., |_| {});
    (ann, boris)
}

/// Смотрит на соседа.
fn watch(game: &mut Game) {
    let Some(place) = game.world.net.session.as_ref().and_then(|session| session.around().first()).map(|peer| peer.place) else { return };
    let player = &mut game.world.player;
    let (dx, dy) = (place.x - player.x, place.y - player.y);
    player.yaw = dx.atan2(dy);
    player.pitch = (place.height - player.camera_height).atan2(dx.hypot(dy));
}

#[test]
fn jet_flies_and_pilot_ejects_under_glider_before_neighbour() {
    // Arrange
    let server = Server::start(1.);
    let (mut ann, mut boris) = meet(&server);

    // Act: взлёт
    press(&mut ann, "KeyZ");
    live(&mut [&mut ann, &mut boris], 1.2, |games| watch(games[1]));
    let (is_jet, height, panel) = (ann.world.player.is_jet, ann.world.player.eye_height, ann.world.screen.shown.jet.is_some());
    save(&mut ann, "sky-jet-ann.png");
    save(&mut boris, "sky-jet-boris.png");
    let jet_seen = seen(&boris);
    press(&mut ann, "KeyI");
    live(&mut [&mut ann, &mut boris], 1., |games| watch(games[1]));
    save(&mut ann, "sky-jet-cockpit.png");

    // Act: катапульта
    press(&mut ann, "KeyZ");
    live(&mut [&mut ann, &mut boris], 2.5, |games| watch(games[1]));
    let (mode, glide_seen) = (ann.world.player.mode, seen(&boris));
    save(&mut ann, "sky-glide-ann.png");
    save(&mut boris, "sky-glide-boris.png");

    // Assert
    println!("высота {height}, приборы {panel}, видно {jet_seen:?}, потом {mode:?} {glide_seen:?}");
    assert!(is_jet && height > 100.);
    assert_eq!((jet_seen, mode, glide_seen), (Some(Mode::Jet), PlayerMode::Glide, Some(Mode::Glide)));
}

#[test]
fn passenger_takes_seat_rides_and_leaves() {
    // Arrange
    let server = Server::start(1.);
    let (mut ann, mut boris) = meet(&server);

    // Act: Аня за рулём, Борис рядом
    board(&mut ann);
    live(&mut [&mut ann, &mut boris], 3., |_| {});
    let is_driving = ann.world.player.mode == PlayerMode::Car;
    let car = ann.world.car.vehicle.state.clone();
    (boris.world.player.x, boris.world.player.y) = (car.x + 2.5 * car.heading.cos(), car.y - 2.5 * car.heading.sin());
    live(&mut [&mut ann, &mut boris], 1., |_| {});
    save(&mut boris, "seats-offer-boris.png");
    boris.handle(&key("ShiftLeft"));
    press(&mut boris, "KeyF");
    boris.handle(&release("ShiftLeft"));
    live(&mut [&mut ann, &mut boris], 0.5, |_| {});
    save(&mut boris, "seats-list-boris.png");
    press(&mut boris, "Digit1");
    live(&mut [&mut ann, &mut boris], 2., |_| {});
    let inside = boris.world.car.crew.rows.clone();
    (boris.world.player.yaw, boris.world.player.pitch) = (car.heading, 0.);
    live(&mut [&mut ann, &mut boris], 0.5, |_| {});
    save(&mut boris, "seats-inside-boris.png");

    // Act: поехали, остановились, Борис вышел
    let from = [boris.world.player.x, boris.world.player.y];
    ann.handle(&key("KeyW"));
    // на занятом компьютере за те же секунды проходит меньше кадров, поэтому ждём путь, а не время
    for _ in 0..30 {
        if ann.world.car.vehicle.distance > 8. {
            break;
        }
        live(&mut [&mut ann, &mut boris], 0.5, |_| {});
    }
    save(&mut boris, "seats-ride-boris.png");
    save(&mut ann, "seats-ride-ann.png");
    ann.handle(&release("KeyW"));
    ann.handle(&key("Space"));
    live(&mut [&mut ann, &mut boris], 4., |_| {});
    ann.handle(&release("Space"));
    let ridden = (boris.world.player.x - from[0]).hypot(boris.world.player.y - from[1]);
    press(&mut boris, "KeyF");
    live(&mut [&mut ann, &mut boris], 1.5, |_| {});
    save(&mut boris, "seats-left-boris.png");
    let left = boris.world.car.crew.rows.clone();

    // Assert
    println!("за рулём {is_driving}, в машине {inside:?}, проехали {ridden}, потом {left:?}, {:?}", boris.world.player.mode);
    assert!(is_driving);
    assert_eq!(inside.len(), 2, "{inside:?}");
    assert!(ridden > 5., "{ridden}");
    assert!(left.len() < 2, "{left:?}");
    assert_eq!(boris.world.player.mode, PlayerMode::Walk);
}
