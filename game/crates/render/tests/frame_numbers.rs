//! Расчёты кадра против старой игры бит в бит: эталон снимает game/tools/frame-reference.ts.

use render::camera::{Camera, Lens};
use render::camera_rig::{CameraPose, FovGlide, near_limit, target_fov};
use render::device::{Device, gpu_model};
use render::frame_view::{FrameView, PlayerMode};
use render::mirror::{MirrorMemory, cut_by_water};
use render::occlusion::HorizonOcclusion;
use render::particles::{ParticleCloud, Puff};
use render::quality::{Care, Graphics};
use render::settings::{Choice, GraphicsSettings, Setting, SettingsHome};
use serde_json::Value;
use shared::city::City;
use shared::digest::{Dice, Digest};
use shared::math::Vec3;
use std::sync::{Arc, LazyLock};

static REFERENCE: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("frame.json")).unwrap());

fn flag(value: bool) -> f64 {
    f64::from(u8::from(value))
}

#[test]
fn is_box_hidden_walk_through_real_city_matches_old_game() {
    // Arrange
    let read = |name: &str| std::fs::read(format!("{}/../../../client/data/{name}", env!("CARGO_MANIFEST_DIR"))).unwrap();
    let city = City::decode(&read("city.bin"), &read("roads/routes.json")).unwrap();
    let mut occlusion = HorizonOcclusion::new(Some(Arc::new(city)));
    let (mut lines, mut answers, mut dice) = (Digest::new(), Digest::new(), Dice::new(11));
    let mut hidden_count = 0;

    // Act
    for _ in 0..14 {
        let mut eye = [dice.between(-2500., 2500.), dice.between(-2500., 2500.), dice.between(1., 50.)];
        for _ in 0..6 {
            occlusion.set_eye(eye, dice.below(20) > 0);
            occlusion.horizons().into_iter().flatten().for_each(|ring| {
                lines.numbers(ring);
            });
            for _ in 0..150 {
                let min = [eye[0] + dice.between(-600., 600.), eye[1] + dice.between(-600., 600.)];
                let max = [min[0] + dice.between(0., 60.), min[1] + dice.between(0., 60.)];
                let is_hidden = occlusion.is_box_hidden(min, max, dice.between(0., 30.));
                answers.number(flag(is_hidden));
                hidden_count += u32::from(is_hidden);
            }
            for (at, reach) in eye.iter_mut().zip([2., 2., 0.2]) {
                *at += dice.between(-reach, reach);
            }
        }
    }

    // Assert
    assert_eq!(hidden_count, REFERENCE["hiddenCount"]);
    assert_eq!(answers.hex(), REFERENCE["hidden"]);
    assert_eq!(lines.hex(), REFERENCE["horizons"]);
}

#[test]
fn step_particles_with_same_random_numbers_match_old_game() {
    // Arrange
    let (mut dice, mut choice, mut print) = (Dice::new(12), Dice::new(13), Digest::new());
    let mut cloud = ParticleCloud::default();

    // Act
    for _ in 0..500 {
        let kind = choice.below(12);
        if kind == 0 {
            let place = Vec3::new(choice.between(-20., 20.), choice.between(-1., 3.), choice.between(-20., 20.));
            cloud.splash(place, choice.between(0., 3.), &mut || dice.unit());
        }
        if kind == 1 {
            let count = choice.below(40) as usize;
            let mut near = || Vec3::from(std::array::from_fn(|_| choice.between(-20., 20.)));
            let (place, velocity) = (near(), near());
            let puff = Puff {
                count,
                place,
                velocity,
                spread: choice.between(0., 5.),
                size: choice.between(0., 1.),
                life: choice.between(0., 2.),
                gravity: choice.between(-1., 10.),
                color: std::array::from_fn(|_| choice.unit()),
                alpha: choice.unit(),
            };
            cloud.emit(&puff, &mut || dice.unit());
        }
        let floor = choice.between(-3., -1.);
        cloud.step(choice.between(0.005, 0.05), floor);
        let fov = choice.between(40., 80.);
        print.numbers(&[cloud.count() as f64, render::particles::point_scale(1080., fov)]);
        print.numbers(cloud.places.as_flattened()).numbers(cloud.colors.as_flattened());
    }

    // Assert
    assert_eq!(print.hex(), REFERENCE["particles"]);
}

#[test]
fn mirror_memory_random_answers_redraws_same_frames() {
    // Arrange
    let (mut dice, mut print) = (Dice::new(14), Digest::new());
    let mut memory = MirrorMemory::default();
    let mut pose = CameraPose::of_player(&FrameView::default(), 0);
    (pose.position, pose.yaw, pose.pitch) = (Vec3::ZERO, 0., 0.);

    // Act
    for _ in 0..4000 {
        let answer = [None, None, Some(true), Some(false)][dice.below(4) as usize];
        if dice.below(200) == 0 {
            memory.forget();
        }
        memory.max_skipped_frames = 1 + i64::from(dice.below(3));
        let reach = if dice.below(40) > 0 { 0.3 } else { 9. };
        pose.position += Vec3::from(std::array::from_fn(|_| dice.between(-reach, reach)));
        pose.yaw += dice.between(-0.01, 0.01);
        pose.pitch += dice.between(-0.01, 0.01);
        let fov = 55. + flag(dice.below(30) == 0);
        let (is_urgent, is_shown) = (dice.below(20) == 0, dice.below(4) > 0);
        memory.step(answer);
        print.number(flag(memory.is_visible()));
        if is_shown && memory.is_visible() {
            print.number(flag(memory.needs_shot(&pose, fov, is_urgent)));
        }
        print.number(flag(memory.is_shot_usable(pose.position)));
    }

    // Assert
    assert_eq!(print.hex(), REFERENCE["probe"]);
}

#[test]
fn cut_by_water_random_cameras_matches_old_game() {
    // Arrange
    let mut dice = Dice::new(15);
    let mut print = Digest::new();

    // Act
    for _ in 0..400 {
        let camera = random_camera(&mut dice);
        let cut = cut_by_water(&camera.projection, &camera.world, &camera.world_inverse, -2.2);
        print.number(flag(cut.is_some())).numbers(&cut.unwrap_or_else(|| camera.to_screen()).elements);
        skip_sight(&mut dice);
    }

    // Assert
    assert_eq!(print.hex(), REFERENCE["waterCut"]);
}

fn random_camera(dice: &mut Dice) -> Camera {
    let lens = Lens::Perspective { fov: dice.between(30., 90.), aspect: dice.between(0.5, 2.2) };
    let mut camera = Camera::new(lens, dice.between(0.12, 8.), 14000.);
    camera.position = Vec3::new(dice.between(-3000., 3000.), dice.between(-20., 60.), dice.between(-3000., 3000.));
    camera.set_angles([dice.between(-1.4, 1.4), dice.between(-7., 7.), dice.between(-0.3, 0.3)]);
    camera.update();
    camera
}

/// Числа, которые эталон тратит на проверку плоскостей обзора: её повторяет `sight::tests`.
fn skip_sight(dice: &mut Dice) {
    (0..30 * 5 + 3).for_each(|_| {
        dice.unit();
    });
    (0..16 + 33).for_each(|_| {
        dice.next32();
    });
}

const MODES: [PlayerMode; 11] = [
    PlayerMode::Intro,
    PlayerMode::Walk,
    PlayerMode::Fly,
    PlayerMode::Boat,
    PlayerMode::Car,
    PlayerMode::Tram,
    PlayerMode::Top,
    PlayerMode::Roof,
    PlayerMode::Metro,
    PlayerMode::Plane,
    PlayerMode::Glide,
];

#[test]
fn camera_pose_every_mode_matches_old_game() {
    // Arrange
    let (mut dice, mut print) = (Dice::new(17), Digest::new());
    let mut view = FrameView::default();

    // Act
    for is_portrait in [false, true] {
        let mut camera = Camera::new(Lens::Perspective { fov: 55., aspect: if is_portrait { 700. } else { 1600. } / 900. }, 0.12, 14000.);
        let mut glide = FovGlide::default();
        for frame in 0..600 {
            if dice.below(20) == 0 {
                view.mode = MODES[dice.below(11) as usize];
            }
            view.is_jumping = dice.below(6) == 0;
            let mut angle = || dice.between(-1., 1.);
            (view.x, view.y, view.yaw) = (angle() * 3000., angle() * 3000., angle() * 7.);
            (view.pitch, view.roll, view.pitch_offset) = (angle(), angle() * 0.1, angle() * 0.1);
            view.shake = if dice.below(3) > 0 { 0. } else { dice.between(0.01, 1.) };
            view.boat_yaw = (dice.below(2) > 0).then(|| dice.between(-1., 1.));
            let mut angle = || dice.between(-1., 1.);
            view.car = [angle() * 3000., angle() * 3000.];
            (view.car_turn, view.car_speed, view.glider_speed) = (angle() * 7., angle() * 60., angle() * 30.);
            view.glider_sink = dice.between(0., 30.);
            view.camera_height = dice.between(1., 300.);
            (view.ride_height, view.ride_distance) = (view.camera_height, dice.between(0., 60.));
            view.sky.night = dice.unit();
            glide.should_snap |= dice.below(50) == 0;
            print.number(near_limit(&view));
            camera.set_fov(glide.step(target_fov(&view, is_portrait, 1.1), view.mode, dice.between(0., 0.05)));
            let mut pose = CameraPose::of_player(&view, frame);
            pose.load(&mut camera);
            pose.take(&camera);
            camera.update();
            let Vec3 { x, y, z } = pose.position;
            print.numbers(&[camera.fov(), pose.pitch, pose.yaw, pose.roll, x, y, z]);
            print.numbers(&camera.world.elements).numbers(&camera.projection.elements);
            print.numbers(&render::camera_rig::headlights(&view).to_array());
        }
    }

    // Assert
    assert_eq!(print.hex(), REFERENCE["camera"]);
}

const GPUS: [&str; 9] = [
    "ANGLE (Apple, ANGLE Metal Renderer: Apple M1, Unspecified Version)",
    "ANGLE (Apple, ANGLE Metal Renderer: Apple M2 Pro, Unspecified Version)",
    "Apple GPU",
    "ANGLE (Intel, Intel(R) UHD Graphics 620 (0x00003EA0) Direct3D11 vs_5_0 ps_5_0, D3D11)",
    "ANGLE (NVIDIA, NVIDIA GeForce RTX 3060 (0x00002504) Direct3D11 vs_5_0 ps_5_0, D3D11)",
    "ANGLE (AMD, AMD Radeon(TM) Graphics (0x00001638) Direct3D11 vs_5_0 ps_5_0, D3D11)",
    "Mali-G78",
    "ANGLE (Google, Vulkan 1.3.0 (SwiftShader Device (Subzero) (0x0000C0DE)), SwiftShader driver)",
    "Apple M2",
];

fn describe_settings(print: &mut Digest, settings: &GraphicsSettings) {
    for setting in Setting::all() {
        let info = setting.info();
        let options = match info.choice {
            Choice::Options(options) => options.join(","),
            Choice::Range { from, to, step } => format!("{from},{to},{step}"),
        };
        print.text(info.key).text(info.label).text(info.group.label()).text(&options);
        print.numbers(&[0, 1, 2, 3].map(|level| settings.preset(setting, level))).number(setting.heavy_from().unwrap_or(-1.));
    }
}

#[test]
fn graphics_random_choices_on_every_device_match_old_game() {
    // Arrange
    let (mut dice, mut print) = (Dice::new(18), Digest::new());
    let homes = (0..8).map(|bits| [bits & 4 > 0, bits & 2 > 0, bits & 1 > 0]);

    // Act
    for [is_mobile, has_full_effects, is_weak] in homes {
        for name in GPUS {
            let device = Device::recognize(name, is_mobile);
            print.text(gpu_model(name)).numbers(&[device.is_software, device.is_apple_desktop, device.is_integrated].map(flag));
        }
        let mut care = Care::new(0);
        if is_weak {
            care.weaken();
        }
        let settings = GraphicsSettings::new(SettingsHome { is_mobile, has_full_effects, pixel_ratio: 2. }, 1);
        describe_settings(&mut print, &settings);
        let mut graphics = Graphics::new(Device::recognize("Apple M2", is_mobile), care, settings, 1);
        let all: Vec<Setting> = Setting::all().collect();
        for _ in 0..400 {
            let (action, setting) = (dice.below(12), all[dice.below(30) as usize]);
            let level = graphics.requested;
            match action {
                0 => graphics.apply(dice.below(4) as usize, None),
                1 => graphics.settings.reset(setting, level),
                2 if dice.below(5) == 0 => graphics.settings.reset_all(level),
                2 => {}
                3 => graphics.settings.reset_for_level(level),
                _ => {
                    let value = match setting.info().choice {
                        Choice::Options(_) => f64::from(dice.below(5)),
                        Choice::Range { from, to, .. } => dice.between(from - 0.1, to + 0.1),
                    };
                    print.number(flag(graphics.settings.choose(setting, value, level)));
                }
            }
            let window = [300 + dice.below(4000), 300 + dice.below(2400)].map(f64::from);
            let values: Vec<f64> = all.iter().map(|&setting| graphics.settings[setting]).collect();
            let chosen: Vec<f64> = all.iter().map(|&setting| flag(graphics.settings.is_chosen(setting))).collect();
            print.numbers(&values).numbers(&chosen);
            let (economy, is_light) = (f64::from(graphics.economy), flag(graphics.is_light_desktop()));
            print.numbers(&[graphics.level() as f64, economy, graphics.resolution_scale, is_light]);
            let (width, height) = graphics.frame_size(window[0], window[1]);
            print.numbers(&[width, height]);
        }
    }

    // Assert
    assert_eq!(print.hex(), REFERENCE["quality"]);
}
