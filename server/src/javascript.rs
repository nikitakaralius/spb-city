use std::collections::BTreeSet;
use std::fmt::Write;

use crate::protocol::{
    Bag, Bags, Barrel, Board, Caliber, Cars, Change, Circle, City, ClientMessage, Crates, Daytime, Died, Dot, Finish,
    Fired, Flight, Force, Game, Harm, Heal, Healed, Hello, Left, Lift, Lifted, Mode, Module, Motion, Mount, Neighbor,
    Officer, Overview, Pack, Park, Parked, Patrol, Person, Phase, Ping, Placed, Pong, Ram, Rammed, Ray, Ready, Reason,
    Refused, Replied, Reply, Rope, Roped, Round, Scene, Scooter, Scooters, ServerMessage, Shot, Snapshot, Stance,
    Stock, Struck, Take, Taken, VERSION, Wanted, Weapon, Weather, Welcome, Wounded, Zone,
};
use crate::wire::{Angle, Shape};

type Catalog = Vec<(u8, String, Shape)>;

pub fn module() -> String {
    let (client, server) = (ClientMessage::catalog(), ServerMessage::catalog());
    let mut plain = BTreeSet::from(["createDecoder", "createEncoder"]);
    let mut declared = BTreeSet::new();
    let mut declarations = String::new();
    for (_, _, shape) in client.iter().chain(&server) {
        declare(shape, &mut plain, &mut declared, &mut declarations);
    }
    let imports = Vec::from_iter(plain).join(", ");
    let (client, server) = (table(&client), table(&server));
    format!(
        "// Создано из server/src/protocol.rs командой cargo run --bin protocol, руками не править.\n\
         import {{ {imports} }} from './wire.ts';\n\
         import type {{ MessageOf, ValueOf }} from './wire.ts';\n\n\
         export const VERSION = {VERSION};\n\n\
         {declarations}\n\
         const CLIENT = {client};\n\
         const SERVER = {server};\n\n\
         export type ClientMessage = MessageOf<typeof CLIENT>;\n\
         export type ServerMessage = MessageOf<typeof SERVER>;\n\n\
         export const encode = createEncoder(CLIENT);\n\
         export const decode = createDecoder(SERVER);\n"
    )
}

fn table(catalog: &Catalog) -> String {
    let rows = catalog
        .iter()
        .map(|(code, name, shape)| format!("  {name}: [{code}, {}],\n", reference(shape)));
    format!("{{\n{}}} as const", rows.collect::<String>())
}

fn reference(shape: &Shape) -> String {
    match shape {
        Shape::Plain(name) => (*name).into(),
        Shape::List(item) => format!("list({})", reference(item)),
        Shape::Choice { name, .. } | Shape::Record { name, .. } => (*name).into(),
    }
}

fn declare(shape: &Shape, plain: &mut BTreeSet<&'static str>, declared: &mut BTreeSet<&'static str>, out: &mut String) {
    match shape {
        Shape::Plain(name) => {
            plain.insert(name);
        }
        Shape::List(item) => {
            plain.insert("list");
            declare(item, plain, declared, out);
        }
        Shape::Choice { name, options } => {
            plain.insert("choice");
            if declared.insert(name) {
                let options = Vec::from_iter(options.iter().map(|option| format!("'{option}'"))).join(", ");
                let _ = writeln!(
                    out,
                    "const {name} = choice([{options}]);\nexport type {name} = ValueOf<typeof {name}>;"
                );
            }
        }
        Shape::Record { name, fields } => {
            plain.insert("record");
            for (_, field) in fields {
                declare(field, plain, declared, out);
            }
            if declared.insert(name) {
                let fields = fields.iter().map(|(field, shape)| match reference(shape) {
                    same if same == *field => same,
                    other => format!("{field}: {other}"),
                });
                let _ = writeln!(
                    out,
                    "const {name} = record({{ {} }});\nexport type {name} = ValueOf<typeof {name}>;",
                    Vec::from_iter(fields).join(", ")
                );
            }
        }
    }
}

pub fn examples() -> String {
    let motion = Motion {
        at: 1234.5,
        mode: Mode::Car,
        stance: Stance::Slide,
        weapon: Weapon::Pistol,
        x: -1520.25,
        y: 880.5,
        height: 1.75,
        yaw: Angle(1.5),
        pitch: Angle(-0.25),
        vx: 12.5,
        vy: -3.0,
        spin: 0.125,
    };
    let person = Person {
        id: 300,
        name: "Ёжик 🦔".into(),
        bot: true,
        kills: 4,
    };
    let rays = vec![Ray {
        x: 1.5,
        y: -2.5,
        height: 1.25,
        target: 9,
        officer: 2,
    }];
    let officers = vec![Officer {
        number: 5,
        health: 60,
        motion: motion.clone(),
    }];
    let scene = Scene {
        daytime: Daytime::White,
        weather: Weather::Storm,
        flooded: true,
        raised: false,
    };
    let city = City {
        by: 3,
        scene: scene.clone(),
        salute: 1500.5,
    };
    let taken = Taken {
        column: 1994,
        row: 1996,
        by: 3,
        until: 180_000.5,
    };
    let circle = |x, radius| Circle { x, y: 40.0, radius };
    let round = Round {
        phase: Phase::Flight,
        until: 90_000.5,
        place: "Сенная".into(),
        camp: circle(10.0, 30.0),
        flight: Flight {
            x: -900.0,
            y: 50.0,
            height: 320.0,
            vx: 45.0,
            vy: -2.0,
            since: 40_000.5,
            until: 80_000.5,
        },
        zone: Zone {
            stage: 1,
            from: circle(0.0, 600.0),
            to: circle(20.0, 350.0),
            since: 100_000.5,
            until: 150_000.5,
            harm: 3,
        },
        fighters: 20,
        left: 17,
        waiting: 2,
    };
    let parked = Parked {
        number: 4,
        x: 12.5,
        y: -8.0,
        height: 0.25,
        yaw: Angle(1.5),
        driver: 300,
    };
    let pack = Pack {
        weapons: vec![Weapon::Scar, Weapon::Pistol],
        kits: 2,
        modules: vec![Module::Suppressor, Module::Long],
    };
    let bag = Bag {
        number: 513,
        pack: pack.clone(),
        x: 12.5,
        y: -8.0,
        height: 0.25,
    };
    let rope = Rope {
        held: true,
        x: 12.5,
        y: -8.0,
        height: 21.5,
    };
    let lines = [
        ("ready", ClientMessage::Ready(Ready { ready: true }).encode()),
        ("finish", ClientMessage::Finish(Finish {}).encode()),
        ("board", ClientMessage::Board(Board { number: 4 }).encode()),
        (
            "park",
            ClientMessage::Park(Park {
                x: 12.5,
                y: -8.0,
                height: 0.25,
                yaw: Angle(1.5),
            })
            .encode(),
        ),
        ("mount", ClientMessage::Mount(Mount { number: 7 }).encode()),
        (
            "dismount",
            ClientMessage::Dismount(Park {
                x: 3.5,
                y: -4.0,
                height: 0.5,
                yaw: Angle(-1.0),
            })
            .encode(),
        ),
        ("heal", ClientMessage::Heal(Heal { amount: 50 }).encode()),
        (
            "lift",
            ClientMessage::Lift(Lift {
                number: 513,
                pack: pack.clone(),
                left: Weapon::Mp9,
            })
            .encode(),
        ),
        ("pack", ClientMessage::Pack(pack.clone()).encode()),
        (
            "lifted",
            ServerMessage::Lifted(Lifted {
                number: 513,
                by: 300,
                pack: pack.clone(),
                left: Weapon::Mp9,
            })
            .encode(),
        ),
        ("round", ServerMessage::Round(round).encode()),
        (
            "placed",
            ServerMessage::Placed(Placed {
                id: 300,
                place: 1,
                kills: 6,
            })
            .encode(),
        ),
        (
            "cars",
            ServerMessage::Cars(Cars {
                cars: vec![parked.clone()],
            })
            .encode(),
        ),
        (
            "scooters",
            ServerMessage::Scooters(Scooters {
                scooters: vec![Scooter {
                    place: parked,
                    charge: 420.5,
                }],
            })
            .encode(),
        ),
        ("bags", ServerMessage::Bags(Bags { bags: vec![bag] }).encode()),
        (
            "crates",
            ServerMessage::Crates(Crates {
                crates: vec![Stock {
                    number: 7,
                    cell: Take {
                        column: 1994,
                        row: 1996,
                    },
                    pack: pack.clone(),
                }],
            })
            .encode(),
        ),
        ("healed", ServerMessage::Healed(Healed { left: 90 }).encode()),
        (
            "hello",
            ClientMessage::Hello(Hello {
                version: 1,
                name: "Никита".into(),
                game: Game::Battle,
                ticket: "7f".into(),
            })
            .encode(),
        ),
        ("move", ClientMessage::Move(motion.clone()).encode()),
        ("ping", ClientMessage::Ping(Ping { stamp: 1e12 }).encode()),
        (
            "shoot",
            ClientMessage::Shoot(Shot {
                weapon: Weapon::Shotgun,
                caliber: Caliber::Own,
                barrel: Barrel::Usual,
                quiet: false,
                rays: rays.clone(),
            })
            .encode(),
        ),
        ("rope", ClientMessage::Rope(rope.clone()).encode()),
        ("roped", ServerMessage::Roped(Roped { id: 300, rope }).encode()),
        ("harm", ClientMessage::Harm(Harm { left: 70 }).encode()),
        ("change", ClientMessage::Change(Change { scene, salute: true }).encode()),
        (
            "police",
            ClientMessage::Police(Force {
                officers: officers.clone(),
            })
            .encode(),
        ),
        (
            "reply",
            ClientMessage::Reply(Reply {
                number: 5,
                ray: rays[0].clone(),
            })
            .encode(),
        ),
        ("patrol", ServerMessage::Police(Patrol { id: 3, officers }).encode()),
        (
            "replied",
            ServerMessage::Replied(Replied {
                id: 3,
                number: 5,
                ray: rays[0].clone(),
            })
            .encode(),
        ),
        (
            "wounded",
            ServerMessage::Wounded(Wounded {
                by: 3,
                number: 5,
                damage: 16,
            })
            .encode(),
        ),
        (
            "ram",
            ClientMessage::Ram(Ram {
                car: 21,
                target: 300,
                officer: 22,
                x: 4.5,
                y: -8.0,
                spin: 0.25,
            })
            .encode(),
        ),
        (
            "rammed",
            ServerMessage::Rammed(Rammed {
                by: 300,
                car: 21,
                target: 4,
                officer: 22,
                x: 4.5,
                y: -8.0,
                spin: 0.25,
            })
            .encode(),
        ),
        ("wanted", ClientMessage::Wanted(Wanted { stars: 3 }).encode()),
        (
            "take",
            ClientMessage::Take(Take {
                column: 1994,
                row: 1996,
            })
            .encode(),
        ),
        ("taken", ServerMessage::Taken(taken.clone()).encode()),
        ("city", ServerMessage::City(city.clone()).encode()),
        (
            "fired",
            ServerMessage::Fired(Fired {
                id: 3,
                weapon: Weapon::Rifle,
                caliber: Caliber::Own,
                quiet: true,
                rays,
            })
            .encode(),
        ),
        ("struck", ServerMessage::Struck(Struck { by: 3, left: 84 }).encode()),
        (
            "died",
            ServerMessage::Died(Died {
                id: 9,
                by: 3,
                weapon: Weapon::Rifle,
            })
            .encode(),
        ),
        (
            "welcome",
            ServerMessage::Welcome(Welcome {
                id: 2,
                time: 99.5,
                tick: 50,
                back: true,
                people: vec![person.clone()],
                city: vec![city],
                crates: vec![taken],
            })
            .encode(),
        ),
        ("joined", ServerMessage::Joined(person).encode()),
        ("left", ServerMessage::Left(Left { id: 300 }).encode()),
        (
            "snapshot",
            ServerMessage::Snapshot(Snapshot {
                time: 2000.0,
                neighbors: vec![Neighbor {
                    id: 9,
                    health: 40,
                    stars: 3,
                    motion,
                }],
            })
            .encode(),
        ),
        (
            "overview",
            ServerMessage::Overview(Overview {
                dots: vec![Dot {
                    id: 1,
                    mode: Mode::Walk,
                    x: 1.0,
                    y: -2.0,
                }],
            })
            .encode(),
        ),
        ("pong", ServerMessage::Pong(Pong { stamp: 1.0, time: 2.0 }).encode()),
        (
            "refused",
            ServerMessage::Refused(Refused { reason: Reason::Full }).encode(),
        ),
    ];
    let rows = lines.map(|(name, bytes)| {
        let hex = bytes.iter().map(|byte| format!("{byte:02x}")).collect::<String>();
        format!("  \"{name}\": \"{hex}\"")
    });
    format!("{{\n{}\n}}\n", rows.join(",\n"))
}

pub const MODULE_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../client/src/net/protocol.ts");
pub const EXAMPLES_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../client/tests/golden/net-protocol.json");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn browser_files_match_the_protocol() {
        for (path, expected) in [(MODULE_PATH, module()), (EXAMPLES_PATH, examples())] {
            let actual = std::fs::read_to_string(path).unwrap_or_default();
            assert!(actual == expected, "{path} устарел, запустите cargo run --bin protocol");
        }
    }
}
