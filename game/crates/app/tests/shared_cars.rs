//! Общие машины боя в настоящем городе: гараж боя слушает сервер, сажает игрока и ставит машину там, где он вышел.

mod common;

use app::parts::car::with_fleet;
use common::{draw, key, load, open, release, save};
use play::battle::Order;
use play::battle::garage::Garage;
use play::net::protocol::{Cars, ClientMessage, Parked, PlayerId, ServerMessage, Welcome};
use play::net::wire::Angle;
use shared::motion::PlayerMode;

const OWN: PlayerId = 7;
const NUMBER: u8 = 3;

fn cars(driver: PlayerId) -> ServerMessage {
    let car = |number, x: f32, driver| Parked { number, x, y: -311.5, height: 0.15, yaw: Angle(-1.34), driver };
    ServerMessage::Cars(Cars { cars: vec![car(NUMBER, 201.4, driver), car(NUMBER + 1, 230., 0)] })
}

#[test]
fn ask_shared_car_seats_player_after_servers_word_and_parks_where_he_left() {
    // Arrange
    let mut game = open("--battle --seed 1 --at 201.375,-311.5 --look 258,0 --time 14:00 --weather clear --quality 2");
    load(&mut game);
    let (mut garage, mut orders) = (Garage::default(), vec![]);
    let hello = Welcome { id: OWN, time: 0., tick: 50, back: false, people: vec![], city: vec![], crates: vec![] };
    with_fleet(&mut game.world, |fleet| {
        garage.receive(&ServerMessage::Welcome(hello), fleet, &mut orders);
        garage.receive(&cars(0), fleet, &mut orders);
    });
    draw(&mut game, 30);
    save(&mut game, "game-shared-before.png");

    // Act
    game.handle(&key("KeyF"));
    let asked = game.world.car.asked.take();
    let before_answer = game.world.player.mode;
    garage.ask(asked.expect("машина под рукой"), game.world.moment.now, &mut orders);
    with_fleet(&mut game.world, |fleet| garage.receive(&cars(OWN), fleet, &mut orders));
    draw(&mut game, 60);
    let after_answer = game.world.player.mode;
    save(&mut game, "game-shared-inside.png");
    game.handle(&key("KeyW"));
    draw(&mut game, 240);
    game.handle(&release("KeyW"));
    game.handle(&key("KeyF"));
    let now = game.world.moment.now;
    with_fleet(&mut game.world, |fleet| garage.step(now, fleet, &mut orders));
    draw(&mut game, 30);
    save(&mut game, "game-shared-left.png");

    // Assert
    assert_eq!((asked, before_answer, after_answer), (Some(NUMBER), PlayerMode::Walk, PlayerMode::Car));
    assert_eq!(game.world.player.mode, PlayerMode::Walk);
    let parked = orders.iter().find_map(|order| if let Order::Send(ClientMessage::Park(park)) = order { Some(park) } else { None });
    let parked = parked.expect("серверу сказали, где машина");
    println!("машину оставили в {} {}", parked.x, parked.y);
    assert!(f64::from(parked.x) < 190., "{}", parked.x);
    assert_eq!(game.world.car.fleet.free().count(), 2);
    assert_eq!(game.stage.renderer.take_errors(), Vec::<String>::new());
}
