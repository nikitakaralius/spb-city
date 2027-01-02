//! Бой на местном сервере против его ботов: от самолёта до конца и обратно в город.

mod common;

use app::game::Game;
use app::input::InputEvent;
use common::server::Server;
use common::{join, key, live, load, release, save};
use play::battle::story::Screen;
use play::net::protocol::Phase;

const SIZE: (u32, u32) = (1280, 720);
const PLACE: &str = "--battle --screen game --seed 1 --quality 2";
/// Во столько раз круг сжимается быстрее настоящего.
const PACE: f64 = 4.;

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

    // Act: параплан и земля
    press(&mut game, "Space");
    live(&mut [&mut game], 3., |_| {});
    save(&mut game, "battle-4-glider.png");
    let is_down = wait(&mut game, 90., |game| screen(game) == Some(Screen::Fight));
    println!("на земле {is_down}, {:?}, {:?}", game.world.player.mode, phase(&game));
    live(&mut [&mut game], 1., |_| {});
    save(&mut game, "battle-5-ground.png");

    // Act: бежит в круге, пока бой не кончится для него
    let mut seconds = 0;
    let mut has_zone_picture = false;
    let is_done = wait(&mut game, 150., |game| {
        run_inside(game);
        seconds += 1;
        if seconds == 100 {
            save(game, "battle-6-run.png");
        }
        if seconds % 100 == 0 {
            let fight = game.world.battle.fight.as_ref().unwrap();
            println!("{} {:?} осталось {:?} здоровье {}", seconds / 20, screen(game), fight.round.data().map(|data| data.left), game.world.player.health.life.value);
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

    // Assert
    assert!(is_down && is_done);
    assert!(result.is_some_and(|result| result.place >= 1), "{result:?}");
}
