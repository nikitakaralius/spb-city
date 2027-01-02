//! Сверка неба, волн и погоды со старой игрой бит в бит. Отпечатки снимает `game/tools/weather-reference.ts`.
#![cfg(target_arch = "aarch64")]

mod support;

use gpu::scene::{Node, Store};
use render::sky::{WeatherKind, sky_under_weather};
use render::time_of_day::{Sky, TimeOfDay};
use render::water::{Sea, SeaMap, WakeBoat, sin_hash, wake_height, wave_shader};
use render::weather::{Weather, WeatherFrame, WeatherStage, WeatherViewer};
use shared::digest::{Dice, Digest};
use shared::js;
use shared::math::Vec3;
use shared::random::SeededRandom;
use std::cell::Cell;
use std::rc::Rc;
use support::*;

const REFERENCE: &str = include_str!("weather.json");

fn row_of(sky: &Sky) -> Vec<f64> {
    let mut row = vec![sky.azimuth, sky.elevation];
    for color in [sky.sun, sky.zenith, sky.horizon, sky.anti_sun_horizon, sky.glow, sky.ambient_top, sky.ambient_bottom] {
        row.extend(color);
    }
    row.extend([sky.night, sky.lit_windows, sky.exposure, sky.exposure_key, sky.clouds, sky.winter, sky.wetness]);
    row.extend(sky.highlight_tint);
    row.extend(sky.shadow_tint);
    row.push(sky.saturation);
    row
}

#[test]
fn sky_under_weather_every_time_and_kind_matches_old_game() {
    // Arrange
    let mut digest = Digest::new();

    // Act
    for time in TimeOfDay::ALL {
        for kind in WeatherKind::ALL {
            for is_drying in [false, true] {
                let row = row_of(&sky_under_weather(time.sky(), kind, is_drying));
                dump(&format!("{} {} {is_drying}", time.key(), kind.key()), &row);
                digest.numbers(&row);
            }
        }
    }

    // Assert
    assert_eq!(digest.hex(), print_of(REFERENCE, "sky"));
}

#[test]
fn sky_under_weather_clear_and_dry_keeps_preset() {
    // Arrange
    let preset = TimeOfDay::Day.sky();

    // Act
    let sky = sky_under_weather(preset, WeatherKind::Clear, false);

    // Assert
    assert_eq!(sky, preset);
}

#[test]
fn wake_height_random_boats_matches_old_game() {
    // Arrange
    let mut dice = Dice::new(2);
    let mut digest = Digest::new();

    // Act
    for _ in 0..3000 {
        let boats = [(); 3].map(|()| WakeBoat {
            x: dice.between(-60.0, 60.0),
            y: dice.between(-60.0, 60.0),
            heading: dice.between(-9.0, 9.0),
            speed: dice.between(0.0, 14.0),
        });
        digest.number(wake_height(&boats, dice.between(-60.0, 60.0), dice.between(-60.0, 60.0)));
    }

    // Assert
    assert_eq!(digest.hex(), print_of(REFERENCE, "wake"));
}

#[test]
fn wave_shader_text_matches_old_game() {
    // Arrange
    let mut digest = Digest::new();

    // Act
    digest.text(wave_shader());

    // Assert
    assert_eq!(digest.hex(), print_of(REFERENCE, "waveShader"));
}

fn read_waves(sea: &mut Sea, dice: &mut Dice, digest: &mut Digest, rounds: u32, reach: f64) {
    for round in 0..rounds {
        let [x, y] = [(); 2].map(|()| dice.between(-reach, reach));
        if round % 40 == 0 {
            sea.add_big_wave(x + 30.0, y - 20.0, dice.between(0.2, 3.0));
        }
        if round % 10 == 0 {
            sea.set_time(sea.time() + dice.between(0.0, 2.0));
        }
        let [east, north] = sea.flow(x, y);
        let waves = [sea.height(x, y), sea.height_at(x, y, round.into()), sea.ice_cover(x, y), sea.openness(x, y)];
        digest.numbers(&[&waves[..], &[sin_hash(x, y), east, north]].concat());
    }
}

#[test]
fn sea_waves_and_map_match_old_game() {
    // Arrange
    let mut sea = Sea::default();
    let mut dice = Dice::new(3);
    let mut digest = Digest::new();

    // Act
    read_waves(&mut sea, &mut dice, &mut digest, 200, 400.0);
    let (width, height) = (1300usize, 1340usize);
    let mask: Vec<u8> = (0..width * height)
        .map(|at| {
            let (column, row) = (at % width, at / width);
            let is_bay = (column as f64 - 300.0).hypot(row as f64 - 500.0) < 260.0;
            let is_river = (row as f64 - 700.0 - column as f64 * 0.2).abs() < 9.0;
            match (is_bay || is_river, column * row % 7) {
                (true, _) => 255,
                (_, 0) => 60,
                _ => 0,
            }
        })
        .collect();
    let mut rivers: Vec<Vec<f64>> = (0..12)
        .map(|_| {
            let (mut x, mut y) = (dice.between(-15500.0, 17000.0), dice.between(-16500.0, 16500.0));
            (0..20)
                .flat_map(|_| {
                    x += dice.between(-700.0, 700.0);
                    y += dice.between(-700.0, 700.0);
                    [x, y]
                })
                .collect()
        })
        .collect();
    rivers.push(vec![0.0, 0.0, 0.0, 0.0, 10.0, 10.0]);
    let map = SeaMap::new(&mask, width, &rivers);
    digest.numbers(map.pixels());
    sea.map = Some(map);
    sea.flood = 0.7;
    sea.wave_strength = 1.3;
    read_waves(&mut sea, &mut dice, &mut digest, 3000, 17500.0);

    // Assert
    assert_eq!(digest.hex(), print_of(REFERENCE, "waves"));
}

/// Сколько кадров и что поменять перед ними. Пустое остаётся как было.
#[derive(Clone, Copy, Default)]
struct Step {
    frames: u32,
    kind: Option<WeatherKind>,
    time: Option<TimeOfDay>,
    quality: Option<u8>,
    has_clouds: Option<bool>,
    lens: Option<f64>,
    is_in_car: Option<bool>,
    is_lite: Option<bool>,
    eye: Option<f64>,
    is_hurried: bool,
    bakes: Option<usize>,
}

fn frames(frames: u32) -> Step {
    Step { frames, ..Step::default() }
}

fn show_sky(shared: &gpu::scene::Uniforms, goal: &Sky, frame: u32) {
    goal.load_colors(shared);
    shared.set("uSun", Vec3::new(0.3 + 0.0002 * f64::from(frame), goal.elevation / 90.0, -0.4));
    shared.set("uNight", goal.night);
    shared.set("uWinter", goal.winter);
}

fn play(name: &str, seed: u32, steps: &[Step]) {
    // Arrange
    let shared = shared_uniforms();
    let mut store = Store::new();
    let scene = store.add_node(Node::scene());
    let mut random = SeededRandom::new(seed);
    let mut moves = Dice::new(seed);
    let mut digest = Digest::new();
    let count = Rc::new(Cell::new(0));
    let mut workshop = Recorder::new({
        let count = Rc::clone(&count);
        move |material| material * 3 < count.get()
    });
    let mut weather = Weather::new(&shared);
    let mut frame = WeatherFrame {
        now: 3.0,
        viewer: WeatherViewer { x: 100.0, y: 200.0, ground: 1.0, eye_height: 1.7, ..WeatherViewer::default() },
        water_level: -2.2,
        quality: 2,
        lens: 1.0,
        is_city_graphics: true,
        aspect: 1600.0 / 900.0,
        ..WeatherFrame::default()
    };
    let (mut time, mut height) = (TimeOfDay::Day, 10.0);
    let mut goal;
    weather.goal(time);
    let mut clock = frame.now;

    // Act
    for step in steps {
        if let Some(kind) = step.kind {
            weather.set(kind);
        }
        time = step.time.unwrap_or(time);
        if step.is_hurried {
            weather.hurry(clock);
        }
        frame.quality = step.quality.unwrap_or(frame.quality);
        frame.has_volume_clouds = step.has_clouds.unwrap_or(frame.has_volume_clouds);
        frame.lens = step.lens.unwrap_or(frame.lens);
        frame.is_in_car = step.is_in_car.unwrap_or(frame.is_in_car);
        frame.is_lite = step.is_lite.unwrap_or(frame.is_lite);
        frame.bakes_left = step.bakes.unwrap_or(frame.bakes_left);
        height = step.eye.unwrap_or(height);
        goal = weather.goal(time);
        for i in 0..step.frames {
            frame.dt = moves.between(0.004, 0.05);
            clock += frame.dt;
            // часы старой игры идут в миллисекундах, отсюда округление
            frame.now = clock * 1000.0 / 1000.0;
            let viewer = &mut frame.viewer;
            viewer.x += moves.between(-3.0, 9.0);
            viewer.y += moves.between(-9.0, 3.0);
            viewer.yaw = moves.between(-3.0, 3.0);
            viewer.pitch = moves.between(-1.0, 1.0);
            viewer.eye_height = if i % 90 < 60 { 1.7 } else { 80.0 };
            frame.eye = Vec3::new(viewer.x, height, -viewer.y);
            show_sky(&shared, &goal, i);
            let stage = &mut WeatherStage { workshop: &mut workshop, store: &mut store, scene, shared: &shared, random: &mut random };
            let news = weather.step(stage, &frame);
            if news.has_dried {
                goal = weather.goal(time);
            }
            weather.light_by_flash(&shared);
            weather.show(&mut store, i % 2 == 0);

            let mut print = Digest::new();
            workshop.note_frame(&mut print, &count.get().to_string(), &store, &shared);
            for child in store[scene].children().to_vec() {
                note_node(&mut print, &store, child);
            }
            let thunder: Vec<f64> = news.thunder.into_iter().collect();
            let row = [&[weather.pour(), weather.flash(), goal.wetness, thunder.len() as f64], &thunder[..]].concat();
            dump("weather", &row);
            print.numbers(&row);
            count.set(count.get() + 1);
            digest.text(&print.hex());
        }
    }
    let mut shapes = Digest::new();
    for child in store[scene].children() {
        let geometry = &store[store[*child].geometry().unwrap()];
        for (_, attribute) in geometry.attributes() {
            note_buffer(&mut shapes, &attribute.buffer);
        }
        match geometry.index() {
            Some(index) => note_buffer(&mut shapes, index),
            None => _ = shapes.numbers::<f64>(&[]),
        }
    }
    for key in &workshop.materials {
        let material = &store[*key];
        let is_screen = &**material.vertex() == gpu::shaders::engine::page::shaders::postprocess::SCREEN_VERT;
        shapes.text(if is_screen { "screen" } else { material.vertex() }).text(material.fragment());
    }

    // Assert
    assert_eq!(js::to_text(count.get().into()), print_of(REFERENCE, &format!("{name}Frames")));
    assert_eq!(shapes.hex(), print_of(REFERENCE, &format!("{name}Shapes")));
    assert_eq!(digest.hex(), print_of(REFERENCE, name));
}

#[test]
fn weather_step_full_clouds_matches_old_game() {
    let set = |count: u32, change: fn(&mut Step)| {
        let mut step = frames(count);
        change(&mut step);
        step
    };
    play(
        "full",
        11,
        &[
            frames(5),
            set(60, |step| step.kind = Some(WeatherKind::Cloud)),
            set(200, |step| (step.kind, step.has_clouds) = (Some(WeatherKind::Storm), Some(true))),
            frames(300),
            set(120, |step| step.eye = Some(1300.0)),
            set(60, |step| (step.eye, step.quality) = (Some(1700.0), Some(3))),
            set(60, |step| (step.eye, step.kind, step.time) = (Some(20.0), Some(WeatherKind::Clear), Some(TimeOfDay::Night))),
            set(40, |step| (step.is_hurried, step.kind, step.time) = (true, Some(WeatherKind::Aurora), Some(TimeOfDay::Winter))),
            set(90, |step| (step.kind, step.quality) = (Some(WeatherKind::Snow), Some(1))),
            set(90, |step| (step.kind, step.time, step.is_in_car) = (Some(WeatherKind::Rain), Some(TimeOfDay::Dusk), Some(true))),
            set(60, |step| {
                (step.quality, step.is_in_car, step.has_clouds, step.eye) = (Some(0), Some(false), Some(false), Some(1500.0));
            }),
            set(60, |step| (step.lens, step.quality, step.eye) = (Some(0.0), Some(2), Some(30.0))),
            set(3000, |step| step.kind = Some(WeatherKind::Clear)),
        ],
    );
}

#[test]
fn weather_step_lite_clouds_matches_old_game() {
    let set = |count: u32, change: fn(&mut Step)| {
        let mut step = frames(count);
        change(&mut step);
        step
    };
    play(
        "lite",
        12,
        &[
            set(3, |step| step.is_lite = Some(true)),
            set(80, |step| step.kind = Some(WeatherKind::Cloud)),
            set(120, |step| (step.kind, step.time, step.quality) = (Some(WeatherKind::Storm), Some(TimeOfDay::White), Some(0))),
            set(60, |step| step.bakes = Some(3)),
            set(60, |step| step.bakes = Some(0)),
            set(40, |step| (step.is_hurried, step.kind, step.time) = (true, Some(WeatherKind::Snow), Some(TimeOfDay::Frost))),
            set(60, |step| (step.kind, step.time) = (Some(WeatherKind::Aurora), Some(TimeOfDay::Winter))),
            set(200, |step| (step.kind, step.time) = (Some(WeatherKind::Clear), Some(TimeOfDay::Dawn))),
            set(50, |step| step.is_lite = Some(false)),
        ],
    );
}
