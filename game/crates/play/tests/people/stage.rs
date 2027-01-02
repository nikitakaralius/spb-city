//! Площадки с фигурами против старой игры: сетки, кости, руки, цели и дула. Эталон снимает `game/tools/stage-reference.ts`.
#![cfg(target_arch = "aarch64")]

use std::f64::consts::PI;
use std::sync::LazyLock;

use canvas::Studio;
use play::net::Movement;
use play::net::body::Body;
use play::net::figures::{Figure, Figures};
use play::net::gait::Walking;
use play::net::protocol::{Mode, Stance};
use play::people::{Guest, Who};
use play::police::squad::{self, SLOTS, build_squad};
use play::weapon::names::WeaponName;
use serde_json::Value;
use shared::digest::{Dice, Digest};
use shared::people::{Aim, Gait, Pose, aim_pose, walk_pose};
use world::people::stage::{Stage, Standing};

use crate::golden::matches_golden;

const GROUND: f64 = 2.5;
const PLAYER: [f64; 2] = [120.0, -340.0];

static REFERENCE: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("stage.json")).unwrap());

fn call(stage: &mut Stage) {
    stage.call(PLAYER[0], PLAYER[1], |_, _, _| Some(GROUND));
}

/// Отпечаток костей. Место сглаживания, которого старая площадка не заполняла, остаётся нулём.
fn bones(stage: &mut Stage) -> String {
    let texels = stage.bone_texels([1e6, 0.0], |_, _| 0).expect("кости не изменились");
    Digest::new().numbers(texels).hex()
}

fn print<const SIZE: usize>(numbers: &[[f32; SIZE]]) -> String {
    Digest::new().numbers(numbers.as_flattened()).hex()
}

fn same_mesh(stage: &Stage, name: &str) {
    let expected = &REFERENCE[name];
    let mesh = &stage.mesh;
    assert_eq!(mesh.positions.len() as u64, expected["vertices"].as_u64().unwrap(), "{name}: вершин");
    let transform = stage.transform().elements.map(|number| number as f32);
    for (column, actual) in [
        ("position", print(&mesh.positions)),
        ("normal", print(&mesh.normals)),
        ("color", print(&mesh.colors)),
        ("aB", print(&mesh.bones)),
        ("aT", print(&mesh.uvs)),
        ("index", Digest::new().numbers(&mesh.indices).hex()),
        ("transform", print(&[transform])),
    ] {
        assert_eq!(actual, expected["prints"][column].as_str().unwrap(), "{name}: {column}");
    }
}

#[test]
fn build_squad_matches_old_game_bit_for_bit() {
    // Act
    let mut stage = build_squad(SLOTS);
    call(&mut stage);

    // Assert
    same_mesh(&stage, "squad");
}

#[test]
fn build_figures_with_guns_matches_old_game_bit_for_bit() {
    // Act
    let mut stage = Figures::default().troupe.stage;
    call(&mut stage);

    // Assert
    same_mesh(&stage, "figures");
}

#[test]
fn show_squad_in_poses_matches_old_game_bit_for_bit() {
    // Arrange
    let mut stage = build_squad(SLOTS);
    call(&mut stage);
    let mut dice = Dice::new(5);

    for (round, expected) in REFERENCE["squad"]["shown"].as_array().unwrap().iter().enumerate() {
        // Act
        let mut hands = Vec::new();
        for slot in 0..SLOTS {
            let (x, y) = (120.0 + dice.between(-90.0, 90.0), -340.0 + dice.between(-90.0, 90.0));
            let (yaw, height) = (dice.between(-4.0, 4.0), GROUND + dice.between(-1.0, 3.0));
            let gait = Gait { phase: dice.between(0.0, 6.0), pace: dice.between(0.0, 5.0) };
            let (pitch, kick) = (dice.between(-40.0, 40.0), dice.unit());
            if slot % 4 == 3 {
                stage.hide(slot);
            } else {
                let pose = if slot % 2 == 1 { aim_pose(Aim { gait, pitch, kick }) } else { walk_pose(gait) };
                stage.show(slot, Standing { x, y, yaw, height }, &pose);
            }
            hands.extend(stage.right_hand(slot));
        }

        // Assert
        assert_eq!(bones(&mut stage), expected.as_str().unwrap(), "круг {round}");
        if round == 0 {
            let expected = REFERENCE["squad"]["hands"].as_array().unwrap().iter().flat_map(|hand| hand.as_array().unwrap());
            let expected: Vec<f64> = expected.map(|number| number.as_f64().unwrap()).collect();
            assert_eq!(hands, expected);
        }
    }
}

struct Player {
    id: u32,
    place: Movement,
    walking: Walking,
}

impl Player {
    fn figure(&self) -> Figure<'_> {
        let Self { id, place, walking } = self;
        let &Walking { dead, kick, prone, sink, crouched, sliding, lowered, ref body, .. } = walking;
        Figure { id: *id, place: *place, dead, kick, prone, sink, crouched, sliding, lowered, body: body.as_ref() }
    }

    fn live(&mut self, dice: &mut Dice) {
        let Self { place, walking, .. } = self;
        if dice.unit() < 0.03 {
            place.mode = [Mode::Walk, Mode::Walk, Mode::Walk, Mode::Glide, Mode::Fall][dice.below(5) as usize];
        }
        if dice.unit() < 0.03 {
            place.stance = [Stance::Stand, Stance::Stand, Stance::Crouch, Stance::Slide, Stance::Ride][dice.below(5) as usize];
        }
        if dice.unit() < 0.05 {
            place.weapon = (dice.below(17) as usize).checked_sub(1).map(|index| WeaponName::ALL[index]).into();
        }
        if dice.unit() < 0.05 {
            (place.vx, place.vy) = (dice.between(-9.0, 9.0), dice.between(-9.0, 9.0));
        }
        if dice.unit() < 0.02 {
            walking.health = if walking.health > 0 { 0 } else { 100 };
        }
        if dice.unit() < 0.05 {
            walking.kick = 1.0;
        }
        place.yaw += dice.between(-0.1, 0.1);
        place.pitch = dice.between(-0.7, 0.7);
        if walking.health > 0 {
            place.x += place.vx / 30.0;
            place.y += place.vy / 30.0;
        }
        place.height = if place.mode == Mode::Walk { GROUND } else { GROUND + dice.between(3.0, 5.0) };
        walking.step(*place, 1.0 / 30.0);
    }
}

#[test]
fn show_players_for_ten_seconds_matches_old_game_bit_for_bit() {
    // Arrange
    let mut figures = Figures::default();
    let mut dice = Dice::new(9);
    let mut players: Vec<Player> = (0..20)
        .map(|i| {
            let (x, y) = (120.0 + dice.between(-80.0, 80.0), -340.0 + dice.between(-80.0, 80.0));
            let place = Movement { x, y, height: GROUND, ..Movement::STILL };
            Player { id: i * 7 + 1, place, walking: Walking::new(100, Some(Body::new(0.0))) }
        })
        .collect();
    let played = &REFERENCE["figures"]["played"];
    let mut fallen = Vec::new();

    for (frame, expected) in played["frames"].as_array().unwrap().iter().enumerate() {
        // Act
        players.iter_mut().for_each(|player| player.live(&mut dice));
        let is_seen = |player: &&Player| (frame as u32 / 20 + player.id) % 5 > 0;
        let seen: Vec<Figure<'_>> = players.iter().filter(is_seen).map(Player::figure).collect();
        fallen.extend(figures.show(&seen, true, PLAYER, |_, _, _| Some(GROUND)));
        if frame % 10 == 9 {
            let place = Movement { x: seen[3].place.x + 0.5, ..seen[3].place };
            figures.move_one(&Figure { place, ..seen[3] });
        }

        // Assert
        let targets = figures.targets().into_iter().flat_map(|target| {
            let Who::Player(Guest { id, .. }) = target.who else { panic!("это не игрок") };
            [f64::from(id), target.body.x, target.body.z, target.body.bottom, target.body.height]
        });
        let muzzles = players.iter().flat_map(|player| figures.muzzle(player.id).map_or(vec![0.0], |muzzle| muzzle.to_array().to_vec()));
        let [targets, muzzles] = [targets.collect::<Vec<f64>>(), muzzles.collect()].map(|numbers| Digest::new().numbers(&numbers).hex());
        let actual = [bones(&mut figures.troupe.stage), targets, muzzles];
        assert_eq!(actual.as_slice(), expected.as_array().unwrap().as_slice(), "кадр {frame}");
    }
    assert_eq!(Value::from(fallen), played["fallen"]);
}

fn posed(pose: &Pose) -> Value {
    let fields = [
        ("leftLeg", pose.left_leg.map(Value::from_iter)),
        ("rightLeg", pose.right_leg.map(Value::from_iter)),
        ("leftKnee", pose.left_knee.map(Value::from)),
        ("rightKnee", pose.right_knee.map(Value::from)),
        ("torso", pose.torso.map(Value::from_iter)),
        ("head", pose.head.map(Value::from_iter)),
        ("rightArm", pose.right_arm.map(Value::from_iter)),
        ("rightElbow", pose.right_elbow.map(Value::from)),
        ("leftArm", pose.left_arm.map(Value::from_iter)),
        ("leftElbow", pose.left_elbow.map(Value::from)),
    ];
    Value::Object(fields.into_iter().filter_map(|(name, value)| Some((name.to_owned(), value?))).collect())
}

#[test]
fn walk_and_aim_poses_of_cop_match_golden() {
    // Act
    let walks = [0.0, 0.05, 1.7, 3.0, 5.6].into_iter().flat_map(|pace| [0.0, 1.0, 2.5, 4.0].map(|phase| walk_pose(Gait { phase, pace })));
    let pitches = [-20.0, 0.0, 40.0];
    let aims = [0.0, 2.1].into_iter().flat_map(|pace| {
        pitches.into_iter().flat_map(move |pitch| [0.0, 1.0].map(|kick| aim_pose(Aim { gait: Gait { phase: 1.0, pace }, pitch, kick })))
    });

    // Assert
    matches_golden("police/squad-walk", &walks.map(|pose| posed(&pose)).collect());
    matches_golden("police/squad-aim", &aims.map(|pose| posed(&pose)).collect());
}

#[test]
fn call_player_near_and_far_moves_stage_only_when_far() {
    for (x, place, is_kept) in [(349.0, [100.0, 200.0], true), (351.0, [351.0, 200.0], false)] {
        // Arrange
        let mut stage = build_squad(SLOTS);
        stage.call(100.0, 200.0, |_, _, _| Some(0.0));
        let before = stage.person_id(0);

        // Act
        stage.call(x, 200.0, |_, _, _| Some(0.0));

        // Assert
        assert_eq!((stage.place(), stage.person(before).is_some()), (place, is_kept));
    }
}

#[test]
fn show_on_stage_of_any_height_counts_from_its_base() {
    for (ground, expected) in [(Some(3.0), 1.0), (Some(-2.0), 4.0), (None, 4.0)] {
        // Arrange
        let mut stage = build_squad(SLOTS);
        stage.call(100.0, 200.0, |_, _, _| ground);

        // Act
        stage.show(2, Standing { x: 104.0, y: 203.0, yaw: PI / 2.0, height: 4.0 }, &Pose::EMPTY);

        // Assert
        let figure = &stage.people()[2].figure;
        assert!((figure.x + 4.0).abs() < 1e-9 && (figure.z - 3.0).abs() < 1e-9, "{} {}", figure.x, figure.z);
        assert_eq!((figure.y, figure.heading), (expected, 90.0));
    }
}

#[test]
fn hide_shown_cop_moves_him_underground() {
    // Arrange
    let mut stage = build_squad(SLOTS);
    call(&mut stage);
    stage.show(1, Standing { x: 104.0, y: 203.0, yaw: 0.0, height: 4.0 }, &Pose::EMPTY);

    // Act
    stage.hide(1);

    // Assert
    assert!(stage.people()[1].figure.y < -50.0);
}

#[test]
fn muzzle_of_cop_is_ahead_of_right_hand() {
    // Arrange
    let mut stage = build_squad(SLOTS);
    call(&mut stage);
    stage.show(0, Standing { x: 104.0, y: -343.0, yaw: PI / 2.0, height: GROUND }, &walk_pose(Gait { phase: 1.0, pace: 0.0 }));
    let [x, y, height] = stage.right_hand(0);

    // Act
    let [east, north] = [PI / 2.0, 0.0].map(|yaw| squad::muzzle(&stage, 0, yaw));

    // Assert
    for (muzzle, expected) in [(east, [x + 0.24, height + 0.05, -y]), (north, [x, height + 0.05, -y - 0.24])] {
        assert!(muzzle.to_array().iter().zip(expected).all(|(a, b)| (a - b).abs() < 1e-9));
    }
}

#[test]
fn draw_label_fills_its_corner_of_picture() {
    // Act
    let picture = squad::draw_label(&Studio::with_builtin_fonts());

    // Assert
    let painted = |x: u32, y: u32| picture.rgba[((y * picture.width + x) * 4 + 3) as usize] > 0;
    let ink = (0..64).flat_map(|y| (0..256).map(move |x| (x, y))).filter(|&(x, y)| painted(x, y)).count();
    assert!(ink > 1000, "{ink}");
    assert!((0..128).all(|y| (256..1024).all(|x| !painted(x, y))));
}
