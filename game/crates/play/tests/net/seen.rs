//! Что видно и слышно про других: те же случаи, что в `client/tests/net`.

use play::net::Movement;
use play::net::peers::{Peer, Peers};
use play::net::pilot::{CarPlace, Glider, PilotWatch, PlayerView};
use play::net::protocol::*;
use play::net::rams::{CarOwner, Rams};
use play::net::report::{ForceReport, OwnReport, ReportedOfficer};
use play::net::ropes::Ropes;
use play::net::roster::Roster;
use play::net::screen::{Connection, FightScreen, KillLine, Status, labels, map_marks};
use play::net::secrecy::Secrecy;
use play::net::slides::Slides;
use play::net::track::Push;
use shared::math::{Mat4, Vec3};
use shared::motion::{PlayerMode, Stance as SharedStance};
use shared::view::CameraMatrices;

use crate::support::{person, snapshot, welcome};

fn at(x: f64, y: f64) -> Movement {
    Movement { x, y, ..Movement::STILL }
}

/// Игрок 1 в игре, остальные стоят на своих местах.
fn peers_at(places: &[(u16, f64, f64)]) -> Peers {
    let mut peers = Peers::default();
    peers.receive(&welcome(1, Vec::new()));
    let neighbors: Vec<_> = places.iter().map(|&(id, x, y)| (id, 100, 0, at(x, y))).collect();
    peers.receive(&snapshot(0.0, &neighbors));
    let dot = |&(id, x, y): &(u16, f64, f64)| Dot { id, mode: Mode::Walk, x: x as f32, y: y as f32 };
    peers.receive(&ServerMessage::Overview(Overview { dots: places.iter().map(dot).collect() }));
    peers.step(0.0, 0.0);
    peers
}

fn round(phase: Phase) -> ServerMessage {
    let circle = Circle { x: 0.0, y: 0.0, radius: 1.0 };
    let flight = Flight { x: 0.0, y: 0.0, height: 0.0, vx: 0.0, vy: 0.0, since: 0.0, until: 0.0 };
    let zone = Zone { stage: 0, from: circle.clone(), to: circle.clone(), since: 0.0, until: 0.0, harm: 0 };
    ServerMessage::Round(Round { phase, until: 0.0, place: String::new(), camp: circle, flight, zone, fighters: 0, left: 0, waiting: 0 })
}

fn placed(id: u16, place: u8, kills: u8) -> ServerMessage {
    ServerMessage::Placed(Placed { id, place, kills })
}

fn joined(id: u16, name: &str, bot: bool) -> ServerMessage {
    ServerMessage::Joined(Person { bot, ..person(id, name) })
}

const SPOTS: [(u16, f64, f64); 3] = [(2, 40.0, 0.0), (3, 400.0, 0.0), (4, 10.0, 0.0)];

fn secrecy_in(phase: Phase) -> Secrecy {
    let mut secrecy = Secrecy::new(true);
    secrecy.receive(&welcome(1, Vec::new()), Some(1));
    secrecy.receive(&round(phase), Some(1));
    secrecy
}

fn ids_of(secrecy: &Secrecy, now: f64) -> Vec<u16> {
    secrecy.marks(&peers_at(&SPOTS), [0.0, 0.0], now).iter().map(|mark| mark.id).collect()
}

#[test]
fn marks_in_city_show_everyone() {
    let secrecy = Secrecy::new(false);
    assert_eq!((ids_of(&secrecy, 0.0), secrecy.is_open()), (vec![2, 3, 4], true));
}

#[test]
fn marks_in_fight_show_only_recent_shooters_nearby() {
    // Arrange
    let mut secrecy = secrecy_in(Phase::Fight);
    secrecy.heard(2, 1000.0);
    secrecy.heard(3, 1000.0);

    // Act
    let seen = [ids_of(&secrecy, 2500.0), ids_of(&secrecy, 3500.0)];

    // Assert
    assert_eq!((seen, secrecy.is_open()), ([vec![2], vec![]], false));
}

#[test]
fn marks_when_player_is_out_show_everyone_until_next_round() {
    // Arrange
    let mut secrecy = secrecy_in(Phase::Fight);
    secrecy.receive(&placed(2, 9, 0), Some(1));
    let before = secrecy.is_open();

    // Act
    secrecy.receive(&placed(1, 8, 0), Some(1));
    let watching = ids_of(&secrecy, 0.0);
    secrecy.receive(&welcome(1, Vec::new()), Some(1));
    secrecy.receive(&round(Phase::Fight), Some(1));

    // Assert
    assert_eq!((before, watching, secrecy.is_open()), (false, vec![2, 3, 4], false));
}

#[test]
fn marks_while_gathering_skip_those_who_only_watch() {
    // Arrange
    let mut peers = peers_at(&[]);
    let dot = |id, mode| Dot { id, mode, x: 0.0, y: 0.0 };
    peers.receive(&ServerMessage::Overview(Overview { dots: vec![dot(1, Mode::Walk), dot(2, Mode::Walk), dot(9, Mode::Plane)] }));

    // Act
    let marks = secrecy_in(Phase::Gathering).marks(&peers, [0.0, 0.0], 0.0);

    // Assert
    assert_eq!(marks.iter().map(|mark| mark.id).collect::<Vec<_>>(), [2]);
}

fn roster(is_battle: bool, nickname: &str) -> Roster {
    let mut roster = Roster::new(is_battle, nickname.to_owned());
    roster.receive(&welcome(1, vec![person(2, "Аня")]));
    roster
}

fn names_of(roster: &Roster) -> Vec<Vec<String>> {
    let names = |group: &play::net::roster::RosterGroup| {
        [group.title.to_owned()].into_iter().chain(group.members.iter().map(|member| member.name.clone())).collect()
    };
    roster.table().groups.iter().map(names).collect()
}

#[test]
fn table_battle_with_bots_keeps_people_and_bots_apart() {
    // Arrange
    let mut roster = roster(true, "Боря");

    // Act
    for message in [joined(3, "Витя", true), joined(4, "Галя", false), ServerMessage::Left(Left { id: 2 })] {
        roster.receive(&message);
    }

    // Assert
    assert_eq!(names_of(&roster), [vec!["Игроки", "Боря", "Галя"], vec!["Боты", "Витя"]]);
    assert_eq!(roster.people(), 2);
}

#[test]
fn table_deaths_in_battle_counts_kills_and_puts_defeated_last() {
    // Arrange
    let mut roster = roster(true, "Боря");
    let died = |id, by| ServerMessage::Died(Died { id, by, weapon: Weapon::Empty });

    // Act
    for message in [joined(3, "Витя", false), round(Phase::Fight), died(1, 3), placed(1, 3, 2), died(9, 9)] {
        roster.receive(&message);
    }

    // Assert
    let table = roster.table();
    let members: Vec<_> = table.groups[0].members.iter().map(|member| (member.name.as_str(), member.kills, member.is_out)).collect();
    assert!(table.is_scored);
    assert_eq!(members, [("Витя", 1, false), ("Аня", 0, false), ("Боря", 2, true)]);
}

#[test]
fn table_without_nickname_while_gathering_names_player_like_server_and_hides_kills() {
    let mut roster = roster(true, "");
    roster.receive(&round(Phase::Gathering));
    assert_eq!((names_of(&roster), roster.table().is_scored), (vec![vec!["Игроки".into(), "Игрок 1".into(), "Аня".into()]], false));
}

fn slider(id: u16, x: f64, stance: Stance, health: u8) -> Peer {
    let mut peers = Peers::default();
    peers.receive(&snapshot(0.0, &[(id, health, 0, Movement { stance, ..at(x, 0.0) })]));
    peers.step(0.0, 0.0).remove(0)
}

#[test]
fn slide_that_lasts_sounds_once_and_again_next_time() {
    // Arrange
    let mut slides = Slides::default();
    let frames = [(3.0, Stance::Slide), (4.0, Stance::Slide), (5.0, Stance::Crouch), (5.0, Stance::Slide)];

    // Act
    let heard: Vec<usize> = frames.iter().map(|&(x, stance)| slides.step(&[slider(2, x, stance, 100)], [0.0; 2], 0.0).len()).collect();

    // Assert
    assert_eq!(heard, [1, 0, 0, 1]);
}

#[test]
fn slide_place_sets_loudness_and_side() {
    // Arrange
    let peers = [(2, 3.0, 100), (3, -20.0, 100), (4, 90.0, 100), (5, 2.0, 0)].map(|(id, x, health)| slider(id, x, Stance::Slide, health));

    // Act
    let heard = Slides::default().step(&peers, [0.0; 2], 0.0);

    // Assert
    assert_eq!(heard.len(), 2);
    assert!(heard[0].loudness > 0.8 && heard[1].loudness < 0.2);
    assert_eq!([heard[0].pan, heard[1].pan], [0.8, -0.8]);
}

fn roped(held: bool) -> ServerMessage {
    ServerMessage::Roped(Roped { id: 7, rope: Rope { held, x: 120.0, y: 80.0, height: 25.0 } })
}

fn hooked(mode: Mode, health: u8) -> Peer {
    let mut peers = Peers::default();
    peers.receive(&snapshot(0.0, &[(7, health, 0, Movement { mode, height: 10.0, ..at(100.0, 50.0) })]));
    peers.step(0.0, 0.0).remove(0)
}

#[test]
fn rope_of_hooked_peer_goes_from_hand_to_anchor() {
    // Arrange
    let mut ropes = Ropes::default();
    ropes.receive(&roped(true), 0.0);

    // Act
    let lines = ropes.lines(&[hooked(Mode::Walk, 100)], 100.0);

    // Assert
    assert_eq!(lines[0][1], Vec3::new(120.0, 25.0, -80.0));
    assert!((lines[0][0] - Vec3::new(100.0, 11.0, -50.0)).length() < 0.5);
}

#[test]
fn rope_released_left_forgotten_dead_or_driving_is_gone() {
    // Arrange
    let held = || {
        let mut ropes = Ropes::default();
        ropes.receive(&roped(true), 0.0);
        ropes
    };
    let (mut released, mut left) = (held(), held());

    // Act
    released.receive(&roped(false), 50.0);
    left.receive(&ServerMessage::Left(Left { id: 7 }), 50.0);

    // Assert
    let walker = [hooked(Mode::Walk, 100)];
    assert!(released.lines(&walker, 100.0).is_empty() && left.lines(&walker, 100.0).is_empty() && held().lines(&walker, 5000.0).is_empty());
    assert!(held().lines(&[hooked(Mode::Walk, 0), hooked(Mode::Car, 100)], 100.0).is_empty());
}

fn player() -> PlayerView {
    PlayerView {
        mode: PlayerMode::Walk,
        stance: SharedStance::Stand,
        x: 10.0,
        y: 20.0,
        eye_height: 2.72,
        yaw: 1.0,
        pitch: 0.2,
        is_jet: false,
        car: CarPlace { x: 5.0, y: 6.0, height: 0.4, yaw: 0.0 },
        glider: None,
    }
}

fn tell(report: &mut OwnReport, player: &PlayerView, now: f64) -> Option<Movement> {
    report.report(&player.movement(Weapon::Empty), now, now + 1000.0)
}

#[test]
fn report_walking_tells_feet_height_and_speed() {
    // Arrange
    let (mut report, mut player) = (OwnReport::default(), player());

    // Act
    let first = tell(&mut report, &player, 0.0).unwrap();
    let early = tell(&mut report, &player, 16.0);
    player.x += 0.5;
    let moved = tell(&mut report, &player, 100.0).unwrap();

    // Assert
    assert_eq!((first.at, first.mode, first.x, first.vx, moved.vx, early), (1000.0, Mode::Walk, 10.0, 0.0, 5.0, None));
    assert!((first.height - 1.0).abs() < 1e-9);
}

#[test]
fn report_standing_still_speaks_rarely_and_starts_at_once() {
    // Arrange
    let (mut report, mut player) = (OwnReport::default(), player());

    // Act
    let told = (0..40).filter(|i| tell(&mut report, &player, f64::from(i * 50)).is_some()).count();
    let silent = tell(&mut report, &player, 2000.0);
    player.stance = SharedStance::Crouch;
    let crouched = tell(&mut report, &player, 2050.0);

    // Assert
    assert_eq!((told, silent, crouched.map(|movement| movement.stance)), (5, None, Some(Stance::Crouch)));
}

#[test]
fn report_driving_through_pi_spins_the_short_way() {
    // Arrange
    let (mut report, mut player) = (OwnReport::default(), PlayerView { mode: PlayerMode::Car, ..player() });
    player.car.yaw = 3.1;
    tell(&mut report, &player, 0.0);

    // Act
    player.car.yaw = -3.1;
    let told = tell(&mut report, &player, 100.0).unwrap();

    // Assert
    assert_eq!((told.mode, told.x, told.height), (Mode::Car, 5.0, 0.4));
    assert!(told.spin > 0.0 && told.spin < 1.0);
}

#[test]
fn report_teleport_or_change_of_mode_has_no_speed() {
    // Arrange
    let (mut report, mut player) = (OwnReport::default(), player());
    tell(&mut report, &player, 0.0);

    // Act
    player.x = 5000.0;
    let moved = tell(&mut report, &player, 50.0).unwrap();
    player.mode = PlayerMode::Car;
    let seated = tell(&mut report, &player, 100.0).unwrap();

    // Assert
    assert_eq!([moved.vx, seated.vx], [0.0, 0.0]);
}

#[test]
fn movement_by_mode_is_what_others_see() {
    // Arrange
    let glider = Glider { is_open: false, canopy: 0.0, bank: 0.0, sink: 0.0, speed: 0.0 };
    let gliding = PlayerView { mode: PlayerMode::Glide, glider: Some(glider), ..player() };
    let cases = [
        (PlayerView { mode: PlayerMode::Roof, ..player() }, Mode::Walk),
        (PlayerView { mode: PlayerMode::Plane, ..player() }, Mode::Plane),
        (gliding, Mode::Fall),
        (PlayerView { glider: Some(Glider { is_open: true, ..glider }), ..gliding }, Mode::Glide),
        (PlayerView { mode: PlayerMode::Fly, ..player() }, Mode::Fly),
        (PlayerView { mode: PlayerMode::Fly, is_jet: true, ..player() }, Mode::Jet),
    ];

    // Act
    let seen = cases.map(|(view, _)| view.movement(Weapon::Empty).mode);

    // Assert
    assert_eq!(seen, cases.map(|(_, mode)| mode));
}

#[test]
fn force_comes_and_leaves_sends_ten_times_per_second_and_one_empty_list() {
    // Arrange
    let mut force = ForceReport::default();
    let cop = |x: f64| ReportedOfficer { number: 1, health: 100, place: Movement { weapon: Weapon::Pistol, ..at(x, 0.0) } };

    // Act
    let silent = force.report(&[], 0.0, 0.0);
    let sent: Vec<Vec<Officer>> = (0..50)
        .map(|i| f64::from(i * 10))
        .filter_map(|now| {
            force.report(if now < 300.0 { std::slice::from_ref(Box::leak(Box::new(cop(now / 100.0)))) } else { &[] }, now, now + 7000.0)
        })
        .collect();

    // Assert
    assert_eq!(silent, None);
    assert_eq!(sent.iter().map(Vec::len).collect::<Vec<_>>(), [1, 1, 1, 0]);
    let Officer { number, health, motion } = &sent[1][0];
    assert_eq!((*number, *health, motion.at, motion.x), (1, 100, 7100.0, 1.0));
    assert!((motion.vx - 10.0).abs() < 1e-5);
}

#[test]
fn status_calm_news_and_lost_connection_reads_like_old_game() {
    // Arrange
    let calm = Connection { people: 3, is_ready: true, kills: 1, ..Connection::default() };
    let (mut battle, mut city) = (Status::new(true), Status::new(false));

    // Act
    let counted = [battle.text(&calm, 0.0), city.text(&calm, 0.0), city.text(&Connection { people: 1, ..calm }, 0.0)];
    battle.tell("Аня здесь".to_owned(), 0.0);
    let news = [battle.text(&calm, 4000.0), battle.text(&calm, 4001.0)];
    let lost = battle.text(&Connection { is_ready: false, was_ready: true, ..calm }, 0.0);
    let never = battle.text(&Connection { is_ready: false, ..calm }, 0.0);

    // Assert
    let some = |text: &str| Some(text.to_owned());
    assert_eq!(counted, [some("Игроки: 3"), some("В игре: 3 · убито: 1"), some("Пока ты здесь один")]);
    assert_eq!(news, [some("Аня здесь"), some("Игроки: 3")]);
    assert_eq!((lost, never), (some("Нет связи с сервером"), None));
}

#[test]
fn pilot_in_flight_tells_exact_place_and_speed_but_not_after_jump() {
    // Arrange
    let glider = Glider { is_open: true, canopy: 1.0, bank: 0.2, sink: 0.0, speed: 0.0 };
    let mut view = PlayerView { mode: PlayerMode::Glide, glider: Some(glider), x: 0.0, y: 0.0, eye_height: 101.72, yaw: 0.0, ..player() };
    let mut watch = PilotWatch::default();
    watch.step(&view, Some(7), 0.02);

    // Act
    (view.y, view.eye_height) = (0.4, 101.52);
    let mut pilot = watch.step(&view, Some(7), 0.02);
    let steady = pilot;
    (view.y, view.eye_height) = (0.5, 100.72);
    pilot.catch_up(&view);
    view.x = 300.0;
    let moved = watch.step(&view, Some(7), 0.02);

    // Assert
    assert_eq!((steady.id, steady.place.y, steady.bank), (Some(7), 0.4, Some(0.2)));
    assert!((steady.place.height - 99.8).abs() < 1e-9 && (steady.place.vy - 20.0).abs() < 1e-9);
    assert_eq!((pilot.place.y, pilot.place.height), (0.5, 99.0));
    assert_eq!((moved.place.x, moved.place.vx), (300.0, 0.0));
}

const PUSH: Push = Push { x: 3.0, y: -4.0, spin: 0.5 };
const OTHER: CarOwner = CarOwner { target: 7, officer: 3 };

fn told(officer: u8) -> Rammed {
    Rammed { by: 7, car: 3, target: 1, officer, x: 3.0, y: -4.0, spin: 0.5 }
}

#[test]
fn ram_of_one_frame_is_told_once_and_weak_is_not() {
    // Arrange
    let mut rams = Rams::default();

    // Act
    rams.struck(0, OTHER, PUSH, 0.0);
    rams.struck(0, OTHER, PUSH, 1.0);
    rams.struck(2, OTHER, Push { x: 0.1, y: 0.0, spin: 1.0 }, 1.0);
    let (first, second) = (rams.take(), rams.take());

    // Assert
    assert_eq!(first, [Ram { car: 0, target: 7, officer: 3, x: 6.0, y: -8.0, spin: 1.0 }]);
    assert!(second.is_empty());
}

#[test]
fn ram_noticed_by_both_games_is_counted_once() {
    // Arrange
    let mut rams = Rams::default();
    rams.struck(0, OTHER, PUSH, 1000.0);

    // Act
    let same = rams.receive(&told(0), 1200.0);
    let next = rams.receive(&told(0), 1400.0);

    // Assert
    assert_eq!((same, next), (None, Some((0, PUSH))));
    assert!(rams.is_settled(0, OTHER, 1500.0) && !rams.is_settled(0, OTHER, 1800.0) && !rams.is_settled(1, OTHER, 1500.0));
    assert!((PUSH.strength() - 5.0 / 0.65).abs() < 1e-12);
}

#[test]
fn map_marks_in_city_are_nearest_twelve_and_drawn_far_first() {
    // Arrange
    let places: Vec<(u16, f64, f64)> = (2..22).map(|id| (id, f64::from(id) * 10.0, 0.0)).collect();
    let marks = peers_at(&places).marks();

    // Act
    let city = map_marks(&marks, [0.0; 2], 0.0, 1.0, 100.0, false);
    let battle = map_marks(&marks, [0.0; 2], 0.0, 1.0, 100.0, true);

    // Assert
    assert_eq!((city.len(), battle.len()), (12, 9));
    assert_eq!([city[0].at, city[1].at, city[11].at], [[100.0, 0.0], [100.0, 0.0], [26.0, 0.0]]);
}

#[test]
fn labels_name_those_in_front_and_near() {
    // Arrange
    let mut peers = Peers::default();
    peers.receive(&welcome(1, vec![person(2, "Аня"), person(3, "Боря"), person(4, "Витя")]));
    peers.receive(&snapshot(
        0.0,
        &[(2, 40, 0, at(0.0, 10.0)), (3, 100, 0, at(0.0, -10.0)), (4, 100, 0, at(0.0, 500.0)), (5, 100, 0, at(0.0, 9.0))],
    ));
    let mut projection = Mat4::default();
    (projection.elements[0], projection.elements[5]) = (1.0, 1.0);
    let camera = CameraMatrices { world: Mat4::default(), projection };

    // Act
    let shown = labels(&peers.step(0.0, 0.0), [0.0; 2], &camera);

    // Assert
    assert_eq!(shown.iter().map(|label| (label.name.as_str(), label.health)).collect::<Vec<_>>(), [("Аня", 40)]);
    assert_eq!((shown[0].at[0], shown[0].opacity), (0.5, 1.0));
}

#[test]
fn fight_screen_keeps_four_lines_for_six_seconds_and_fades_mark() {
    // Arrange
    let mut screen = FightScreen::default();
    let line = |name: &str| KillLine { killer: name.to_owned(), victim: "Б".to_owned(), weapon: Some(Weapon::Akm), is_own: false };

    // Act
    ["1", "2", "3", "4", "5"].into_iter().for_each(|name| screen.killed(line(name)));
    screen.hit(true);
    screen.hit(false);
    screen.step(0.1);

    // Assert
    assert_eq!(screen.lines().map(|line| line.killer.as_str()).collect::<Vec<_>>(), ["2", "3", "4", "5"]);
    assert_eq!(screen.mark(), (1.0, true));
    screen.step(6.0);
    assert_eq!((screen.lines().count(), screen.mark().0), (0, 0.0));
}
