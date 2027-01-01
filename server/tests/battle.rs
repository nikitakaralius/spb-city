use std::net::SocketAddr;
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use spb_server::battle::Settings;
use spb_server::config::Config;
use spb_server::http::router;
use spb_server::protocol::{
    Barrel, Board, Caliber, ClientMessage, Game, Hello, Mode, Motion, Parked, Phase, PlayerId, Ray, Ready, Reason,
    Round, ServerMessage, Shot, Stance, VERSION, Weapon, Welcome,
};
use spb_server::wire::Angle;
use spb_server::world::Limits;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::time::timeout;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::protocol::CloseFrame;
use tokio_tungstenite::tungstenite::protocol::frame::coding::CloseCode;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, connect_async};

const PATIENCE: Duration = Duration::from_secs(5);

/// Сбор проходит за доли секунды, самолёт пролетает за полсекунды.
async fn start(players: usize, fighters: usize) -> SocketAddr {
    start_battles(players, fighters, false).await
}

async fn start_battles(players: usize, fighters: usize, bots_think: bool) -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let config = Config {
        address,
        origins: Vec::new(),
        limits: Limits {
            players,
            neighbors: 64,
            sight: 600.0,
        },
        tick: Duration::from_millis(10),
        battle: Settings {
            pace: 20.0,
            haste: 60.0,
            fighters,
            bots_think,
        },
    };
    tokio::spawn(async move { axum::serve(listener, router(&config)).await });
    address
}

struct Client {
    socket: WebSocketStream<MaybeTlsStream<TcpStream>>,
    id: PlayerId,
}

impl Client {
    async fn greet(address: SocketAddr, game: Game) -> (Self, ServerMessage) {
        Self::show_ticket(address, game, "").await
    }

    async fn show_ticket(address: SocketAddr, game: Game, ticket: &str) -> (Self, ServerMessage) {
        let (socket, _) = connect_async(format!("ws://{address}/play")).await.unwrap();
        let mut client = Self { socket, id: 0 };
        let hello = Hello {
            version: VERSION,
            name: String::new(),
            game,
            ticket: ticket.into(),
        };
        client.send(ClientMessage::Hello(hello)).await;
        let answer = client.next().await;
        (client, answer)
    }

    async fn enter(address: SocketAddr, game: Game) -> (Self, Welcome) {
        let (mut client, ServerMessage::Welcome(welcome)) = Self::greet(address, game).await else {
            panic!("нет приветствия")
        };
        client.id = welcome.id;
        (client, welcome)
    }

    async fn enter_with(address: SocketAddr, ticket: &str) -> (Self, Welcome) {
        let (mut client, ServerMessage::Welcome(welcome)) = Self::show_ticket(address, Game::Battle, ticket).await
        else {
            panic!("нет приветствия")
        };
        client.id = welcome.id;
        (client, welcome)
    }

    /// Игрок закрыл игру сам. Дочитывает до конца, как браузер: иначе прощание может потеряться.
    async fn quit(mut self) {
        let farewell = CloseFrame {
            code: CloseCode::Away,
            reason: "".into(),
        };
        self.socket.close(Some(farewell)).await.unwrap();
        timeout(PATIENCE, async { while let Some(Ok(_)) = self.socket.next().await {} })
            .await
            .unwrap();
    }

    async fn battle(address: SocketAddr) -> Self {
        Self::enter(address, Game::Battle).await.0
    }

    async fn send(&mut self, message: ClientMessage) {
        let message = Message::Binary(message.encode().into());
        self.socket.send(message).await.unwrap();
    }

    async fn next(&mut self) -> ServerMessage {
        loop {
            let message = timeout(PATIENCE, self.socket.next()).await.expect("сервер молчит");
            if let Message::Binary(bytes) = message.expect("соединение закрыто").unwrap() {
                return ServerMessage::decode(&bytes).unwrap();
            }
        }
    }

    async fn find<T>(&mut self, pick: impl Fn(ServerMessage) -> Option<T>) -> T {
        loop {
            if let Some(found) = pick(self.next().await) {
                return found;
            }
        }
    }

    async fn round(&mut self, wanted: impl Fn(&Round) -> bool) -> Round {
        self.find(|message| match message {
            ServerMessage::Round(round) if wanted(&round) => Some(round),
            _ => None,
        })
        .await
    }

    async fn phase(&mut self, phase: Phase) -> Round {
        self.round(|round| round.phase == phase).await
    }

    async fn ready(&mut self) {
        self.send(ClientMessage::Ready(Ready { ready: true })).await;
    }

    async fn land(&mut self, x: f32, y: f32) {
        for mode in [Mode::Glide, Mode::Walk] {
            self.send(ClientMessage::Move(motion(mode, x, y))).await;
        }
    }

    async fn sees(&mut self, id: PlayerId, mode: Mode) {
        self.find(|message| match message {
            ServerMessage::Snapshot(snapshot) => snapshot
                .neighbors
                .iter()
                .any(|one| one.id == id && one.motion.mode == mode)
                .then_some(()),
            _ => None,
        })
        .await;
    }

    async fn shoot(&mut self, target: PlayerId) {
        let ray = Ray {
            x: 0.0,
            y: 0.0,
            height: 1.0,
            target,
            officer: 0,
        };
        let shot = Shot {
            weapon: Weapon::Barrett,
            caliber: Caliber::Own,
            barrel: Barrel::Usual,
            quiet: false,
            rays: vec![ray],
        };
        self.send(ClientMessage::Shoot(shot)).await;
    }

    async fn place(&mut self, player: PlayerId) -> (u8, u8) {
        self.find(|message| match message {
            ServerMessage::Placed(placed) if placed.id == player => Some((placed.place, placed.kills)),
            _ => None,
        })
        .await
    }

    async fn cars(&mut self) -> Vec<Parked> {
        self.find(|message| match message {
            ServerMessage::Cars(cars) => Some(cars.cars),
            _ => None,
        })
        .await
    }
}

fn motion(mode: Mode, x: f32, y: f32) -> Motion {
    Motion {
        at: 0.0,
        mode,
        stance: Stance::Stand,
        weapon: Weapon::Empty,
        x,
        y,
        height: 0.15,
        yaw: Angle(0.0),
        pitch: Angle(0.0),
        vx: 0.0,
        vy: 0.0,
        spin: 0.0,
    }
}

async fn health(address: SocketAddr) -> String {
    let mut stream = TcpStream::connect(address).await.unwrap();
    let request = b"GET /health HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n";
    stream.write_all(request).await.unwrap();
    let mut answer = String::new();
    stream.read_to_string(&mut answer).await.unwrap();
    answer.lines().last().unwrap().to_owned()
}

#[tokio::test]
async fn battle_goes_from_gathering_to_the_winner() {
    // Arrange
    let address = start(10, 2).await;
    let mut first = Client::battle(address).await;
    let mut second = Client::battle(address).await;
    let gathering = second.phase(Phase::Gathering).await;
    let camp = gathering.camp;

    // Act
    first.ready().await;
    second.ready().await;
    let flight = first.phase(Phase::Flight).await;
    second.phase(Phase::Flight).await;
    first.land(camp.x, camp.y).await;
    second.land(camp.x + 10.0, camp.y).await;
    first.sees(second.id, Mode::Walk).await;
    first.shoot(second.id).await;
    let (loser, winner) = (second.place(second.id).await, second.place(first.id).await);
    let over = second.phase(Phase::Over).await;

    // Assert
    assert_eq!((gathering.fighters, gathering.waiting), (2, 2));
    assert_eq!((flight.fighters, flight.left), (2, 2));
    assert_eq!((loser, winner), ((2, 0), (1, 1)));
    assert_eq!((over.left, over.fighters), (1, 2));
}

#[tokio::test]
async fn full_or_started_battle_sends_newcomers_to_the_next_one() {
    // Arrange
    let address = start(10, 2).await;
    let (_town, _) = Client::enter(address, Game::City).await;

    // Act
    let (mut first, alone) = Client::enter(address, Game::Battle).await;
    let (second, together) = Client::enter(address, Game::Battle).await;
    let (mut third, crowded_out) = Client::enter(address, Game::Battle).await;
    third.ready().await;
    third.phase(Phase::Flight).await;
    let (fourth, late) = Client::enter(address, Game::Battle).await;
    let busy = health(address).await;
    for client in [second, third, fourth] {
        client.quit().await;
    }
    first
        .find(|message| matches!(message, ServerMessage::Left(_)).then_some(()))
        .await;
    tokio::time::sleep(Duration::from_millis(100)).await;

    // Assert
    let company = [alone, together, crowded_out, late].map(|welcome| welcome.people.len());
    assert_eq!(company, [0, 1, 0, 0]);
    assert!(busy.starts_with(r#"{"online":5,"battles":3,"#));
    assert!(health(address).await.starts_with(r#"{"online":2,"battles":1,"#));
}

#[tokio::test]
async fn crowd_limit_is_one_for_all_rooms() {
    let address = start(2, 20).await;
    let (_town, _) = Client::enter(address, Game::City).await;
    let _fighter = Client::battle(address).await;
    for game in [Game::City, Game::Battle] {
        let (_, answer) = Client::greet(address, game).await;
        assert!(matches!(answer, ServerMessage::Refused(refused) if refused.reason == Reason::Full));
    }
}

#[tokio::test]
async fn bots_jump_by_themselves_and_battle_closes_after_the_last_person() {
    // Arrange
    let address = start_battles(10, 20, true).await;
    let (mut person, _) = Client::enter(address, Game::Battle).await;

    // Act
    person.ready().await;
    let flight = person.phase(Phase::Flight).await;
    let bot = person.id + 19;
    person.sees(bot, Mode::Fall).await;
    let busy = health(address).await;
    person.quit().await;
    tokio::time::sleep(Duration::from_millis(100)).await;

    // Assert
    assert_eq!(flight.fighters, 20);
    assert!(busy.starts_with(r#"{"online":1,"battles":1,"#));
    assert!(health(address).await.starts_with(r#"{"online":0,"battles":0,"#));
}

/// Место боя случайное, а в тесных машин нет.
async fn battle_with_cars() -> (SocketAddr, Client, Parked) {
    loop {
        let address = start(10, 3).await;
        let mut client = Client::battle(address).await;
        if let Some(car) = client.cars().await.into_iter().next() {
            return (address, client, car);
        }
    }
}

#[tokio::test]
async fn car_goes_to_the_first_who_boards_it() {
    // Arrange
    let (address, mut first, car) = battle_with_cars().await;
    let mut second = Client::battle(address).await;
    second.cars().await;
    first.ready().await;
    second.ready().await;
    for client in [&mut first, &mut second] {
        client.phase(Phase::Flight).await;
        client.land(car.x + 2.0, car.y).await;
    }
    first.sees(second.id, Mode::Walk).await;
    let board = || ClientMessage::Board(Board { number: car.number });

    // Act
    first.send(board()).await;
    let taken = second.cars().await;
    second.send(board()).await;
    let refused = second.cars().await;
    let driver = first.id;
    first.quit().await;
    let left = second.cars().await;

    // Assert
    assert_eq!((taken[0].number, taken[0].driver), (car.number, driver));
    assert_eq!(refused, taken);
    assert_eq!((left[0].driver, left[0].x), (0, car.x));
}

#[tokio::test]
async fn lost_fighter_returns_to_the_same_place_even_when_nobody_else_is_left() {
    // Arrange
    let address = start(10, 2).await;
    let (mut lost, before) = Client::enter_with(address, "пропуск").await;
    lost.ready().await;
    lost.phase(Phase::Flight).await;
    drop(lost);
    tokio::time::sleep(Duration::from_millis(100)).await;
    let waiting = health(address).await;

    // Act
    let (mut back, welcome) = Client::enter_with(address, "пропуск").await;
    let round = back.round(|_| true).await;

    // Assert
    assert!(waiting.starts_with(r#"{"online":0,"battles":1,"#));
    assert_eq!((before.back, welcome.back, welcome.id), (false, true, before.id));
    assert_eq!((round.fighters, round.left), (2, 2));
}

#[tokio::test]
async fn new_connection_replaces_the_one_that_only_seems_alive() {
    // Arrange
    let address = start(10, 2).await;
    let (mut stuck, before) = Client::enter_with(address, "пропуск").await;
    stuck.ready().await;
    stuck.phase(Phase::Flight).await;

    // Act
    let (mut back, welcome) = Client::enter_with(address, "пропуск").await;
    let closed = timeout(PATIENCE, async { while let Some(Ok(_)) = stuck.socket.next().await {} }).await;
    let round = back.phase(Phase::Fight).await;

    // Assert
    assert!(closed.is_ok());
    assert_eq!((welcome.back, welcome.id, round.left), (true, before.id, 2));
}

#[tokio::test]
async fn place_is_given_up_when_the_lost_one_stays_away_too_long() {
    // Arrange
    let address = start(10, 2).await;
    let (mut lost, _) = Client::enter_with(address, "пропуск").await;
    let mut other = Client::battle(address).await;
    lost.ready().await;
    other.ready().await;
    other.phase(Phase::Flight).await;
    let gone = lost.id;

    // Act
    drop(lost);
    let place = other.place(gone).await;
    let (_, welcome) = Client::enter_with(address, "пропуск").await;

    // Assert
    assert_eq!(place, (2, 0));
    assert!(!welcome.back);
}
