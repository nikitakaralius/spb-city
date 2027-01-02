use std::collections::HashMap;
use std::path::Path;

use play::net::Movement;
use play::net::protocol::*;
use play::net::wire::Angle;
use play::weapon::names::{Find, WeaponName};

fn examples() -> HashMap<String, Vec<u8>> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../client/tests/golden/net-protocol.json");
    let texts: HashMap<String, String> = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let bytes = |hex: &str| (0..hex.len()).step_by(2).map(|at| u8::from_str_radix(&hex[at..at + 2], 16).unwrap()).collect();
    texts.iter().map(|(name, hex)| (name.clone(), bytes(hex))).collect()
}

fn motion() -> Motion {
    Motion::from(&Movement {
        at: 1234.5,
        mode: Mode::Car,
        stance: Stance::Slide,
        weapon: Weapon::Pistol,
        x: -1520.25,
        y: 880.5,
        height: 1.75,
        yaw: 1.5,
        pitch: -0.25,
        vx: 12.5,
        vy: -3.0,
        spin: 0.125,
    })
}

const RAY: Ray = Ray { x: 1.5, y: -2.5, height: 1.25, target: 9, officer: 2 };
const CELL: Take = Take { column: 1994, row: 1996 };

fn scene() -> Scene {
    Scene { daytime: Daytime::White, weather: Weather::Storm, flooded: true, raised: false }
}

fn pack() -> Pack {
    Pack { weapons: vec![Weapon::Scar, Weapon::Pistol], kits: 2, modules: vec![Module::Suppressor, Module::Long] }
}

fn park(x: f32, y: f32, height: f32, yaw: f64) -> Park {
    Park { x, y, height, yaw: Angle(yaw) }
}

#[test]
fn encode_every_message_matches_server_bytes() {
    // Arrange
    let examples = examples();
    let officer = Officer { number: 5, health: 60, motion: motion() };
    let hello = Hello { version: 1, name: "Никита".to_owned(), game: Game::Battle, ticket: "7f".to_owned() };
    let shot = Shot { weapon: Weapon::Shotgun, caliber: Caliber::Own, barrel: Barrel::Usual, quiet: false, rays: vec![RAY] };
    let messages = [
        ("hello", ClientMessage::Hello(hello)),
        ("move", ClientMessage::Move(motion())),
        ("ping", ClientMessage::Ping(Ping { stamp: 1e12 })),
        ("shoot", ClientMessage::Shoot(shot)),
        ("harm", ClientMessage::Harm(Harm { left: 70 })),
        ("rope", ClientMessage::Rope(Rope { held: true, x: 12.5, y: -8.0, height: 21.5 })),
        ("police", ClientMessage::Police(Force { officers: vec![officer] })),
        ("reply", ClientMessage::Reply(Reply { number: 5, ray: RAY })),
        ("ram", ClientMessage::Ram(Ram { car: 21, target: 300, officer: 22, x: 4.5, y: -8.0, spin: 0.25 })),
        ("take", ClientMessage::Take(CELL)),
        ("wanted", ClientMessage::Wanted(Wanted { stars: 3 })),
        ("change", ClientMessage::Change(Change { scene: scene(), salute: true })),
        ("ready", ClientMessage::Ready(Ready { ready: true })),
        ("finish", ClientMessage::Finish(Finish {})),
        ("board", ClientMessage::Board(Board { number: 4 })),
        ("park", ClientMessage::Park(park(12.5, -8.0, 0.25, 1.5))),
        ("heal", ClientMessage::Heal(Heal { amount: 50 })),
        ("lift", ClientMessage::Lift(Lift { number: 513, pack: pack(), left: Weapon::Mp9 })),
        ("pack", ClientMessage::Pack(pack())),
        ("mount", ClientMessage::Mount(Mount { number: 7 })),
    ];

    // Act
    let wrong: Vec<&str> = messages.iter().filter(|(name, message)| message.encode() != examples[*name]).map(|(name, _)| *name).collect();

    // Assert
    assert_eq!(wrong, Vec::<&str>::new());
}

#[test]
fn decode_every_server_message_reads_it_whole_and_back() {
    // Arrange
    let names = [
        "welcome", "taken", "joined", "left", "overview", "pong", "fired", "struck", "died", "replied", "rammed", "wounded", "city",
        "refused", "snapshot", "patrol", "round", "placed", "cars", "bags", "healed", "lifted", "scooters", "crates", "roped",
    ];
    let examples = examples();

    // Act
    let again = names.map(|name| ServerMessage::decode(&examples[name]).map(|message| message.encode()));

    // Assert
    assert_eq!(again.to_vec(), names.map(|name| Ok(examples[name].clone())).to_vec());
}

#[test]
fn decode_welcome_and_round_returns_what_server_wrote() {
    // Arrange
    let examples = examples();
    let circle = |x, y, radius| Circle { x, y, radius };
    let taken = Taken { column: 1994, row: 1996, by: 3, until: 180000.5 };
    let person = Person { id: 300, name: "Ёжик 🦔".to_owned(), bot: true, kills: 4 };
    let city = City { by: 3, scene: scene(), salute: 1500.5 };
    let flight = Flight { x: -900.0, y: 50.0, height: 320.0, vx: 45.0, vy: -2.0, since: 40000.5, until: 80000.5 };
    let zone = Zone { stage: 1, from: circle(0.0, 40.0, 600.0), to: circle(20.0, 40.0, 350.0), since: 100000.5, until: 150000.5, harm: 3 };

    // Act
    let messages = ["welcome", "round"].map(|name| ServerMessage::decode(&examples[name]).unwrap());

    // Assert
    let expected = [
        ServerMessage::Welcome(Welcome {
            id: 2,
            time: 99.5,
            tick: 50,
            back: true,
            people: vec![person],
            city: vec![city],
            crates: vec![taken],
        }),
        ServerMessage::Round(Round {
            phase: Phase::Flight,
            until: 90000.5,
            place: "Сенная".to_owned(),
            camp: circle(10.0, 40.0, 30.0),
            flight,
            zone,
            fighters: 20,
            left: 17,
            waiting: 2,
        }),
    ];
    assert_eq!(messages, expected);
}

#[test]
fn decode_snapshot_keeps_motion_within_packing() {
    // Act
    let ServerMessage::Snapshot(snapshot) = ServerMessage::decode(&examples()["snapshot"]).unwrap() else { panic!("это снимок") };

    // Assert
    let seen = Movement::from(&snapshot.neighbors[0].motion);
    let told = Movement::from(&motion());
    assert!((seen.yaw - told.yaw).abs() < 1e-4 && (seen.pitch - told.pitch).abs() < 1e-4);
    assert_eq!(Movement { yaw: 0.0, pitch: 0.0, ..seen }, Movement { yaw: 0.0, pitch: 0.0, ..told });
}

#[test]
fn encode_long_name_cuts_between_letters() {
    let hello = Hello { version: 1, name: "ы".repeat(200), game: Game::City, ticket: String::new() };
    assert_eq!(ClientMessage::Hello(hello).encode().len(), 1 + 2 + 1 + 254 + 1 + 1);
}

#[test]
fn names_of_protocol_match_names_of_weapons() {
    let low = |name: String| name.to_lowercase();
    let weapons: Vec<String> = Weapon::ALL[1..].iter().map(|one| low(format!("{one:?}"))).collect();
    let modules: Vec<String> = Module::ALL.iter().map(|one| low(format!("{one:?}"))).collect();
    assert_eq!(weapons, WeaponName::ALL.iter().map(|one| one.key()).collect::<Vec<_>>());
    assert_eq!(modules, Find::ALL.iter().map(|one| one.key()).collect::<Vec<_>>());
    assert_eq!(Weapon::Svch.name(), Some(WeaponName::Svch));
}
