//! Езда в игре целиком, без окна: машину привозят, игрок садится, едет, врезается и выходит. Картинки ложатся в папку для проверок.

mod common;

use common::{board, draw, key, listen, load, open, release, save};
use shared::motion::PlayerMode;

const PLACE: &str = "--seed 1 --at 201.375,-311.5 --look 258,0 --time 14:00 --weather clear --quality 2";

#[test]
fn step_player_boards_delivered_car_drives_and_leaves_it() {
    // Arrange
    let mut game = open("--mute --seed 1 --at 201.375,-311.5 --look 258,0 --time 14:00 --weather clear --quality 2");
    load(&mut game);
    draw(&mut game, 200);
    let parked = game.world.car.vehicle.own.parked.and_then(|id| game.world.streets.standing.get(id)).copied().expect("машину привезли");

    // Act
    game.handle(&key("KeyF"));
    let advice = game.world.car.said.take();
    (game.world.player.x, game.world.player.y) = (parked.x, parked.y);
    game.handle(&key("KeyF"));
    draw(&mut game, 30);
    let boarded = game.world.player.mode;
    save(&mut game, "game-car-inside.png");
    game.handle(&key("KeyL"));
    game.handle(&key("KeyW"));
    draw(&mut game, 150);
    let driven = game.world.car.vehicle.distance;
    save(&mut game, "game-car-outside.png");
    game.handle(&release("KeyW"));
    game.handle(&key("KeyF"));
    draw(&mut game, 30);
    save(&mut game, "game-car-left.png");

    // Assert
    assert!(advice.as_ref().is_some_and(|text| text.starts_with("Машина в ")), "{advice:?}");
    assert_eq!((boarded, game.world.player.mode), (PlayerMode::Car, PlayerMode::Walk));
    assert!(driven > 8., "проехал {driven}");
    assert_eq!(game.stage.renderer.take_errors(), Vec::<String>::new());
}

#[test]
fn step_driver_passes_block_hits_traffic_and_gets_out() {
    // Arrange
    let mut game = open(PLACE);
    load(&mut game);
    let mut ear = listen(&mut game);
    ear.play(&mut game, 200);
    board(&mut game);
    ear.play(&mut game, 30);

    // Act
    game.handle(&key("KeyW"));
    let ride = ear.play(&mut game, 300);
    save(&mut game, "game-ride-inside.png");
    game.handle(&key("KeyL"));
    ear.play(&mut game, 60);
    save(&mut game, "game-ride-outside.png");
    let mut blow = None;
    for _ in 0..600 {
        let heard = ear.play(&mut game, 1);
        if game.world.car.vehicle.hits > 0 {
            blow = Some((heard, game.world.car.vehicle.distance, game.world.car.crunches.len()));
            break;
        }
    }
    let after = ear.play(&mut game, 20);
    save(&mut game, "game-ride-crash.png");
    game.handle(&release("KeyW"));
    game.handle(&key("KeyS"));
    while game.world.car.vehicle.state.speed > 0.5 {
        draw(&mut game, 1);
    }
    game.handle(&release("KeyS"));
    game.handle(&key("KeyF"));
    draw(&mut game, 60);
    save(&mut game, "game-ride-left.png");

    // Assert
    let (_, driven, crunches) = blow.expect("впереди стоят и едут машины");
    println!("проехал {driven:.1}, скрежетов {crunches}, езда {ride:?}, удар {after:?}");
    assert!(driven > 100., "проехал {driven}");
    assert!(crunches > 0);
    assert!(after.peak > ride.peak, "{ride:?} {after:?}");
    assert!(after.peak <= 1.);
    assert_eq!(game.world.player.mode, PlayerMode::Walk);
    assert!(game.world.car.vehicle.own.parked.is_some(), "машина осталась на улице");
    assert_eq!(game.stage.renderer.take_errors(), Vec::<String>::new());
}
