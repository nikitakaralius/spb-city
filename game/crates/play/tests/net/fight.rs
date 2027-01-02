//! Перестрелка между играми: те же случаи, что в `client/tests/net/fight.test.ts`.

use play::kill::Kill;
use play::net::Movement;
use play::net::fight::{Fight, FightEvent, FightScene};
use play::net::figures::Figures;
use play::net::guest_cars::{GuestCars, player_look};
use play::net::guests::person_of;
use play::net::officers::Officers;
use play::net::peers::Peers;
use play::net::protocol::*;
use play::net::rams::CarOwner;
use play::net::report::ReportedOfficer;
use play::police::patrol::PoliceShot;
use play::police::wanted::Crime;
use play::shots::{Hit, PersonId, Surface, Target, TargetKind};
use play::weapon::far_shot::Listener;
use play::weapon::gun::ShotReport;
use play::weapon::names::WeaponName;
use shared::math::Vec3;
use shared::random::SeededRandom;
use std::cell::RefCell;
use world::physics::driving::Crew;
use world::physics::standing::StandingCars;

use crate::officers::EAR;
use crate::support::{person, snapshot, welcome};
use crate::town::{Note, Town};

const OWN: u16 = 1;
const WALKER: u16 = 2;
const DRIVER: u16 = 3;
const OWN_COP: PersonId = PersonId(77);
const FOREIGN_COP: CarOwner = CarOwner { target: WALKER, officer: 4 };

struct Stand {
    fight: Fight,
    town: Town,
    random: SeededRandom,
    peers: Peers,
    officers: Officers,
    standing: RefCell<StandingCars>,
    cars: GuestCars,
}

impl Stand {
    fn new() -> Self {
        let at = |mode, x, y| Movement { mode, x, y, ..Movement::STILL };
        let mut peers = Peers::default();
        peers.receive(&welcome(OWN, vec![person(WALKER, "Аня"), person(DRIVER, "Боря")]));
        let driver = at(Mode::Car, 5.0, 20.0);
        peers.receive(&snapshot(0.0, &[(WALKER, 100, 0, at(Mode::Walk, 0.0, 20.0)), (DRIVER, 100, 0, driver)]));
        peers.step(0.0, 0.0);
        let (mut standing, mut cars, mut officers) = (StandingCars::default(), GuestCars::default(), Officers::default());
        cars.show(&mut standing, &[(CarOwner { target: DRIVER, officer: 0 }, driver, player_look(DRIVER, &Crew::default()))]);
        let cop = Officer { number: 4, health: 100, motion: Motion::from(&at(Mode::Walk, 0.0, 30.0)) };
        officers.receive(&Patrol { id: WALKER, officers: vec![cop] }, 0.0);
        let standing = RefCell::new(standing);
        officers.step(&standing, &Town::default(), EAR, [0.0, 0.0], 0.0);
        let random = SeededRandom::new(1);
        Self { fight: Fight::default(), town: Town::default(), random, peers, officers, standing, cars }
    }

    fn act<R>(&mut self, act: impl FnOnce(&mut Fight, &mut FightScene) -> R) -> R {
        let own = ReportedOfficer { number: 2, health: 100, place: Movement::STILL };
        let mut scene = FightScene {
            city: &mut self.town,
            random: &mut self.random,
            listener: Listener { x: 0.0, y: 0.0, eye_height: 1.72, yaw: 0.0 },
            peers: &mut self.peers,
            figures: &Figures::default(),
            cars: &self.cars,
            yard: &self.standing,
            crew: &Crew::default(),
            officers: &mut self.officers,
            own_force: &[own],
            own_officer: &|id| (id == OWN_COP).then_some(2),
            now: 0.0,
        };
        act(&mut self.fight, &mut scene)
    }

    fn receive(&mut self, message: &ServerMessage) -> Vec<FightEvent> {
        self.act(|fight, scene| fight.receive(message, scene))
    }

    fn sounds(&self) -> usize {
        self.town.notes.iter().filter(|note| **note == Note::Text("sound".to_owned())).count()
    }
}

fn hit(surface: Option<Surface>, point: Vec3, target: Option<(TargetKind, PersonId)>) -> Hit {
    let target = target.map(|(kind, id)| Target { id, kind, x: 0.0, z: 0.0, bottom: 0.0, height: 1.8, is_down: false, is_grazed: false });
    Hit { surface, distance: 20.0, point, body: None, target }
}

fn guest(owner: CarOwner, point: Vec3) -> Hit {
    hit(Some(Surface::Person), point, Some((TargetKind::Player { is_metal: false }, person_of(owner))))
}

fn report(name: WeaponName, hits: Vec<Hit>) -> ShotReport {
    ShotReport { name, hits, is_quiet: false, caliber: None, barrel: None }
}

fn ray(x: f32, y: f32, target: u16) -> Ray {
    Ray { x, y, height: 1.0, target, officer: 0 }
}

fn fired(id: u16, weapon: Weapon, rays: Vec<Ray>) -> ServerMessage {
    ServerMessage::Fired(Fired { id, weapon, caliber: Caliber::Own, quiet: false, rays })
}

fn sent_rays(events: &[FightEvent]) -> Vec<Ray> {
    let shot = events.iter().find_map(|event| if let FightEvent::Send(ClientMessage::Shoot(shot)) = event { Some(shot) } else { None });
    shot.unwrap().rays.clone()
}

fn tracers(events: &[FightEvent]) -> usize {
    events.iter().map(|event| if let FightEvent::Tracers(lines) = event { lines.len() } else { 0 }).sum()
}

#[test]
fn shot_player_car_passerby_and_wall_names_only_players() {
    // Arrange
    let mut stand = Stand::new();
    let point = |x: f64| Vec3::new(x, 1.0, -20.0);
    let hits = vec![
        guest(CarOwner { target: WALKER, officer: 0 }, point(0.0)),
        hit(Some(Surface::Metal), point(5.0), None),
        hit(Some(Surface::Metal), point(9.0), None),
        hit(Some(Surface::Person), point(1.0), Some((TargetKind::Crowd, PersonId(5)))),
        hit(None, point(2.0), None),
    ];

    // Act
    let events = stand.act(|fight, scene| fight.shot(&report(WeaponName::Shotgun, hits), scene));

    // Assert
    let rays = sent_rays(&events);
    assert_eq!(rays.iter().map(|ray| ray.target).collect::<Vec<_>>(), [WALKER, DRIVER, 0, 0, 0]);
    assert_eq!(rays[0], ray(0.0, 20.0, WALKER));
    assert_eq!(stand.fight.screen.mark(), (1.0, false));
}

#[test]
fn fired_stranger_shoots_is_seen_heard_and_leaves_marks() {
    // Arrange
    let mut stand = Stand::new();
    let puffs = |stand: &Stand| stand.town.notes.iter().filter(|note| **note == Note::Text("emit".to_owned())).count();

    // Act
    let missed = stand.receive(&fired(WALKER, Weapon::Shotgun, vec![ray(0.0, 1.0, OWN)]));
    let without_marks = puffs(&stand);
    let events = stand.receive(&fired(WALKER, Weapon::Shotgun, vec![ray(0.0, 1.0, 0), ray(0.0, 1.0, OWN), ray(0.0, 1.0, WALKER)]));

    // Assert
    assert_eq!((tracers(&missed), tracers(&events)), (1, 3));
    assert_eq!(stand.sounds(), 2);
    assert!(puffs(&stand) > 2 * without_marks);
}

#[test]
fn fired_shooter_out_of_sight_is_ignored() {
    // Arrange
    let mut stand = Stand::new();

    // Act
    let events = stand.receive(&fired(77, Weapon::Rifle, vec![ray(0.0, 1.0, 0)]));

    // Assert
    assert!(events.is_empty() && stand.town.notes.is_empty());
}

#[test]
fn shot_foreign_and_own_officers_names_owner_and_number() {
    // Arrange
    let mut stand = Stand::new();
    let point = Vec3::new(0.0, 1.0, -20.0);
    let hits = vec![guest(FOREIGN_COP, point), hit(Some(Surface::Person), point, Some((TargetKind::Scene, OWN_COP)))];

    // Act
    let events = stand.act(|fight, scene| fight.shot(&report(WeaponName::Shotgun, hits), scene));
    let dead = Officer { number: 4, health: 0, motion: Motion::from(&Movement::STILL) };
    let killed = stand.officers.receive(&Patrol { id: WALKER, officers: vec![dead] }, 100.0);

    // Assert
    assert_eq!(sent_rays(&events).iter().map(|ray| (ray.target, ray.officer)).collect::<Vec<_>>(), [(WALKER, 4), (OWN, 2)]);
    assert_eq!(events.iter().filter(|event| **event == FightEvent::Accuse(Crime::Wounded)).count(), 1);
    assert_eq!(killed, 1);
}

#[test]
fn replied_foreign_officer_is_seen_heard_and_hurts_only_this_player() {
    // Arrange
    let mut stand = Stand::new();
    let replied = |number, target| ServerMessage::Replied(Replied { id: WALKER, number, ray: ray(0.0, 20.0, target) });

    // Act
    let [seen, unknown, at_me] = [replied(4, WALKER), replied(9, WALKER), replied(4, OWN)].map(|message| stand.receive(&message));

    // Assert
    assert_eq!((tracers(&seen), seen.len(), unknown.len(), stand.sounds()), (1, 1, 0, 2));
    assert_eq!(at_me.last(), Some(&FightEvent::HitByPolice { from: [0.0, 30.0] }));
}

#[test]
fn officer_shot_tells_server_whom_it_hit() {
    for (is_lucky, rival, target) in [(true, Some(WALKER), WALKER), (true, None, OWN), (false, Some(WALKER), 0)] {
        // Arrange
        let mut stand = Stand::new();
        let shot = PoliceShot { number: 2, from: Vec3::new(0.0, 1.0, 0.0), to: Vec3::new(0.0, 1.0, -20.0), is_lucky, rival };

        // Act
        let event = stand.act(|fight, scene| fight.officer_shot(&shot, scene));

        // Assert
        assert_eq!(event, FightEvent::Send(ClientMessage::Reply(Reply { number: 2, ray: ray(0.0, 20.0, target) })));
    }
}

#[test]
fn wounded_own_officer_by_other_player_passes_damage_and_place() {
    // Arrange
    let mut stand = Stand::new();

    // Act
    let events = stand.receive(&ServerMessage::Wounded(Wounded { by: WALKER, number: 2, damage: 16 }));

    // Assert
    assert_eq!(events, [FightEvent::OfficerWounded { number: 2, damage: 16, from: [0.0, 20.0] }]);
}

#[test]
fn struck_by_player_shows_where_from_and_by_circle_hurts_softly() {
    // Arrange
    let mut stand = Stand::new();

    // Act
    let [by_player, by_circle] = [(WALKER, 40), (0, 90)].map(|(by, left)| stand.receive(&ServerMessage::Struck(Struck { by, left })));

    // Assert
    let (player, circle) = ("Убил игрок Аня".to_owned(), "Снаружи круга".to_owned());
    assert_eq!(by_player, [FightEvent::Struck { left: 40, cause: player, is_soft: false, from: Some([0.0, 20.0]) }]);
    assert_eq!(by_circle, [FightEvent::Struck { left: 90, cause: circle, is_soft: true, from: None }]);
}

fn died(id: u16, by: u16) -> ServerMessage {
    ServerMessage::Died(Died { id, by, weapon: Weapon::Rifle })
}

#[test]
fn died_own_and_others_counts_own_and_tells_everyone() {
    // Arrange
    let mut stand = Stand::new();

    // Act
    stand.receive(&died(WALKER, OWN));
    stand.receive(&died(DRIVER, WALKER));

    // Assert
    let lines: Vec<String> = stand.fight.screen.lines().map(|line| format!("{}{}", line.killer, line.victim)).collect();
    assert_eq!((stand.fight.kills, lines), (1, vec!["ТыАня".to_owned(), "АняБоря".to_owned()]));
    assert!(stand.fight.screen.mark().1);
}

#[test]
fn died_by_circle_or_by_themselves_is_not_counted_as_kill() {
    for by in [0, OWN] {
        // Arrange
        let mut stand = Stand::new();

        // Act
        let events = stand.receive(&died(OWN, by));

        // Assert
        let weapons: Vec<_> = stand.fight.screen.lines().map(|line| (line.killer.as_str(), line.weapon)).collect();
        assert_eq!((stand.fight.kills, events.len(), weapons), (0, 0, vec![("Ты выбываешь", None)]));
    }
}

#[test]
fn died_after_own_shot_to_head_tells_who_and_how() {
    // Arrange
    let mut stand = Stand::new();
    let hits = vec![guest(CarOwner { target: WALKER, officer: 0 }, Vec3::new(0.0, 1.7, -20.0))];
    stand.act(|fight, scene| fight.shot(&report(WeaponName::Rifle, hits), scene));

    // Act
    let events = [stand.receive(&died(WALKER, OWN)), stand.receive(&died(DRIVER, WALKER))].concat();

    // Assert
    assert_eq!(events, [FightEvent::Kill(Kill { name: "Аня".to_owned(), is_officer: false, is_head: true, distance: 20.0 })]);
}
