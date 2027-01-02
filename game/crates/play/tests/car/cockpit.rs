//! Салон «Классики»: сетка, атлас и подвижные детали сверяются со старой игрой. Снимает `game/tools/cockpit-reference.ts`.

use std::collections::HashMap;

use canvas::Studio;
use play::car::{
    CockpitMotion, CockpitWeather, MirrorCar, PlayerCar, TurnSignal, WallClock, cabin_to_screen, cockpit_mesh, dashboard_atlas,
    windshield_glass,
};
use serde::Deserialize;
use shared::digest::Digest;
use shared::math::{Mat4, Vec3};

const ACCURACY: f64 = 1e-6;

#[derive(Deserialize)]
struct Prints {
    cabin: HashMap<String, serde_json::Value>,
    glass: HashMap<String, serde_json::Value>,
    atlas: String,
}

#[derive(Deserialize)]
struct Frame {
    car: [f64; 16],
    hand: u8,
    signal: u8,
    dt: f64,
    cars: Vec<[f64; 4]>,
    weather: [f64; 4],
    camera: [f64; 3],
    clicks: Vec<u8>,
    parts: Option<Vec<f64>>,
    #[serde(default)]
    numbers: Vec<f64>,
    rain: Option<[f64; 4]>,
    from_screen: Option<[f64; 16]>,
    to_screen: Option<[f64; 16]>,
}

#[derive(Deserialize)]
struct Reference {
    prints: Prints,
    frames: Vec<Frame>,
}

fn reference() -> Reference {
    serde_json::from_str(include_str!("cockpit.json")).unwrap()
}

fn digest<T: Copy + Into<f64>>(numbers: &[T]) -> serde_json::Value {
    Digest::new().numbers(numbers).hex().into()
}

#[track_caller]
fn assert_close(what: &str, frame: usize, actual: &[f64], expected: &[f64]) {
    assert_eq!(actual.len(), expected.len(), "{what}, кадр {frame}");
    for (index, (a, b)) in actual.iter().zip(expected).enumerate() {
        assert!((a - b).abs() <= ACCURACY, "{what}[{index}], кадр {frame}: {a}, в старой игре {b}");
    }
}

#[test]
fn cockpit_mesh_built_matches_old_game() {
    // Arrange
    let Prints { cabin, glass, .. } = reference().prints;

    // Act
    let mesh = cockpit_mesh();
    let (corners, places) = windshield_glass();

    // Assert
    assert_eq!(serde_json::json!(mesh.positions.len()), cabin["vertices"]);
    assert_eq!(digest(&mesh.indices), cabin["index"], "номера");
    assert_eq!(digest(mesh.colors.as_flattened()), cabin["color"], "краски");
    assert_eq!(digest(mesh.details.as_flattened()), cabin["aT"], "детали");
    assert_eq!(digest(mesh.positions.as_flattened()), cabin["position"], "точки");
    assert_eq!(digest(mesh.normals.as_flattened()), cabin["normal"], "нормали");
    assert_eq!(digest(corners.as_flattened()), glass["position"], "стекло");
    assert_eq!(digest(places.as_flattened()), glass["aB"], "места на стекле");
}

#[test]
fn dashboard_atlas_drawn_makes_same_canvas_calls() {
    // Arrange
    let Prints { atlas, .. } = reference().prints;

    // Act
    let pixels = dashboard_atlas(&Studio::fingerprint(), WallClock { hours: 16, minutes: 25 });

    // Assert
    assert_eq!(digest(&pixels), atlas);
}

fn put(car: &mut PlayerCar, frame: &Frame) -> TurnSignal {
    let state = &mut car.state;
    let values = frame.car;
    [state.x, state.y, state.ground, state.heading] = [values[0], values[1], values[2], values[3]];
    [state.pitch, state.roll, state.slope_pitch, state.slope_roll] = [values[4], values[5], values[6], values[7]];
    [state.heave, state.speed, state.drive.rpm, state.steer_angle] = [values[8], values[9], values[10], values[11]];
    state.drive.gear = values[12] as _;
    [state.drive.shift_time, state.forward_acceleration, state.yaw_rate] = [values[13], values[14], values[15]];
    state.is_handbrake_on = frame.hand == 1;
    match frame.signal {
        4 => TurnSignal::Left,
        2 => TurnSignal::Right,
        _ => TurnSignal::Off,
    }
}

#[test]
fn cockpit_motion_same_ride_moves_parts_like_old_game() {
    // Arrange
    let frames = reference().frames;
    let mut motion = CockpitMotion::default();
    let mut car = PlayerCar::default();
    let mut compared = 0;

    for (number, frame) in frames.iter().enumerate() {
        let signal = put(&mut car, frame);
        let [pouring, snowfall, night, time] = frame.weather;
        let camera = Vec3::new(frame.camera[0], frame.camera[1], frame.camera[2]);
        let cars = frame.cars.iter().map(|&[x, y, color_seed, bus]| MirrorCar { x, y, color_seed, is_bus: bus == 1.0 });

        // Act
        let weather = CockpitWeather { pouring, snowfall, night, time };
        let (pose, click) = motion.step((&car.state, signal), (&car.body_matrix(), camera), &weather, cars, frame.dt);

        // Assert
        assert_eq!(click.map(u8::from).into_iter().collect::<Vec<_>>(), frame.clicks, "щелчок, кадр {number}");
        let Some(parts) = &frame.parts else { continue };
        let actual: Vec<f64> = pose.parts[..8].iter().flat_map(|part| part.elements).collect();
        assert_close("детали", number, &actual, parts);
        let cars = pose.mirror_cars.iter().flat_map(|&slot| if slot[3] == 0.0 { [0.0; 4] } else { slot });
        let numbers: Vec<f64> = pose.lights.into_iter().chain(cars).chain([pose.time, pose.speed]).collect();
        assert_close("числа", number, &numbers, &frame.numbers);
        assert_eq!(pose.rain.is_some(), frame.rain.is_some(), "дождь, кадр {number}");
        assert_close("стекло", number, &pose.rain.unwrap_or_default(), &frame.rain.unwrap_or_default());
        let to_screen = cabin_to_screen(&Mat4 { elements: frame.to_screen.unwrap() }, camera);
        assert_close("экран", number, &to_screen.elements, &frame.from_screen.unwrap());
        compared += 1;
    }
    assert!(compared > 30, "сверено {compared}");
}
