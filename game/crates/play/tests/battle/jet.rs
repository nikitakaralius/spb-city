use play::health::PlayerBody;
use play::jet::cannon::{CAR_SHELL, Cannon, SKIN, damage_at, exposure};
use play::jet::{Flight, Jet, JetEvent, Stick, jet_shape};
use play::net::protocol::{Mode, Weapon};
use play::net::report::OwnReport;
use play::net::track::Track;
use play::net::{Movement, pilot};
use play::shots::{Hit, Surface, Trace};
use shared::math::Vec3;
use shared::motion::PlayerMode;
use shared::random::SeededRandom;

use crate::town::{Note, Town};

const AHEAD: Vec3 = Vec3::new(4.0, 0.0, 0.0);

fn hit(surface: Option<Surface>, distance: f64) -> Hit {
    Hit { surface, distance, point: Vec3::new(distance, 0.0, 0.0), body: None, target: None }
}

/// Стена, которая начинается в `away` метрах.
fn wall(away: f64) -> impl Fn(Vec3, Vec3, Trace) -> Hit {
    move |_, _, trace| hit((trace.range > away).then_some(Surface::Stone), away)
}

#[test]
fn fire_long_burst_is_paced_and_overheats_after_24_shots() {
    // Arrange
    let mut cannon = Cannon::default();

    // Act
    let fired: Vec<u32> = (0..4000).filter(|&ms| cannon.fire(f64::from(ms) / 1000.0)).collect();

    // Assert
    assert_eq!(fired.len(), 24);
    assert!(fired[23].abs_diff(1840) <= 1);
    assert!(cannon.is_locked(4.0) && cannon.fire(4.25));
}

#[test]
fn blast_fades_at_ten_meters_and_wall_shields() {
    // Act
    let damage = [0.0, 10.0, 12.0].map(damage_at);
    let exposed = [wall(1.0), wall(40.0)].map(|trace| exposure(trace, Vec3::ZERO, AHEAD, SKIN));

    // Assert
    assert_eq!((damage, exposed), ([115.0, 0.0, 0.0], [0.0, 69.0]));
}

#[test]
fn exposure_target_inside_car_own_body_does_not_shield() {
    // Act
    let [seated, behind] = [CAR_SHELL, SKIN].map(|shell| exposure(wall(1.8), Vec3::ZERO, AHEAD, shell));

    // Assert
    assert_eq!((seated, behind), (69.0, 0.0));
}

#[test]
fn exposure_wall_far_from_car_still_shields() {
    // Act
    let damage = exposure(wall(1.0), Vec3::ZERO, Vec3::new(6.0, 0.0, 0.0), CAR_SHELL);

    // Assert
    assert_eq!(damage, 0.0);
}

#[test]
fn jet_shape_has_finite_vertices_and_indexes_in_range() {
    // Act
    let shape = jet_shape();

    // Assert
    assert!(shape.position.len() > 333 && shape.normal.len() == shape.position.len() && shape.look.len() == shape.position.len());
    assert!(shape.position.as_flattened().iter().chain(shape.look.as_flattened()).all(|value| value.is_finite()));
    assert!(shape.index.iter().all(|&index| usize::from(index) < shape.position.len()));
}

#[test]
fn pilot_takes_off_speeds_up_shoots_and_ejects() {
    // Arrange
    let (mut jet, mut town, mut player, mut random) = (Jet::default(), Town::default(), PlayerBody::default(), SeededRandom::new(1));
    let mut now = 0.0;
    macro_rules! flight {
        () => {
            Flight {
                town: &mut town,
                player: &mut player,
                random: &mut random,
                peers: &[],
                is_seated: &|_| false,
                is_dead: false,
                is_covered: false,
                wants_fire: true,
                now,
            }
        };
    }

    // Act
    let started = jet.press(&mut flight!(), true);
    let shown = view(&player).movement(Weapon::Empty).mode;
    let mut shots = 0;
    for _ in 0..60 {
        now += 1000.0 / 60.0;
        let events = jet.fly(&mut flight!(), Stick { throttle: 1.0, turn: 0.0, is_boosted: true }, 1.0 / 60.0);
        shots += events.expect("самолёт летит").len();
    }
    let ejected = jet.press(&mut flight!(), true);

    // Assert
    assert_eq!((started, shown), (vec![JetEvent::Mode(PlayerMode::Fly)], Mode::Jet));
    assert!(player.y > 90.0 && (12..=13).contains(&shots), "{} {shots}", player.y);
    assert!(matches!(ejected[..], [JetEvent::Eject { speed: 22.0, .. }]) && !player.is_jet);
    assert!(town.notes.contains(&Note::Text("ak12".to_owned())));
}

fn view(player: &PlayerBody) -> pilot::PlayerView {
    let &PlayerBody { mode, stance, x, y, eye_height, yaw, pitch, is_jet, .. } = player;
    let car = pilot::CarPlace { x: 0.0, y: 0.0, height: 0.0, yaw: 0.0 };
    pilot::PlayerView { mode, stance, x, y, eye_height, yaw, pitch, is_jet, car, glider: None }
}

#[test]
fn report_jet_at_full_speed_after_lost_frame_keeps_velocity() {
    // Arrange
    let jet = Movement { mode: Mode::Jet, ..Movement::STILL };
    let mut reporter = OwnReport::default();
    reporter.report(&jet, 0.0, 0.0);

    // Act
    let report = reporter.report(&Movement { y: 36.0, ..jet }, 250.0, 250.0).expect("пора рассказать");

    // Assert
    assert_eq!((report.mode, report.vy.round()), (Mode::Jet, 144.0));
}

#[test]
fn track_jet_snapshots_far_apart_flies_between_them() {
    // Arrange
    let at = |at, y| Movement { at, mode: Mode::Jet, y, height: 100.0, vy: 144.0, ..Movement::STILL };
    let mut track = Track::behind(at(0.0, 0.0), 100.0);
    track.push(at(300.0, 43.0));

    // Act
    let y = track.show(325.0, 0.016).y;

    // Assert
    assert!(y > 20.0 && y < 43.0, "{y}");
}
