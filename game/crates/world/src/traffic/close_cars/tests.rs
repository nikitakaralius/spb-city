use std::sync::LazyLock;

use gpu::scene::Body;
use render::device::Device;
use render::quality::{Care, Graphics};
use render::scene::Scene;
use render::settings::{GraphicsSettings, SettingsHome};
use render::shared_uniforms::SharedUniforms;
use serde_json::{Value, json};
use shared::digest::Digest;
use shared::js;

use super::*;

static REFERENCE: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../../tests/close_cars.json")).unwrap());

fn read(name: &str) -> Vec<u8> {
    std::fs::read(format!("{}/../../../client/models/{name}.glb", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

fn print(rows: &[f32]) -> String {
    Digest::new().numbers(&rows.iter().map(|number| f64::from(*number)).collect::<Vec<_>>()).hex()
}

fn print_indices(parts: &[&[u32]]) -> String {
    let mut digest = Digest::new();
    for part in parts {
        digest.numbers(&part.iter().map(|index| f64::from(*index)).collect::<Vec<_>>());
    }
    digest.hex()
}

fn describe(body: &BodyMesh) -> Value {
    json!([
        body.positions.len(),
        body.indices.len(),
        print(body.positions.as_flattened()),
        print(body.normals.as_flattened()),
        print(body.colors.as_flattened()),
        print(body.hubs.as_flattened()),
        print_indices(&[&body.indices]),
    ])
}

#[test]
#[cfg(target_arch = "aarch64")]
fn bodies_match_old_game() {
    for (model, profile) in vehicles().iter().enumerate() {
        // Act
        let body = if profile.is_stock { classic_body(profile) } else { read_vehicle(profile, &read(profile.id)).unwrap() };
        let [solid, glass] = body.separate_panes();

        // Assert
        let id = profile.id;
        assert_eq!(describe(&body), REFERENCE[format!("кузов {id}")], "{id}");
        assert_eq!(json!([solid.len(), glass.len(), print_indices(&[&solid, &glass])]), REFERENCE[format!("стёкла {id}")], "{id}");
        assert_eq!(describe(&interior(model)), REFERENCE[format!("салон {id}")], "{id}");
    }
}

#[test]
#[cfg(target_arch = "aarch64")]
fn seated_people_match_old_game() {
    for look in 0..8 {
        assert_eq!(describe(&seated_player(look, true)), REFERENCE[format!("водитель {look}")], "{look}");
        assert_eq!(describe(&seated_player(look, false)), REFERENCE[format!("пассажир {look}")], "{look}");
    }
}

#[test]
fn read_vehicle_of_other_layout_is_refused() {
    // Act
    let gun = read_vehicle(&vehicles()[1], &read("APC9_TastyTony"));
    let nothing = read_vehicle(&vehicles()[1], &[]);

    // Assert
    assert_eq!(gun, Err(UnexpectedLayout));
    assert_eq!(nothing, Err(UnexpectedLayout));
}

/// Включённые сетки: сколько точек и номеров, место в очереди и числа шейдера; порядок по числам.
fn shown_meshes(scene: &Scene, meshes: &CloseCarMeshes) -> Vec<Vec<f64>> {
    let mut rows: Vec<Vec<f64>> = meshes
        .layers()
        .flat_map(|layer| layer.meshes.iter().enumerate().map(move |(part, mesh)| (layer, part, &scene.meshes[*mesh])))
        .filter(|(_, _, mesh)| mesh.is_on)
        .map(|(layer, part, mesh)| {
            let Body::Mesh { geometry, .. } = &scene.store[mesh.node].body else { panic!("это сетка") };
            let geometry = &scene.store[*geometry];
            let rank = if part == 2 { mesh.sort_rank } else { 0.0 };
            let mut row = vec![geometry.get("position").unwrap().count() as f64, geometry.index().unwrap().numbers().len() as f64, rank];
            for uniform in [&layer.place, &layer.chassis, &layer.wheels, &layer.lights, &layer.seat] {
                let value = uniform.vec4();
                row.extend([value.x, value.y, value.z, value.w].map(|number| f64::from(number as f32) + 0.0));
            }
            row
        })
        .collect();
    rows.sort_by(|a, b| a.partial_cmp(b).unwrap());
    rows
}

#[test]
#[cfg(target_arch = "aarch64")]
fn frames_of_close_cars_match_old_game() {
    // Arrange
    let home = SettingsHome { is_mobile: false, has_full_effects: true, pixel_ratio: 1.0 };
    let graphics = Graphics::new(Device::default(), Care::new(0), GraphicsSettings::new(home, 2), 2);
    let mut scene = Scene::new(SharedUniforms::default(), graphics, None);
    let mut meshes = CloseCarMeshes::new(read).unwrap();
    let mut close_cars = CloseCars::default();
    let mut crew = Crew { me: 1, ..Crew::default() };
    let mut hidden: Vec<i32> = vec![];

    for (step, expected) in REFERENCE["кадры"].as_array().unwrap().iter().enumerate() {
        let n = step as f64;
        let time = n / 30.0;
        let is_riding = step >= 160;
        let seat = |id, driver, seat, model| Occupant { id, driver, seat, model };
        crew.rows = vec![if is_riding { seat(1, 3, 2, 1) } else { seat(1, 1, 0, 1) }, seat(20, 1, 1, 1)];
        crew.rows.extend((0..11).map(|i| seat(i + 2, i + 2, 0, i as usize % 5)));
        crew.rows.extend([seat(21, 4, 3, 2), seat(22, 4, 4, 2)]);
        crew.project((0..11).map(|i| {
            let k = f64::from(i);
            let y = js::sin(time + k) * 9.0;
            (i + 2, CabinPose { x: k * 11.0 + time * (k - 4.0), y, height: 0.15 + k * 0.01, yaw: k * 0.6 + time * 0.2 })
        }));
        let mut car = CarState::new();
        (car.x, car.y, car.ground, car.heading) = (n * 0.5, 3.0, 0.2, time * 0.3);
        (car.slope_pitch, car.slope_roll, car.roll, car.pitch, car.heave) = (0.03, -0.02, 0.01, 0.015, 0.02);
        car.steer_angle = 0.3 * js::sin(time);
        (car.is_braking, car.gear) = (step % 20 > 10, if step % 50 > 40 { -1 } else { 2 });
        let mode = step / 40 % 4;
        let spin = WheelSpin { front: time, rear: time * 1.1 };
        let own = match mode {
            _ if is_riding || mode < 2 => Some(OwnBody::Driven { car: &car, spin, turn_signal: [0, 2, 4][step % 3], time }),
            2 => Some(OwnBody::Parked {
                place: CabinPose { x: 5.0, y: -4.0, height: 0.1, yaw: 1.2 },
                slope_pitch: car.slope_pitch,
                slope_roll: car.slope_roll,
            }),
            _ => None,
        };
        let view = CloseView {
            eye: [n * 0.5, 3.0],
            is_inside: mode == 1,
            model: if step % 120 < 60 { 0 } else { 3 },
            own,
            has_proxy: &|id| (1..=12).contains(&id) && id != 5,
        };

        // Act
        let shown = close_cars.step(&crew, &view);
        meshes.show(&mut scene, &shown);

        // Assert
        let rows = shown_meshes(&scene, &meshes);
        hidden.clone_from(&shown.hidden);
        hidden.sort_unstable();
        let hidden: Vec<f64> = hidden.iter().map(|id| f64::from(*id)).collect();
        assert_eq!(json!([rows.len(), Digest::new().numbers(&rows.concat()).numbers(&hidden).hex()]), *expected, "кадр {step}: {rows:?}");
    }
}
