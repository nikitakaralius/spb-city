//! Сверка толпы с отпечатками старой игры: эталон снимает `game/tools/crowd-reference.ts`.
#![cfg(target_arch = "aarch64")]

use std::collections::HashMap;
use std::fmt::Write as _;

use serde_json::Value;
use shared::digest::{Dice, Digest};
use shared::js::{cos, sin};
use shared::random::{Random, SeededRandom};
use world::people::clips::Clip;
use world::people::crowd::appearance::Appearance;
use world::people::crowd::companions::{follow_leader, make_companions};
use world::people::crowd::drawing::{CrowdDrawing, CrowdMoment, PersonModelKind};
use world::people::crowd::pedestrians::PedestrianKind;
use world::people::crowd::person::{Following, People, Person, PersonId};
use world::people::crowd::person_geometry::PersonGeometry;
use world::people::crowd::plazas::{PlazaStep, Plazas};
use world::people::crowd::reactions::{Reactions, Viewer};
use world::people::crowd::water_edge::place_at_water_edge;

fn reference() -> Value {
    serde_json::from_str(include_str!("crowd.json")).unwrap()
}

fn clip_number(clip: Clip) -> f64 {
    Clip::all().position(|other| other == clip).unwrap() as f64
}

fn look_row(look: &Appearance) -> Vec<f64> {
    let mut row = vec![
        f64::from(u8::from(look.is_winter)),
        look.kind.index() as f64,
        look.height_scale,
        look.width_scale,
        f64::from(look.things),
        clip_number(look.walk_clip),
        clip_number(look.stand_clip),
        look.speed_factor,
        look.face,
        look.build_scale,
        look.cut,
    ];
    row.extend(look.outfit_colors.map(f64::from));
    row.extend(look.detail_colors.map(f64::from));
    row.extend([f64::from(u8::from(look.has_jacket)), f64::from(look.briefcase)]);
    row
}

#[test]
fn describe_any_person_matches_old_game() {
    // Arrange
    let reference = reference();
    let mut dice = Dice::new(5);
    let mut people = People::new();
    let leader = people.add(Person::new(0.5, 1.0));
    let mut digest = Digest::new();
    for round in 0..3000 {
        let mut person = Person::new(dice.unit(), dice.between(0.55, 1.1));
        person.is_kid = dice.unit() < 0.05;
        person.is_sitting = dice.unit() < 0.2;
        person.is_stationary = dice.unit() < 0.1;
        person.is_ice_fisher = dice.unit() < 0.03;
        person.following = (dice.unit() < 0.15).then_some(Following { leader, aside: 0.0, behind: 0.0, hand: None, is_tight: false });
        person.is_female = [Some(true), Some(false), None, None, None][round % 5];
        let night = dice.unit();
        // Act
        let row = look_row(&Appearance::describe(&mut person, round % 2 == 1, night));
        // Assert
        if let Some(expected) = reference["rows"].get(round) {
            let expected: Vec<f64> = serde_json::from_value(expected.clone()).unwrap();
            assert_eq!(row, expected, "человек {round}");
        }
        digest.numbers(&row);
    }
    assert_eq!(digest.hex(), reference["prints"]["looks"]);
}

fn geometry_print(geometry: &PersonGeometry) -> String {
    let mut digest = Digest::new();
    digest.numbers(geometry.positions.as_flattened());
    digest.numbers(geometry.normals.as_flattened());
    digest.numbers(geometry.parts.as_flattened()).numbers(geometry.bones.as_flattened());
    digest.numbers(&geometry.indices).hex()
}

struct Run {
    frames: Vec<String>,
    geometries: Vec<String>,
    after: f64,
}

/// Общие модели от дальней к ближней, потом типажи по номеру.
fn batch_order(kind: PersonModelKind) -> usize {
    match kind {
        PersonModelKind::Far => 0,
        PersonModelKind::Plain => 1,
        PersonModelKind::Bulky => 2,
        PersonModelKind::Pedestrian(kind, _) => 3 + kind.index(),
    }
}

/// Пишет числа кадра в файл из `DUMP`, чтобы найти первое расхождение.
fn dump(text: &str) {
    if let Ok(path) = std::env::var("DUMP") {
        std::fs::write(path, text).unwrap();
    }
}

fn run_crowd(is_winter: bool, is_lean: bool, quality: usize, seed: u32, text: &mut String) -> Run {
    let mut random = SeededRandom::new(seed);
    let mut viewer = Viewer { x: 5.0, y: -30.0, yaw: 0.4, eye_height: 1.7, is_driving: false };
    let mut now = 20.0;
    let mut drawing = CrowdDrawing::default();
    let mut reactions = Reactions::default();
    let mut plazas = Plazas::default();
    let is_walkable = |x: f64, y: f64| sin(x * 0.7) * cos(y * 0.6) < 0.8;
    let mut people = People::new();
    let mut shown: Vec<PersonId> = Vec::new();
    let mut place = Dice::new(seed + 7);
    for i in 0..70 {
        let (x, y, yaw) = (place.between(-35.0, 45.0), place.between(-75.0, 15.0), place.between(-4.0, 4.0));
        let mut person = Person::new(random.unit(), 0.92 + random.unit() * 0.14).at(x, y, 0.0, yaw);
        person.walk_speed = place.between(0.8, 1.6);
        if i % 9 == 0 {
            person.z = 0.4;
        }
        let is_at_water = i % 6 == 0 && place_at_water_edge(&mut person, [1.0, 0.0], &|x, _| x > 40.0, &mut random);
        let id = people.add(person);
        shown.push(id);
        if !is_at_water {
            shown.extend(make_companions(&mut people, id, &mut random));
        }
    }
    for i in 0..18 {
        let (x, y) = (place.between(-15.0, 25.0), place.between(-50.0, -10.0));
        let person = Person { is_sitting: true, sits_in_pair: i % 3 == 0, ..Person::new(place.unit(), 0.94) };
        shown.push(people.add(person.at(x, y, 0.0, f64::from(i))));
    }
    let mut frames = Vec::new();
    let mut geometries = HashMap::new();
    for frame in 0..240 {
        let dt = [1.0 / 30.0, 1.0 / 60.0, 0.05, 0.02][frame % 4];
        now += dt;
        let speed = if frame % 80 < 40 { 5.0 } else { 1.2 };
        viewer.yaw += 0.01;
        viewer.x += sin(viewer.yaw) * speed * dt;
        viewer.y += cos(viewer.yaw) * speed * dt;
        viewer.eye_height = if frame % 100 > 90 { 20.0 } else { 1.7 };
        reactions.track_player(&viewer, dt, frame % 7 != 0);
        for &id in &shown {
            let person = people.get(id).unwrap();
            if person.is_sitting {
                continue;
            }
            let is_follower = person.following.is_some();
            if is_follower {
                follow_leader(&mut people, id, dt, &is_walkable);
            }
            reactions.update_person(&mut people, id, &viewer, now, dt, &mut random);
            let person = people.get_mut(id).unwrap();
            if !is_follower && person.walk_speed != 0.0 && person.act.is_none() {
                person.speed = person.walk_speed;
                person.x += sin(person.heading()) * person.walk_speed * dt;
                person.y += cos(person.heading()) * person.walk_speed * dt;
            }
        }
        let residents = plazas.step(
            &mut people,
            &reactions,
            PlazaStep {
                viewer,
                now,
                dt,
                density: 1.1,
                is_walkable: &is_walkable,
                make_way: &mut |person, dt| person.x += 0.05 * dt * sin(person.y),
            },
            &mut random,
        );
        let all: Vec<PersonId> = shown.iter().copied().chain(residents).collect();
        let tracks: HashMap<PersonId, f64> = all.iter().map(|&id| (id, shared::js::round(people.get(id).unwrap().seed * 9.0))).collect();
        drawing.draw(
            &mut people,
            &all,
            &reactions,
            &mut CrowdMoment {
                viewer,
                origin: [3.0, -2.0],
                now,
                is_winter,
                rain: if frame > 120 { 0.6 } else { 0.0 },
                night: 0.2,
                quality,
                is_lean,
                has_breath: true,
                can_build: &mut || frame % 5 != 0,
                track: Some(&mut |id, _| tracks[&id]),
            },
            &mut random,
        );
        drawing.glide(0.01);
        let mut digest = Digest::new();
        let mut batches: Vec<_> = drawing.batches().iter().filter(|batch| batch.count() > 0).collect();
        batches.sort_by_key(|batch| batch_order(batch.kind));
        for batch in batches {
            geometries.entry(batch.kind).or_insert_with(|| geometry_print(&batch.geometry));
            digest.number(batch.count() as f64).number(batch.index_count as f64).numbers(&batch.instances);
            write!(text, "толпа {seed} кадр {frame} людей {}", batch.count()).unwrap();
            batch.instances.iter().for_each(|number| write!(text, " {}", f64::from(*number)).unwrap());
            text.push('\n');
        }
        drawing.breath().iter().for_each(|breath| {
            digest.numbers(breath);
        });
        digest.number(drawing.triangle_count() as f64).number(all.len() as f64);
        frames.push(digest.hex());
    }
    let mut geometries: Vec<String> = geometries.into_values().collect();
    geometries.sort();
    Run { frames, geometries, after: random.unit() }
}

#[test]
fn draw_three_crowds_matches_old_game() {
    // Arrange
    let reference = reference();
    let mut text = String::new();
    // Act
    let runs = [run_crowd(false, false, 2, 1, &mut text), run_crowd(true, false, 1, 2, &mut text), run_crowd(false, true, 0, 3, &mut text)];
    // Assert
    dump(&text);
    for (number, (run, expected)) in runs.iter().zip(reference["runs"].as_array().unwrap()).enumerate() {
        let frames: Vec<String> = serde_json::from_value(expected["frames"].clone()).unwrap();
        let first = run.frames.iter().zip(&frames).position(|(own, old)| own != old);
        assert_eq!((first, run.frames.len()), (None, frames.len()), "толпа {number}: первый разошедшийся кадр");
        assert_eq!(serde_json::to_value(&run.geometries).unwrap(), expected["geometries"], "толпа {number}: сетки");
        assert_eq!(Some(run.after), expected["after"].as_f64(), "толпа {number}: порядок случайных чисел");
    }
}

#[test]
fn describe_same_person_twice_gives_same_look() {
    // Arrange
    let mut person = Person::new(0.37, 1.0);
    let first = Appearance::describe(&mut person, false, 0.0);
    // Act
    let second = Appearance::describe(&mut person, false, 1.0);
    // Assert
    assert_eq!(first, second);
    assert_ne!(person.kind, Some(PedestrianKind::Fisher));
}
