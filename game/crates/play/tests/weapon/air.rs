//! Дым, гильзы и спрайты.

use play::shots::Terrain;
use play::weapon::aim::{Lens, Reticle};
use play::weapon::catalog;
use play::weapon::names::WeaponName;
use play::weapon::projection::Placing;
use play::weapon::quads::{Flash, Sprite, Tracer, flash_quads, lens_quad, reticle_quad, tracer_quads};
use play::weapon::shells::{Landed, ShellInstance, Shells, build_case};
use play::weapon::smoke::{Drifting, Puff, Smoke, SmokeView, Wisp, puff_quads, wisp_quads};
use serde_json::{Value, json};
use shared::digest::{Dice, Digest};
use shared::js::sin;
use shared::math::{Vec3, Vec4};
use shared::random::{Random, SeededRandom};

use crate::golden::{golden, list, matches_golden, same};
use crate::support::{camera, matches_reference, vector};

const MUZZLE: Vec3 = Vec3::new(0.0, 1.5, -1.0);
const FORWARD: Vec3 = Vec3::new(0.0, 0.0, -1.0);

fn flat(quads: &[Sprite]) -> Vec<f64> {
    quads.as_flattened().to_vec()
}

fn run(smoke: &mut Smoke, frames: u32) {
    (0..frames).for_each(|_| smoke.step(0.02, MUZZLE, FORWARD));
}

fn puff_record(Puff { drifting, life, size, seed }: &Puff) -> Value {
    json!({ "at": list(drifting.at), "age": drifting.age, "life": life, "size": size, "seed": seed, "speed": list(drifting.speed) })
}

fn wisp_record(Wisp { drifting, strength, trail, mark }: &Wisp) -> Value {
    json!({ "at": list(drifting.at), "age": drifting.age, "strength": strength, "trail": trail, "mark": mark, "speed": list(drifting.speed) })
}

#[test]
fn step_after_volley_drifts_as_before() {
    // Arrange
    let random = &mut SeededRandom::new(1);
    let mut smoke = Smoke::default();
    smoke.shot(MUZZLE, FORWARD, catalog::Smoke { heat: 0.9, puffs: 9 }, random);
    let mut snapshots = Vec::new();

    // Act
    for _ in 0..4 {
        run(&mut smoke, 12);
        smoke.shot(MUZZLE, FORWARD, catalog::Smoke { heat: 0.16, puffs: 1 }, random);
        let last = smoke.puffs.len().saturating_sub(4);
        let puffs: Vec<Value> = smoke.puffs[last..].iter().map(puff_record).collect();
        let wisps: Vec<Value> = smoke.wisps.iter().step_by(6).map(wisp_record).collect();
        snapshots.push(json!({ "heat": smoke.heat, "puffs": puffs, "wisps": wisps }));
    }

    // Assert
    matches_golden("weapon/smoke-drift", &snapshots.into());
}

#[test]
fn smoke_random_shots_draw_same_quads() {
    // Arrange
    let (mut digest, mut dice, mut random, mut smoke) = (Digest::new(), Dice::new(83), SeededRandom::new(6), Smoke::default());

    // Act
    for i in 0..900 {
        let (muzzle, forward) = (vector(&mut dice, 1.0), vector(&mut dice, 1.0));
        if dice.below(25) == 0 {
            let heat = dice.between(0.0, 0.6);
            smoke.shot(muzzle, forward, catalog::Smoke { heat, puffs: dice.below(7) }, &mut random);
        }
        if dice.below(300) == 0 {
            smoke.cool();
        }
        if dice.below(500) == 0 {
            smoke.clear();
        }
        smoke.step(dice.between(0.004, 0.03), muzzle, forward);
        if i % 30 != 0 {
            continue;
        }
        let camera = camera(&mut dice);
        let to_clip = |point: Vec3| camera.to_clip(point + camera.world.position() - camera.world.axis(2) * 2.0);
        let view = SmokeView { to_clip: &to_clip, zoom: dice.between(1.0, 3.0), aspect: dice.between(0.5, 2.0) };
        digest.number(smoke.heat);
        digest.numbers(&flat(&wisp_quads(&smoke.wisps, &view, [0.1, 0.2, 0.3])));
        digest.numbers(&flat(&puff_quads(&smoke.puffs, &view, [0.3, 0.2, 0.1])));
    }

    // Assert
    matches_reference("air", [("smoke".to_owned(), digest), ("shells".to_owned(), random_shells()), ("quads".to_owned(), random_quads())]);
}

struct Slope;

impl Terrain for Slope {
    fn ground(&self, x: f64, y: f64, below: Option<f64>) -> Option<f64> {
        let height = if x > 1.5 { -2.0 } else { sin(x * 3.0) * 0.2 + y * 0.1 };
        (x >= -2.0 && below.is_none_or(|below| height <= below)).then_some(height)
    }

    fn has_water(&self, x: f64, _: f64) -> bool {
        x > 1.5
    }

    fn water_level(&self) -> f64 {
        -1.5
    }
}

fn random_shells() -> Digest {
    let (mut digest, mut dice, mut random, mut shells) = (Digest::new(), Dice::new(84), SeededRandom::new(7), Shells::default());
    for i in 0..4000 {
        if dice.below(20) == 0 {
            let name = WeaponName::ALL[dice.below(WeaponName::ALL.len() as u32) as usize];
            let (at, speed) = (vector(&mut dice, 2.0), vector(&mut dice, 3.0));
            shells.add(name, at, speed, dice.unit(), &mut random);
        }
        let mut on_land = |_: &mut Slope, landed: Landed, random: &mut dyn Random| {
            digest.text(landed.name.key()).number(landed.loudness).number(random.unit());
        };
        shells.step(dice.between(0.004, 0.03), &mut Slope, [1.0, 2.0], &mut random, &mut on_land);
        if i % 50 != 0 {
            continue;
        }
        let instances = shells.instances();
        for part in [0, 1] {
            digest.numbers(&instances.iter().flat_map(|instance| instance[part].map(|value| value as f32)).collect::<Vec<f32>>());
        }
    }
    digest
}

fn random_quads() -> Digest {
    let (mut digest, mut dice) = (Digest::new(), Dice::new(85));
    for _ in 0..300 {
        let lens = [dice.between(1.0, 3.0), dice.between(1.0, 3.0)];
        let center = Vec3::new(dice.between(-0.1, 0.1), dice.between(-0.1, 0.1), dice.between(-1.0, -0.1));
        let flash = Flash { center, size: dice.between(0.1, 1.0), turn: dice.between(0.0, 3.0), strength: dice.unit() };
        digest.numbers(&flat(&flash_quads(flash, lens)));
        let reticle = Reticle { size: dice.unit(), dot: dice.unit(), ring: dice.unit() };
        digest.numbers(&flat(&reticle_quad(center, reticle, lens)));
        let eyepiece = Lens { radius: dice.between(0.01, 0.1), etched: dice.below(2) == 0 };
        let mark = [dice.unit(), dice.unit()];
        digest.numbers(&flat(&lens_quad(center, eyepiece, mark, dice.unit(), lens)));
        let camera = camera(&mut dice);
        let tracer = Tracer { from: vector(&mut dice, 60.0), to: vector(&mut dice, 90.0), age: dice.between(0.0, 0.12) };
        let quads = tracer_quads(tracer, &|point| camera.to_clip(point), 1.5);
        digest.numbers(&quads.map_or(Vec::new(), |quads| flat(&quads)));
    }
    digest
}

fn recorded_view(point: Vec3) -> Vec4 {
    Vec4::new(point.x, point.y, 0.0, -point.z)
}

#[test]
fn quads_recorded_smoke_looks_as_before() {
    // Arrange
    let view = SmokeView { to_clip: &recorded_view, zoom: 2.0, aspect: 1.5 };
    let drifting = |at: Vec3, age: f64| Drifting { at, speed: Vec3::ZERO, age };
    let puffs: Vec<Puff> = [0.0, 0.015, 0.2, 0.45]
        .iter()
        .zip([0.0, 1.0, 2.0, 3.0])
        .map(|(&age, i)| Puff { drifting: drifting(Vec3::new(i * 0.1, 0.2, -2.0), age), life: 0.5, size: 0.04, seed: i * 7.0 })
        .collect();
    let wisps: Vec<Wisp> = (0..14)
        .map(|i| {
            let (step, back) = (f64::from(i), f64::from(i % 3));
            let drifting = drifting(Vec3::new(sin(step), step * 0.1, -2.0 - back * 0.2), step * 0.1);
            Wisp { drifting, strength: 0.8, trail: u32::from(i >= 11), mark: step * 0.02 }
        })
        .collect();

    // Act
    let puffs = flat(&puff_quads(&puffs, &view, [0.5; 3]));
    let wisps = flat(&wisp_quads(&wisps, &view, [0.5; 3]));

    // Assert
    same(&json!(puffs), &golden("weapon/smoke-puff-quads"), "smoke-puff-quads");
    same(&json!(wisps), &golden("weapon/smoke-wisp-quads"), "smoke-wisp-quads");
}

struct Flat;

impl Terrain for Flat {
    fn ground(&self, _: f64, _: f64, _: Option<f64>) -> Option<f64> {
        Some(0.0)
    }

    fn has_water(&self, _: f64, _: f64) -> bool {
        false
    }

    fn water_level(&self) -> f64 {
        -1.5
    }
}

/// Старая запись прошла через `Float32Array`.
fn shell_record([[x, y, z, yaw], [tumble, width, length, plastic]]: ShellInstance) -> Value {
    let single = |value: f64| f64::from(value as f32);
    json!({
        "at": [single(x), single(y), single(z)], "yaw": single(yaw), "tumble": single(tumble),
        "width": single(width), "length": single(length), "plastic": plastic,
    })
}

#[test]
fn step_case_thrown_flies_as_before() {
    for name in [WeaponName::Pistol, WeaponName::Rifle, WeaponName::Shotgun] {
        // Arrange
        let random = &mut SeededRandom::new(1);
        let mut shells = Shells::default();
        shells.add(name, Vec3::new(0.2, 1.5, -0.3), Vec3::new(2.0, 1.5, 0.3), 0.7, random);

        // Act
        let path: Vec<Value> = (0..40)
            .map(|_| {
                (0..3).for_each(|_| shells.step(1.0 / 60.0, &mut Flat, [0.0, 0.0], random, &mut |_, _, _| ()));
                shell_record(shells.instances()[0])
            })
            .collect();

        // Assert
        matches_golden(&format!("weapon/shells-{}", name.key()), &path.into());
    }
}

#[test]
fn case_shape_is_as_before() {
    // Arrange
    let expected = golden("weapon/shells-shape");
    let points = |points: &[Vec3]| json!(points.iter().flat_map(|point| point.to_array()).collect::<Vec<f64>>());

    // Act
    let case = build_case();

    // Assert
    same(&points(&case.position), &expected["position"]["array"], "position");
    same(&points(&case.normal), &expected["normal"]["array"], "normal");
    same(&json!(case.base), &expected["base"]["array"], "base");
}

#[test]
fn add_more_than_limit_keeps_newest() {
    // Arrange
    let mut shells = Shells::default();

    // Act
    for i in 0..125 {
        shells.add(WeaponName::Pistol, Vec3::new(f64::from(i), 1.0, 0.0), Vec3::ZERO, 0.0, &mut || 0.5);
    }

    // Assert
    let shown = shells.instances();
    assert_eq!((shown.len(), shown[0][0][0], shown[119][0][0]), (120, 5.0, 124.0));
}

#[test]
fn placing_rotates_forward_by_quarter() {
    use std::f64::consts::FRAC_PI_2;
    for (turn, expected) in
        [([FRAC_PI_2, 0.0, 0.0], [0.0, 1.0, 0.0]), ([0.0, FRAC_PI_2, 0.0], [-1.0, 0.0, 0.0]), ([0.0, 0.0, FRAC_PI_2], [0.0, 0.0, -1.0])]
    {
        // Arrange
        let held = Placing::new(Vec3::ZERO, turn.into());

        // Act
        let forward = held.forward();

        // Assert
        assert!((forward - Vec3::from(expected)).length() < 1e-9);
    }
}
