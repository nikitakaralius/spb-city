use std::net::SocketAddr;
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use spb_server::battle::Settings;
use spb_server::config::Config;
use spb_server::http::router;
use spb_server::protocol::{
    Barrel, Caliber, Change, City, ClientMessage, Daytime, Force, Game, Harm, Hello, Mode, Motion, Officer, Ping, Ram,
    Ray, Reason, Reply, Rope, Roped, Scene, ServerMessage, Shot, Snapshot, Stance, Take, Taken, VERSION, Wanted,
    Weapon, Weather, Welcome,
};
use spb_server::wire::Angle;
use spb_server::world::Limits;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::time::timeout;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::{Error, Message};
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, connect_async};

const PATIENCE: Duration = Duration::from_secs(5);

async fn start(players: usize) -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let config = Config {
        address,
        origins: vec!["https://game.test".into()],
        limits: Limits {
            players,
            neighbors: 8,
            sight: 100.0,
        },
        tick: Duration::from_millis(10),
        battle: Settings::default(),
    };
    tokio::spawn(async move { axum::serve(listener, router(&config)).await });
    address
}

struct Client(WebSocketStream<MaybeTlsStream<TcpStream>>);

impl Client {
    async fn connect(address: SocketAddr) -> Self {
        Self(connect_async(format!("ws://{address}/play")).await.unwrap().0)
    }

    async fn enter(address: SocketAddr, name: &str) -> (Self, Welcome) {
        let mut client = Self::connect(address).await;
        client
            .send(ClientMessage::Hello(Hello {
                version: VERSION,
                name: name.into(),
                game: Game::City,
                ticket: String::new(),
            }))
            .await;
        let Some(ServerMessage::Welcome(welcome)) = client.next().await else {
            panic!("нет приветствия")
        };
        (client, welcome)
    }

    async fn send(&mut self, message: ClientMessage) {
        self.0.send(Message::Binary(message.encode().into())).await.unwrap();
    }

    async fn go(&mut self, x: f32) {
        self.send(ClientMessage::Move(motion(x))).await;
    }

    async fn next(&mut self) -> Option<ServerMessage> {
        loop {
            match timeout(PATIENCE, self.0.next()).await.expect("сервер молчит") {
                Some(Ok(Message::Binary(bytes))) => return Some(ServerMessage::decode(&bytes).unwrap()),
                Some(Ok(Message::Close(_)) | Err(_)) | None => return None,
                Some(Ok(_)) => {}
            }
        }
    }

    async fn find<T>(&mut self, pick: impl Fn(ServerMessage) -> Option<T>) -> T {
        loop {
            let message = self.next().await.expect("соединение закрыто");
            if let Some(found) = pick(message) {
                return found;
            }
        }
    }

    async fn sees(&mut self, wanted: impl Fn(&Snapshot) -> bool) -> Snapshot {
        self.find(|message| match message {
            ServerMessage::Snapshot(snapshot) if wanted(&snapshot) => Some(snapshot),
            _ => None,
        })
        .await
    }
}

fn motion(x: f32) -> Motion {
    Motion {
        at: 0.0,
        mode: Mode::Car,
        stance: Stance::Stand,
        weapon: Weapon::Pistol,
        x,
        y: 0.0,
        height: 1.0,
        yaw: Angle(1.0),
        pitch: Angle(0.0),
        vx: 5.0,
        vy: 0.0,
        spin: 0.0,
    }
}

#[tokio::test]
async fn players_meet_move_and_part() {
    let address = start(10).await;
    let (mut first, welcome) = Client::enter(address, "Аня").await;
    assert!(welcome.people.is_empty());
    let (mut second, met) = Client::enter(address, "Боря").await;
    assert_eq!(met.people[0].name, "Аня");
    let joined = first.find(|message| {
        if let ServerMessage::Joined(person) = message {
            Some(person)
        } else {
            None
        }
    });
    assert_eq!(joined.await.name, "Боря");

    first.go(0.0).await;
    second.go(50.0).await;
    let snapshot = first.sees(|snapshot| !snapshot.neighbors.is_empty()).await;
    assert_eq!(
        (snapshot.neighbors[0].id, snapshot.neighbors[0].motion.x),
        (met.id, 50.0)
    );

    second.go(500.0).await;
    first.sees(|snapshot| snapshot.neighbors.is_empty()).await;
    let dots = first.find(|message| match message {
        ServerMessage::Overview(overview) if overview.dots.len() == 2 => Some(overview.dots),
        _ => None,
    });
    assert!(dots.await.iter().any(|dot| dot.x == 500.0));

    drop(second);
    let left = first.find(|message| {
        if let ServerMessage::Left(left) = message {
            Some(left.id)
        } else {
            None
        }
    });
    assert_eq!(left.await, met.id);
}

#[tokio::test]
async fn shots_are_seen_wound_and_kill() {
    let address = start(10).await;
    let (mut shooter, own) = Client::enter(address, "Аня").await;
    let (mut victim, met) = Client::enter(address, "Боря").await;
    shooter.go(0.0).await;
    victim.go(20.0).await;
    victim.send(ClientMessage::Harm(Harm { left: 15 })).await;
    shooter
        .sees(|snapshot| snapshot.neighbors.first().is_some_and(|neighbor| neighbor.health == 15))
        .await;

    for left in [6, 0] {
        let ray = Ray {
            x: 20.0,
            y: 0.0,
            height: 1.0,
            target: met.id,
            officer: 0,
        };
        let shot = Shot {
            weapon: Weapon::Pistol,
            caliber: Caliber::Own,
            barrel: Barrel::Usual,
            quiet: false,
            rays: vec![ray],
        };
        shooter.send(ClientMessage::Shoot(shot)).await;
        let fired = victim.find(|message| match message {
            ServerMessage::Fired(fired) => Some(fired),
            _ => None,
        });
        assert_eq!(fired.await.id, own.id);
        let struck = victim.find(|message| match message {
            ServerMessage::Struck(struck) => Some(struck),
            _ => None,
        });
        let struck = struck.await;
        assert_eq!((struck.by, struck.left), (own.id, left));
    }
    for client in [&mut shooter, &mut victim] {
        let died = client.find(|message| match message {
            ServerMessage::Died(died) => Some(died),
            _ => None,
        });
        let died = died.await;
        assert_eq!((died.id, died.by, died.weapon), (met.id, own.id, Weapon::Pistol));
    }
}

#[tokio::test]
async fn stars_are_seen_by_neighbors() {
    let address = start(10).await;
    let (mut wanted, _) = Client::enter(address, "Аня").await;
    let (mut witness, _) = Client::enter(address, "Боря").await;
    wanted.go(0.0).await;
    witness.go(20.0).await;
    for (stars, seen) in [(2, 2), (200, 5), (0, 0)] {
        wanted.send(ClientMessage::Wanted(Wanted { stars })).await;
        witness
            .sees(|snapshot| {
                snapshot
                    .neighbors
                    .first()
                    .is_some_and(|neighbor| neighbor.stars == seen)
            })
            .await;
    }
}

#[tokio::test]
async fn rammed_driver_learns_about_the_blow() {
    // Arrange
    let address = start(10).await;
    let (mut striker, own) = Client::enter(address, "Аня").await;
    let (mut struck, met) = Client::enter(address, "Боря").await;
    striker.go(0.0).await;
    struck.go(4.0).await;
    striker.sees(|snapshot| !snapshot.neighbors.is_empty()).await;

    // Act
    let ram = |x| {
        ClientMessage::Ram(Ram {
            car: 0,
            target: met.id,
            officer: 0,
            x,
            y: -2.0,
            spin: 0.5,
        })
    };
    striker.send(ram(500.0)).await;
    striker.send(ram(8.0)).await;

    // Assert
    let rammed = struck.find(|message| match message {
        ServerMessage::Rammed(rammed) => Some(rammed),
        _ => None,
    });
    let rammed = rammed.await;
    assert_eq!((rammed.by, rammed.x, rammed.y, rammed.spin), (own.id, 8.0, -2.0, 0.5));
}

#[tokio::test]
async fn police_is_seen_fires_and_can_be_shot_by_others() {
    let address = start(10).await;
    let (mut wanted, own) = Client::enter(address, "Аня").await;
    let (mut witness, met) = Client::enter(address, "Боря").await;
    wanted.go(0.0).await;
    witness.go(20.0).await;
    wanted.sees(|snapshot| !snapshot.neighbors.is_empty()).await;

    let officer = Officer {
        number: 3,
        health: 100,
        motion: Motion {
            mode: Mode::Walk,
            ..motion(10.0)
        },
    };
    let force = Force {
        officers: vec![officer],
    };
    wanted.send(ClientMessage::Police(force)).await;
    let patrol = witness.find(|message| match message {
        ServerMessage::Police(patrol) => Some(patrol),
        _ => None,
    });
    let patrol = patrol.await;
    assert_eq!((patrol.id, patrol.officers[0].number), (own.id, 3));

    let ray = Ray {
        x: 0.0,
        y: 0.0,
        height: 1.0,
        target: own.id,
        officer: 0,
    };
    let reply = Reply {
        number: 3,
        ray: ray.clone(),
    };
    wanted.send(ClientMessage::Reply(reply)).await;
    let replied = witness.find(|message| match message {
        ServerMessage::Replied(replied) => Some(replied),
        _ => None,
    });
    assert_eq!(replied.await.number, 3);

    let shot = Shot {
        weapon: Weapon::Pistol,
        caliber: Caliber::Own,
        barrel: Barrel::Usual,
        quiet: false,
        rays: vec![Ray { officer: 3, ..ray }],
    };
    witness.send(ClientMessage::Shoot(shot)).await;
    let wounded = wanted.find(|message| match message {
        ServerMessage::Wounded(wounded) => Some(wounded),
        ServerMessage::Struck(_) => panic!("ранен сам игрок"),
        _ => None,
    });
    let wounded = wounded.await;
    assert_eq!((wounded.by, wounded.number, wounded.damage), (met.id, 3, 22));
}

fn weather(weather: Weather) -> ClientMessage {
    ClientMessage::Change(Change {
        scene: Scene {
            daytime: Daytime::Day,
            weather,
            flooded: false,
            raised: true,
        },
        salute: false,
    })
}

async fn city(client: &mut Client) -> (u16, Weather) {
    let city = client.find(|message| match message {
        ServerMessage::City(city) => Some(city),
        _ => None,
    });
    let City { by, scene, .. } = city.await;
    (by, scene.weather)
}

#[tokio::test]
async fn weather_is_one_for_all_and_newcomers_get_it() {
    let address = start(10).await;
    let (mut first, own) = Client::enter(address, "Аня").await;
    assert_eq!(own.city, []);
    first.send(weather(Weather::Clear)).await;
    city(&mut first).await;
    let (mut second, met) = Client::enter(address, "Боря").await;
    assert_eq!(met.city[0].scene.weather, Weather::Clear);

    second.send(weather(Weather::Storm)).await;
    for client in [&mut first, &mut second] {
        assert_eq!(city(client).await, (met.id, Weather::Storm));
    }
    first.send(weather(Weather::Snow)).await;
    assert_eq!(city(&mut first).await, (met.id, Weather::Storm));
}

async fn walk(client: &mut Client, x: f32) {
    let walking = Motion {
        mode: Mode::Walk,
        ..motion(x)
    };
    client.send(ClientMessage::Move(walking)).await;
}

async fn taken(client: &mut Client) -> Taken {
    client
        .find(|message| match message {
            ServerMessage::Taken(taken) => Some(taken),
            _ => None,
        })
        .await
}

#[tokio::test]
async fn crate_goes_to_the_first_and_is_empty_for_the_rest() {
    // Arrange
    let address = start(10).await;
    let (mut first, own) = Client::enter(address, "Аня").await;
    let (mut second, met) = Client::enter(address, "Боря").await;
    walk(&mut first, 10.0).await;
    walk(&mut second, 20.0).await;
    second.sees(|snapshot| !snapshot.neighbors.is_empty()).await;
    let take = |column| ClientMessage::Take(Take { column, row: 2000 });

    // Act
    first.send(take(2005)).await;
    first.send(take(2000)).await;
    let seen = [taken(&mut first).await, taken(&mut second).await];
    second.send(take(2000)).await;
    let refused = taken(&mut second).await;
    let (_newcomer, welcome) = Client::enter(address, "Вера").await;

    // Assert
    assert!(own.crates.is_empty() && met.crates.is_empty());
    for opened in [&seen[0], &seen[1], &refused, &welcome.crates[0]] {
        assert_eq!((opened.column, opened.row, opened.by), (2000, 2000, own.id));
    }
    assert_eq!(refused.until, seen[0].until);
}

#[tokio::test]
async fn ping_returns_the_stamp_and_server_time() {
    let (mut client, welcome) = Client::enter(start(1).await, "").await;
    client.send(ClientMessage::Ping(Ping { stamp: 42.0 })).await;
    let pong = client
        .find(|message| {
            if let ServerMessage::Pong(pong) = message {
                Some(pong)
            } else {
                None
            }
        })
        .await;
    assert!(pong.stamp == 42.0 && pong.time >= welcome.time);
}

#[tokio::test]
async fn crowded_server_and_old_browser_are_refused() {
    let address = start(1).await;
    let (_inside, _) = Client::enter(address, "").await;
    for (version, expected) in [(VERSION, Reason::Full), (VERSION + 1, Reason::Version)] {
        let mut client = Client::connect(address).await;
        client
            .send(ClientMessage::Hello(Hello {
                version,
                name: String::new(),
                game: Game::City,
                ticket: String::new(),
            }))
            .await;
        assert!(matches!(client.next().await, Some(ServerMessage::Refused(refused)) if refused.reason == expected));
        assert_eq!(client.next().await, None);
    }
}

#[tokio::test]
async fn hello_of_the_previous_version_is_told_to_update() {
    // Arrange
    let address = start(1).await;
    let mut client = Client::connect(address).await;

    // Act
    client
        .0
        .send(Message::Binary(vec![1, 9, 0, 1, 65].into()))
        .await
        .unwrap();

    // Assert
    assert!(matches!(client.next().await, Some(ServerMessage::Refused(refused)) if refused.reason == Reason::Version));
}

#[tokio::test]
async fn nonsense_and_flood_end_only_their_own_connection() {
    let address = start(10).await;
    let (mut calm, _) = Client::enter(address, "").await;
    let (mut rude, _) = Client::enter(address, "").await;
    rude.0.send(Message::Binary(vec![2, 0, 0].into())).await.unwrap();
    while rude.next().await.is_some() {}

    let (mut noisy, _) = Client::enter(address, "").await;
    for _ in 0..400 {
        let ping = ClientMessage::Ping(Ping { stamp: 0.0 }).encode();
        if noisy.0.send(Message::Binary(ping.into())).await.is_err() {
            break;
        }
    }
    while noisy.next().await.is_some() {}

    calm.send(ClientMessage::Ping(Ping { stamp: 1.0 })).await;
    calm.find(|message| matches!(message, ServerMessage::Pong(_)).then_some(()))
        .await;
}

#[tokio::test]
async fn foreign_site_is_turned_away() {
    let address = start(1).await;
    for (origin, allowed) in [("https://game.test", true), ("https://evil.test", false)] {
        let mut request = format!("ws://{address}/play").into_client_request().unwrap();
        request.headers_mut().insert("origin", origin.parse().unwrap());
        match connect_async(request).await {
            Ok(_) => assert!(allowed),
            Err(Error::Http(response)) => assert!(!allowed && response.status() == 403),
            Err(error) => panic!("{error}"),
        }
    }
}

#[tokio::test]
async fn health_tells_how_many_are_online_and_which_version_is_accepted() {
    let address = start(3).await;
    let (_client, _) = Client::enter(address, "").await;
    let mut stream = TcpStream::connect(address).await.unwrap();
    stream
        .write_all(b"GET /health HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n")
        .await
        .unwrap();
    let mut answer = String::new();
    stream.read_to_string(&mut answer).await.unwrap();
    assert!(
        answer.starts_with("HTTP/1.1 200")
            && answer.contains(&format!(r#"{{"online":1,"battles":0,"version":{VERSION}}}"#)),
        "{answer}"
    );
}

#[tokio::test]
async fn jet_pass_and_explosion_reach_another_client() {
    let address = start(10).await;
    let (mut pilot, own) = Client::enter(address, "Пилот").await;
    let (mut walker, other) = Client::enter(address, "Пешеход").await;
    pilot
        .send(ClientMessage::Move(Motion {
            mode: Mode::Jet,
            height: 60.0,
            pitch: Angle(-0.75),
            yaw: Angle(0.0),
            y: -60.0,
            weapon: Weapon::Empty,
            ..motion(0.0)
        }))
        .await;
    walker
        .send(ClientMessage::Move(Motion {
            mode: Mode::Walk,
            height: 0.0,
            ..motion(4.0)
        }))
        .await;
    walker
        .sees(|s| s.neighbors.iter().any(|n| n.id == own.id && n.motion.mode == Mode::Jet))
        .await;
    let ray = |target| Ray {
        x: 0.0,
        y: 0.0,
        height: 0.9,
        target,
        officer: 0,
    };
    pilot
        .send(ClientMessage::Shoot(Shot {
            weapon: Weapon::Empty,
            caliber: Caliber::Own,
            barrel: Barrel::Usual,
            quiet: false,
            rays: vec![ray(0), ray(other.id)],
        }))
        .await;
    let fired = walker
        .find(|message| match message {
            ServerMessage::Fired(fired) => Some(fired),
            _ => None,
        })
        .await;
    assert_eq!((fired.id, fired.weapon), (own.id, Weapon::Empty));
    let struck = walker
        .find(|message| match message {
            ServerMessage::Struck(hit) => Some(hit),
            _ => None,
        })
        .await;
    assert_eq!((struck.by, struck.left), (own.id, 31));
}

#[tokio::test]
async fn neighbors_see_the_rope_of_a_hook_and_its_release() {
    // Arrange
    let address = start(10).await;
    let (mut flyer, welcome) = Client::enter(address, "Аня").await;
    let (mut friend, _) = Client::enter(address, "Боря").await;
    let walk = |x| Motion {
        mode: Mode::Walk,
        ..motion(x)
    };
    flyer.send(ClientMessage::Move(walk(0.0))).await;
    friend.send(ClientMessage::Move(walk(10.0))).await;
    friend.sees(|snapshot| !snapshot.neighbors.is_empty()).await;
    let rope = |held| Rope {
        held,
        x: 20.0,
        y: 5.0,
        height: 15.0,
    };
    let roped = |message| match message {
        ServerMessage::Roped(roped) => Some(roped),
        _ => None,
    };

    // Act
    flyer.send(ClientMessage::Rope(rope(true))).await;
    let held = friend.find(roped).await;
    flyer.send(ClientMessage::Rope(rope(false))).await;
    let released = friend.find(roped).await;

    // Assert
    let id = welcome.id;
    assert_eq!(held, Roped { id, rope: rope(true) });
    assert_eq!(released, Roped { id, rope: rope(false) });
}
