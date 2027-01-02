//! Сверка мелких общих расчётов со старой игрой бит в бит. Отпечатки снимает `node game/tools/common-reference.ts`.
#![cfg(target_arch = "aarch64")]

use serde_json::Value;
use shared::art::{MapTile, Paint, ShopArtRandom, ShopWindow, draw_map_tile, draw_triangle, fill_mark};
use shared::digest::{Dice, Digest};
use shared::js;
use shared::math::{Depth, Mat4, Vec3};
use shared::motion::*;
use shared::people::*;
use shared::random::{Random, SeededRandom};
use shared::shader_text::{Define, MissingSlot, fill_slots, with_defines};
use shared::view::{CameraMatrices, MapPlace, mark_place};

fn reference() -> Value {
    serde_json::from_str(include_str!("common.json")).unwrap()
}

fn check(name: &str, seed: u32, rounds: u32, mut run: impl FnMut(&mut Dice, &mut Digest, u32)) {
    // Arrange
    let mut dice = Dice::new(seed);
    let mut digest = Digest::new();

    // Act
    for round in 0..rounds {
        run(&mut dice, &mut digest, round);
    }

    // Assert
    assert_eq!(digest.hex(), reference()["prints"][name].as_str().unwrap());
}

fn digest_pose(digest: &mut Digest, pose: &Pose) {
    let mut note = |values: Option<&[f64]>| {
        digest.numbers(values.unwrap_or_default());
    };
    let number = |value: &Option<f64>| value.map(|value| [value]);
    for value in [&pose.tilt, &pose.roll, &pose.dy] {
        note(number(value).as_ref().map(|value| value.as_slice()));
    }
    for angles in [&pose.torso, &pose.head, &pose.left_arm, &pose.right_arm] {
        note(angles.as_ref().map(|angles| angles.as_slice()));
    }
    for value in [&pose.left_elbow, &pose.right_elbow] {
        note(number(value).as_ref().map(|value| value.as_slice()));
    }
    for angles in [&pose.left_leg, &pose.right_leg] {
        note(angles.as_ref().map(|angles| angles.as_slice()));
    }
    for value in [
        &pose.left_knee,
        &pose.right_knee,
        &pose.left_foot,
        &pose.right_foot,
        &pose.pelvis_yaw,
        &pose.pelvis_roll,
        &pose.pelvis_shift,
        &pose.free.map(|free| f64::from(u8::from(free))),
    ] {
        note(number(value).as_ref().map(|value| value.as_slice()));
    }
    for grip in [&pose.left_grip, &pose.right_grip] {
        let row = grip.map(|grip| {
            let root = [GripRoot::Feet, GripRoot::Hip].map(|root| f64::from(u8::from(grip.root == root)));
            [&grip.hand_point[..], &grip.finger_direction, &grip.palm_normal, &grip.elbow_direction.unwrap(), &root].concat()
        });
        note(row.as_deref());
    }
}

#[test]
fn poses_random_gaits_match_game() {
    check("poses", 201, 2000, |dice, digest, _| {
        let phase = dice.between(-20.0, 20.0);
        let gait = Gait { phase, pace: dice.between(-0.2, 7.0) };
        let pitch = dice.between(-80.0, 80.0);
        let (walk, aim, ride) = (walk_pose(gait), aim_pose(Aim { gait, pitch, kick: dice.unit() }), ride_pose(pitch));
        let part = dice.unit();
        let lying = Pose { free: Some(true), tilt: Some(78.0), dy: Some(0.5), torso: Some([-8.0, 0.0, 0.0]), ..Pose::default() };
        let diving = Pose { tilt: Some(152.0), ..lying };
        let poses = [
            walk,
            aim,
            ride,
            mix_pose(&walk, &aim, part),
            mix_pose(&walk, &ride, part),
            mix_pose(&mix_pose(&aim, &lying, part), &diving, part),
        ];
        for pose in &poses {
            digest_pose(digest, pose);
        }
    });
}

#[test]
fn motion_random_falls_match_game() {
    let mut follower = Follower::default();
    check("motion", 202, 2000, |dice, digest, round| {
        let dt = dice.between(0.0, 0.05);
        let vx = dice.between(-60.0, 60.0);
        let vy = dice.between(-60.0, 60.0);
        let yaw = dice.between(-9.0, 9.0);
        let sink = dice.between(20.0, 90.0);
        let slow = [dice.between(-2.0, 2.0), dice.between(-2.0, 2.0)];
        follower.step(if round % 50 < 25 { 3.0 } else { -1.0 }, dt);
        let FallShape { reach, aside, dive } = Fall { vx, vy, yaw, sink }.into();
        let [x, y, z] = mix([1.0, 2.0, 3.0], [vx, vy, 0.0], dt);
        digest.numbers(&[follower.value(), reach, aside, dive, approach(dt, 8.0), smooth(dt), js::clamp(vx, -10.0, 20.0), x, y, z]);
        digest.numbers(&[heading_of(PlayerMode::Walk, slow, yaw), heading_of(PlayerMode::Fall, slow, yaw)]);
        digest.number(*pick_at(&[1.0, 2.0, 3.0, 4.0, 5.0], f64::from(round) / 1999.0));
    });
}

#[test]
fn view_random_points_match_game() {
    check("view", 203, 2000, |dice, digest, _| {
        let turn = Mat4::rotation_axis(Vec3::new(0.6, 0.0, 0.8), dice.between(-4.0, 4.0));
        let at = Vec3::new(dice.between(-50.0, 50.0), dice.between(0.0, 50.0), dice.between(-50.0, 50.0));
        let projection = Mat4::perspective([-1.0, 1.2, 0.6, -0.7], 1.0, 400.0, Depth::Symmetric);
        let camera = CameraMatrices { world: turn.with_position(at), projection };
        let point = Vec3::new(dice.between(-90.0, 90.0), dice.between(0.0, 90.0), dice.between(-90.0, 90.0));
        let clip = camera.to_clip(point);
        digest.numbers(&camera.to_camera(point).to_array()).numbers(&clip.to_array()).numbers(&mark_place(clip));
        digest.numbers(camera.project(point).as_ref().map_or(&[], |place| place.as_slice()));
        let map = MapPlace::new([at.x, at.z], dice.between(-4.0, 4.0), 1.7, 120.0);
        digest.numbers(&map.place([point.x, point.z])).numbers(&map.place([at.x, at.z]));
    });
}

#[test]
fn seeded_random_same_seed_matches_game_tests() {
    check("random", 204, 1, |_, digest, _| {
        let mut random = SeededRandom::new(5);
        for _ in 0..500 {
            digest.numbers(&[random.between(-3.0, 8.0), random.side(), random.spread(2.0), random.unit()]);
        }
    });
}

struct Recording<'a>(&'a mut Digest);

impl Recording<'_> {
    fn call(&mut self, name: &str, arguments: &[f64]) {
        self.0.text(name).numbers(arguments);
    }

    fn set(&mut self, name: &str, value: &str) {
        self.0.text(name).text(value);
    }
}

impl Paint for Recording<'_> {
    fn set_fill_style(&mut self, color: &str) {
        self.set("fillStyle", color);
    }

    fn set_stroke_style(&mut self, color: &str) {
        self.set("strokeStyle", color);
    }

    fn set_line_width(&mut self, width: f64) {
        self.set("lineWidth", &js::to_text(width));
    }

    fn fill_rect(&mut self, x: f64, y: f64, width: f64, height: f64) {
        self.call("fillRect", &[x, y, width, height]);
    }

    fn begin_path(&mut self) {
        self.call("beginPath", &[]);
    }

    fn close_path(&mut self) {
        self.call("closePath", &[]);
    }

    fn move_to(&mut self, x: f64, y: f64) {
        self.call("moveTo", &[x, y]);
    }

    fn line_to(&mut self, x: f64, y: f64) {
        self.call("lineTo", &[x, y]);
    }

    fn round_rect(&mut self, x: f64, y: f64, width: f64, height: f64, radius: f64) {
        self.call("roundRect", &[x, y, width, height, radius]);
    }

    fn ellipse(&mut self, x: f64, y: f64, radius_x: f64, radius_y: f64, rotation: f64, start: f64, end: f64) {
        self.call("ellipse", &[x, y, radius_x, radius_y, rotation, start, end]);
    }

    fn fill(&mut self) {
        self.call("fill", &[]);
    }

    fn stroke(&mut self) {
        self.call("stroke", &[]);
    }
}

#[test]
fn drawings_every_shop_and_tile_match_game() {
    check("drawings", 205, 40, |dice, digest, round| {
        let mut canvas = Recording(digest);
        let mut random = ShopArtRandom::new(f64::from(round) * 7919.0 + 13.0);
        for window in ShopWindow::ALL {
            window.paint(&mut canvas, &mut random);
        }
        let place = [dice.between(0.0, 300.0), dice.between(0.0, 300.0)];
        draw_triangle(&mut canvas, place, dice.between(-4.0, 4.0));
        fill_mark(&mut canvas, "#4aa8ff");
        for tile in [MapTile::Gun, MapTile::Kit, MapTile::Module, MapTile::Bag] {
            draw_map_tile(&mut canvas, place, tile);
        }
    });
}

#[test]
fn shader_text_slots_and_defines_match_game() {
    // Arrange
    let source = "a\n#include <light>\nb\n#include <light>\n#include <fog>\nc";

    // Act
    let filled = fill_slots(source, &[("light", "x = 1;"), ("fog", "y;")]).unwrap();
    let defines = [
        ("SIZE", Define::Number(12288.0)),
        ("SHARE", Define::Number(0.1)),
        ("TINY", Define::Number(1e-7)),
        ("NAME", Define::Text("vec3(1.0)")),
    ];
    let shader = with_defines(&filled, &defines);

    // Assert
    assert_eq!(shader, reference()["shader"].as_str().unwrap());
}

#[test]
fn fill_slots_unknown_slot_returns_its_name() {
    // Act
    let result = fill_slots("void main() {}", &[("fog", "y;")]);

    // Assert
    assert_eq!(result, Err(MissingSlot("fog".to_owned())));
}

#[test]
fn run_and_stance_constants_match_game() {
    // Act
    let constants = [
        ENGINE_RUN,
        Run::CITY.run,
        Run::CITY.dash,
        Run::BATTLE.run,
        Run::BATTLE.dash,
        Stance::Stand.lowered(),
        Stance::Crouch.lowered(),
        Stance::Slide.lowered(),
        Stance::Ride.lowered(),
        body_height(0.0),
        body_height(0.62),
    ];

    // Assert
    assert_eq!(constants.as_slice(), serde_json::from_value::<Vec<f64>>(reference()["constants"].clone()).unwrap());
}

#[test]
fn seen_in_air_closed_glider_falls() {
    // Act
    let seen = [(PlayerMode::Glide, Some(false)), (PlayerMode::Glide, None), (PlayerMode::Walk, Some(false))]
        .map(|(mode, is_open)| mode.seen_in_air(is_open));

    // Assert
    assert_eq!(seen, [PlayerMode::Fall, PlayerMode::Glide, PlayerMode::Walk]);
    assert_eq!(reference()["seen"], serde_json::json!(["fall", "glide", "walk"]));
}

#[test]
fn fixed_step_uneven_frames_carries_rest() {
    // Arrange
    let mut clock = FixedStep::new(0.25);

    // Act
    let ticks = [0.125, 0.125, 0.625, 0.125].map(|dt| {
        let mut ticks = 0;
        clock.advance(dt, |_| ticks += 1);
        ticks
    });

    // Assert
    assert_eq!(ticks, [0, 1, 2, 1]);
}
