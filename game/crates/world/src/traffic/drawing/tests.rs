use std::sync::LazyLock;

use render::device::Device;
use render::quality::{Care, Graphics};
use render::scene::Scene;
use render::settings::{GraphicsSettings, Setting, SettingsHome};
use render::shared_uniforms::SharedUniforms;
use serde_json::Value;
use shared::city::City;
use shared::digest::Digest;
use shared::js;
use shared::random::SeededRandom;

use super::*;
use crate::traffic::trams::{TramPlace, TramSection};
use crate::traffic::wires::wires_near;

static REFERENCE: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../../tests/traffic.json")).unwrap());

static CITY: LazyLock<City> = LazyLock::new(|| {
    let read = |name: &str| std::fs::read(format!("{}/../../../client/data/{name}", env!("CARGO_MANIFEST_DIR"))).unwrap();
    City::decode(&read("city.bin"), &read("roads/routes.json")).unwrap()
});

const STEP: f64 = 1.0 / 30.0;

fn viewer(x: f64, y: f64) -> Viewer {
    Viewer { x, y, ground: 0.0, yaw: 0.0, eye_height: 2.0, is_walking: true }
}

fn numbers(count: usize, copies: &[f32]) -> Vec<f64> {
    std::iter::once(count as f64).chain(copies.iter().map(|number| f64::from(*number) + 0.0)).collect()
}

#[test]
#[cfg(target_arch = "aarch64")]
fn sparks_from_trolleybus_and_tram_match_old_game() {
    // Arrange
    let expected = &REFERENCE["искры"];
    let road = &CITY.roads[expected["road"].as_u64().unwrap() as usize];
    let segment = expected["segment"].as_u64().unwrap() as usize;
    let (start, end) = (road.point(segment), road.point(segment + 1));
    let length = js::hypot(&[end[0] - start[0], end[1] - start[1]]);
    let (dx, dy) = ((end[0] - start[0]) / length, (end[1] - start[1]) / length);
    let offset = road.width / 2.0 - 3.4;
    let mut drawing = VehicleDrawing::new();
    let (mut look, mut tram_look) = (CarLook::default(), TramLook::default());
    let mut tram = StreetTram::new(1, 0.4, 0.0);
    (tram.height, tram.speed) = (Some(0.2), 8.0);
    let mut random = SeededRandom::new(77);
    let mut seconds = vec![];
    let mut second = Digest::new();

    // Act
    for step in 1..=1200 {
        let time = f64::from(step) * STEP;
        let way = (time * 7.0) % length;
        tram.path_distance = time * 8.0;
        let (x, y) = (start[0] + 20.0, start[1] + 10.0 + (tram.path_distance % 150.0));
        let sections = [TramSection { x, y, yaw: 0.0 }, TramSection { x, y: y - 14.0, yaw: 0.1 }];
        tram.place = Some(TramPlace { x, y, heading: [0.0, 1.0], distance: 0.0, sections });
        let bus = DrawnCar {
            x: start[0] + dx * way + dy * offset,
            y: start[1] + dy * way - dx * offset,
            z: 0.5,
            yaw: js::atan2(dx, dy),
            pitch: 0.0,
            speed: 7.0,
            kind: VehicleKind::Bus,
            color_seed: 0.2,
            scale: [1.0; 3],
            is_body_hidden: false,
            lights: 0,
            bus: Some(BusRoute { id: 5, road }),
        };
        let view = VehicleView {
            dt: STEP,
            viewer: viewer(bus.x - 10.0, bus.y),
            quality: 2,
            is_weak: false,
            screen_rows: Some(1080.0),
            is_winter: false,
            parked_version: 0.0,
        };
        let (mut frame, _) = drawing.copies.start_frame(&view, StreetState::Open, &mut std::iter::empty());
        frame.push_tram(&mut tram, &mut tram_look, false, &mut random);
        look.follow(&bus.motion(0.0), frame.dt, &|_, _| false);
        let bus = DrawnCar { lights: look.light_flags(), ..bus };
        frame.push_bus(&bus, bus.bus.unwrap(), &mut look, &mut random);
        let pools: Vec<f64> = drawing.pools().iter().flat_map(|pool| numbers(pool.count(), pool.copies())).collect();
        second.numbers(&pools).numbers(&numbers(drawing.lamps().count(), drawing.lamps().copies()));
        if step % 30 == 0 {
            seconds.push(std::mem::replace(&mut second, Digest::new()).hex());
        }
    }

    // Assert
    let expected: Vec<&str> = expected["seconds"].as_array().unwrap().iter().map(|print| print.as_str().unwrap()).collect();
    assert_eq!(seconds, expected);
}

#[test]
#[cfg(target_arch = "aarch64")]
fn wires_near_roads_match_old_game() {
    // Act
    let count = CITY.roads.len();
    let wires = (0..20000).flat_map(|i: usize| {
        let road = &CITY.roads[(i * 7919) % count];
        let [x, y] = road.point((i * 31) % road.point_count());
        let n = i as f64;
        let wires = wires_near(road, x + (n * 1.37) % 24.0 - 12.0, y + (n * 2.11) % 24.0 - 12.0);
        wires.map_or(vec![-1.0], |wires| vec![wires.x, wires.y, wires.height, wires.side[0], wires.side[1]])
    });
    let wires: Vec<f64> = wires.map(|number| number + 0.0).collect();

    // Assert
    assert_eq!(Digest::new().numbers(&wires).hex(), REFERENCE["провода"].as_str().unwrap());
}

/// Сцена без видеокарты.
fn bare_scene(is_mobile: bool) -> Scene {
    let home = SettingsHome { is_mobile, has_full_effects: true, pixel_ratio: 1.0 };
    let device = Device { is_mobile, ..Device::default() };
    Scene::new(SharedUniforms::default(), Graphics::new(device, Care::new(0), GraphicsSettings::new(home, 2), 2), None)
}

#[test]
fn show_parked_cars_puts_their_copies_into_scene() {
    // Arrange
    let mut scene = bare_scene(false);
    scene.graphics.settings.choose(Setting::Lights, 1., 2);
    let mut drawing = VehicleDrawing::new();
    let meshes = VehicleMeshes::new(&mut scene, &drawing);
    let cars = [10.0, -8.0, 0.0, 0.1, 14.0, -8.0, 1.0, 0.4, 180.0, -60.0, 1.0, 0.1];
    let view = VehicleView {
        dt: STEP,
        viewer: viewer(0.0, 0.0),
        quality: 2,
        is_weak: false,
        screen_rows: None,
        is_winter: false,
        parked_version: 0.0,
    };

    // Act
    let mut heroes = vec![];
    for _ in 0..2 {
        let mut tiles = std::iter::once(ParkedTile { origin: [0.0, 0.0], cars: &cars });
        let (_, hero) = drawing.copies.start_frame(&view, StreetState::Open, &mut tiles);
        heroes.push(hero);
        meshes.show(&mut scene, &drawing, &view, hero);
    }

    // Assert
    assert_eq!(heroes.iter().flatten().count(), 1);
    assert_eq!(drawing.pools().iter().map(Pool::count).sum::<usize>(), 3);
    for (pool, copies) in drawing.pools().iter().zip(&meshes.pools) {
        assert_eq!(scene.meshes[copies.mesh].is_on, pool.count() > 0);
        assert_eq!(copies.numbers(&scene), pool.copies());
    }
    assert_eq!(drawing.lamps().count(), 2);
    assert_eq!(meshes.lamp_strength.number(), 1.);
    assert!(scene.store[meshes.lamps].is_visible && !scene.store[meshes.lamps].is_culled);
}

#[test]
fn hide_shown_cars_turns_their_meshes_off() {
    // Arrange
    let mut scene = bare_scene(true);
    let mut drawing = VehicleDrawing::new();
    let meshes = VehicleMeshes::new(&mut scene, &drawing);
    let view = VehicleView {
        dt: STEP,
        viewer: viewer(0.0, 0.0),
        quality: 1,
        is_weak: false,
        screen_rows: None,
        is_winter: true,
        parked_version: 0.0,
    };
    let mut tiles = std::iter::once(ParkedTile { origin: [0.0, 0.0], cars: &[10.0, -8.0, 0.0, 0.1] });
    drawing.copies.start_frame(&view, StreetState::Open, &mut tiles);
    meshes.show(&mut scene, &drawing, &view, None);
    let is_any_on = |scene: &Scene| meshes.pools.iter().any(|copies| scene.meshes[copies.mesh].is_on);
    let was_on = is_any_on(&scene);

    // Act
    meshes.hide(&mut scene);

    // Assert
    assert!(was_on);
    assert!(!is_any_on(&scene));
}

#[test]
fn upgrade_cars_replaces_light_shader_of_every_copy() {
    // Arrange
    let mut scene = bare_scene(false);
    let meshes = VehicleMeshes::new(&mut scene, &VehicleDrawing::new());
    let is_light = |scene: &Scene| {
        let materials = meshes.pools.iter().map(|copies| scene.meshes[copies.mesh].main);
        materials.map(|material| scene.store[material].fragment().contains("#define LITE\n")).collect::<Vec<_>>()
    };
    let was_light = is_light(&scene);

    // Act
    VehicleMeshes::upgrade_cars(&mut scene);

    // Assert
    assert!(was_light.iter().all(|is_light| *is_light));
    assert!(!is_light(&scene).contains(&true));
}
