//! Полиция других игроков: отпечаток из `game/tools/net-reference.ts` и случаи из `client/tests/net/officers.test.ts`.

use play::net::Movement;
use play::net::officers::Officers;
use play::net::protocol::{Mode, Motion, Officer, Patrol, ServerMessage, Weapon};
use play::net::rams::CarOwner;
use play::people::{Guest, Target, Who};
use play::police::chase::Ear;
use std::cell::RefCell;
use world::physics::standing::StandingCars;
use world::traffic::models::VehicleKind;

use crate::support::{Wanderer, matches_reference};
use crate::town::Town;

pub const EAR: Ear = Ear { x: 0.0, y: 0.0, yaw: 0.0 };
/// Ниже этого фигуры ждут под землёй.
const DOWN: f64 = -10.0;

const OWNER: u16 = 7;
const COP: CarOwner = CarOwner { target: OWNER, officer: 3 };

fn officer(number: u8, at: f64, mode: Mode, health: u8) -> Officer {
    let place = Movement { at, mode, weapon: Weapon::Pistol, x: 5.0, y: 10.0, ..Movement::STILL };
    Officer { number, health, motion: Motion::from(&place) }
}

struct Stand {
    officers: Officers,
    standing: RefCell<StandingCars>,
    now: f64,
    sirens: usize,
    killed: usize,
}

impl Stand {
    fn new() -> Self {
        Self { officers: Officers::default(), standing: RefCell::default(), now: 1000.0, sirens: 0, killed: 0 }
    }

    fn send(&mut self, officers: Vec<Officer>) {
        self.killed += self.officers.receive(&Patrol { id: OWNER, officers }, self.now);
    }

    fn run(&mut self, seconds: f64) {
        for _ in 0..(seconds * 20.0) as usize {
            self.now += 50.0;
            self.sirens += usize::from(self.officers.step(&self.standing, &Town::default(), EAR, [self.now; 2], 0.05).siren.is_some());
        }
    }

    fn cars(&self) -> usize {
        self.standing.borrow().iter().count()
    }
}

#[test]
fn receive_foot_officer_is_seen_and_can_be_shot() {
    // Arrange
    let mut stand = Stand::new();

    // Act
    stand.send(vec![officer(3, 1000.0, Mode::Walk, 100)]);
    stand.run(0.5);

    // Assert
    let targets: Vec<_> = stand.officers.targets().iter().map(|one| (one.who, one.body.x, one.body.z)).collect();
    let cop = Who::Player(Guest { id: OWNER.into(), officer: 3, ..Guest::default() });
    assert_eq!(targets, [(cop, 5.0, -10.0)]);
    assert!(stand.officers.place(COP).is_some_and(|place| place.x == 5.0) && stand.officers.muzzle(COP).is_some());
}

#[test]
fn receive_officer_lies_down_is_no_longer_target() {
    // Arrange
    let mut stand = Stand::new();
    stand.send(vec![officer(3, 1000.0, Mode::Walk, 100)]);
    stand.run(0.2);

    // Act
    stand.send(vec![officer(3, 1200.0, Mode::Walk, 0)]);
    stand.run(0.5);

    // Assert
    assert!(stand.officers.targets().is_empty() && stand.officers.place(COP).is_some());
}

#[test]
fn receive_police_car_stands_among_cars_with_siren_and_lights() {
    // Arrange
    let mut stand = Stand::new();

    // Act
    stand.send(vec![officer(20, 1000.0, Mode::Car, 100)]);
    stand.run(0.5);

    // Assert
    let kinds: Vec<_> = stand.standing.borrow().iter().map(|(_, car)| (car.kind, car.is_foreign)).collect();
    assert!(kinds == [(Some(VehicleKind::PoliceSedan), true)] || kinds == [(Some(VehicleKind::PoliceCrossover), true)], "{kinds:?}");
    assert!(stand.sirens > 0 && stand.officers.targets().is_empty());
    assert_eq!(stand.officers.lights(EAR), Some([[5.0, -10.0]; 2]));
}

type Way = fn(&mut Stand);

#[test]
fn receive_any_way_to_leave_removes_police() {
    let ways: [(&str, Way); 4] = [
        ("пустой список", |stand| stand.send(Vec::new())),
        ("хозяин вышел", |stand| stand.officers.forget(OWNER)),
        ("связь пропала", |stand| stand.officers.clear()),
        ("долго молчит", |stand| stand.run(2.0)),
    ];
    for (name, leave) in ways {
        // Arrange
        let mut stand = Stand::new();
        stand.send(vec![officer(3, 1000.0, Mode::Walk, 100), officer(20, 1000.0, Mode::Car, 100)]);
        stand.run(0.3);
        assert_eq!((stand.officers.targets().len(), stand.cars()), (1, 1), "{name}");

        // Act
        leave(&mut stand);
        stand.run(0.1);

        // Assert
        assert_eq!((stand.officers.targets().len(), stand.cars()), (0, 0), "{name}");
    }
}

#[test]
fn receive_officer_dies_is_counted_only_after_own_shot() {
    for (has_hit, killed) in [(true, 1), (false, 0)] {
        // Arrange
        let mut stand = Stand::new();
        stand.send(vec![officer(3, 1000.0, Mode::Walk, 100)]);

        // Act
        if has_hit {
            stand.officers.hit(COP, stand.now);
        }
        stand.send(vec![officer(3, 1100.0, Mode::Walk, 0)]);
        stand.send(vec![officer(3, 1200.0, Mode::Walk, 0)]);

        // Assert
        assert_eq!(stand.killed, killed);
    }
}

#[test]
fn officers_random_patrol_matches_old_game() {
    matches_reference("officers", &["officers"], |_, digest, dice| {
        let (mut officers, standing) = (Officers::default(), RefCell::<StandingCars>::default());
        let mut cops = [1_u8, 2, 3, 17].map(|number| (number, Wanderer::new(&[Mode::Walk])));
        let (mut now, mut falls) = (1000.0, 0);
        for i in 0..400 {
            if i == 0 || dice.below(3) == 0 {
                let list = cops.iter_mut().map(|(number, wanderer)| {
                    let health = if i % 90 < 60 || *number > 2 { 80 } else { 0 };
                    Officer { number: *number, health, motion: Motion::from(&wanderer.go(dice)) }
                });
                let sent = ServerMessage::Police(Patrol { id: 7, officers: list.collect() }).encode();
                let Ok(ServerMessage::Police(patrol)) = ServerMessage::decode(&sent) else { panic!("другое сообщение") };
                officers.receive(&patrol, now);
            }
            if dice.below(15) == 0 {
                officers.recoil(CarOwner { target: 7, officer: 1 });
            }
            let dt = dice.between(0.0, 0.05);
            now += dt * 1000.0;
            if i == 0 {
                officers.step(&standing, &Town::default(), EAR, [now, now], 0.0);
            }
            falls += officers.step(&standing, &Town::default(), EAR, [now, now], dt).fallen.len();
            for (slot, man) in officers.troupe.stage.people().iter().enumerate().filter(|(_, man)| man.figure.y > DOWN) {
                digest.numbers(&[slot as f64]);
                man.figure.bones.iter().for_each(|bone| _ = digest.numbers(&bone.elements));
            }
            for Target { who, body, .. } in officers.targets() {
                let Who::Player(guest) = who else { panic!("это свой житель") };
                digest.numbers(&[guest.id.into(), body.x, body.z, body.bottom, body.height, body.radius]);
            }
            for (number, _) in &cops {
                let muzzle = officers.muzzle(CarOwner { target: 7, officer: *number });
                digest.numbers(&muzzle.map(|point| point.to_array().to_vec()).unwrap_or_default());
            }
            digest.numbers(&[falls as f64]);
        }
    });
}
