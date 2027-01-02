//! Порядок и камеры теней против старой игры: эталон снимает game/tools/frame-reference.ts.

use super::*;
use serde_json::Value;
use shared::digest::{Dice, Digest};
use slotmap::SlotMap;

/// Вместо видеокарты записывает, что и куда рисовали.
struct Notes {
    targets: SlotMap<TargetKey, ()>,
    seen: Vec<TargetKey>,
    log: Digest,
    draws: u32,
    costs: Vec<f64>,
    parts: Vec<(u32, u32)>,
    landmark: usize,
    shown: [Option<TargetKey>; CASCADES],
    matrices: [Mat4; CASCADES],
}

impl Notes {
    fn number(&mut self, target: TargetKey) -> f64 {
        let at = self.seen.iter().position(|&seen| seen == target).unwrap_or_else(|| {
            self.seen.push(target);
            self.seen.len() - 1
        });
        at as f64
    }
}

impl ShadowCanvas for Notes {
    fn create_map(&mut self, _: u32, _: bool) -> TargetKey {
        self.targets.insert(())
    }

    fn remove_map(&mut self, map: TargetKey) {
        self.targets.remove(map);
    }

    fn clear(&mut self, map: TargetKey) {
        let number = self.number(map);
        self.log.numbers(&[1., number]);
    }

    fn copy(&mut self, from: TargetKey, to: TargetKey) {
        let numbers = [2., self.number(from), self.number(to)];
        self.log.numbers(&numbers);
    }

    fn draw(&mut self, map: TargetKey, camera: &Camera, cascade: usize, casters: Casters, split: Option<&mut ShadowSplit>) {
        let filter = match casters {
            Casters::All => 0.,
            Casters::Still => 1.,
            Casters::Moving => 2.,
        };
        self.draws += 1;
        let head = [3., self.number(map), cascade as f64, filter, self.landmark as f64];
        self.log.numbers(&head).numbers(&camera.to_screen().elements);
        let count = [80, 200, 300][cascade];
        let list: Vec<u32> = match split {
            Some(split) => {
                split.deal(count, |at| self.costs[at], |at, part| self.parts[at] = part);
                (0..count).filter(|&at| split.takes(self.parts[at])).map(|at| at as u32).collect()
            }
            None => (0..count as u32).collect(),
        };
        self.log.numbers(&list);
    }

    fn limit_landmarks(&mut self, level: Option<usize>) {
        self.landmark = level.unwrap_or(0);
    }

    fn unhide_landmarks(&mut self) {}

    fn show_map(&mut self, cascade: usize, map: TargetKey) {
        self.shown[cascade] = Some(map);
    }

    fn show_matrix(&mut self, cascade: usize, matrix: Mat4) {
        self.matrices[cascade] = matrix;
    }
}

struct Case {
    name: &'static str,
    is_mobile: bool,
    level: usize,
}

/// Девятьсот кадров прогулки с прыжками, сменой света и приездом кварталов.
fn walk(case: &Case) -> Notes {
    let mut dice = Dice::new(16);
    let mut notes = Notes {
        targets: SlotMap::with_key(),
        seen: vec![],
        log: Digest::new(),
        draws: 0,
        costs: (0..300).map(|_| f64::from(100 + dice.below(3000))).collect(),
        parts: vec![(0, 0); 300],
        landmark: 0,
        shown: [None; CASCADES],
        matrices: [Mat4::IDENTITY; CASCADES],
    };
    let size = if case.is_mobile && case.level == 0 { 1024 } else { 2048 };
    let mut shadows = Shadows::new(&mut notes, size, case.is_mobile);
    shadows.is_plain = case.name.starts_with("plain");
    let mut now = ShadowSituation {
        sun: Vec3::ZERO,
        x: 0.,
        y: 0.,
        yaw: 0.,
        eye_height: 2.,
        scene_version: 0,
        frame: 0,
        frame_divisor: 1,
        has_heavy_job: false,
        is_mirror_pending: false,
        is_mobile: case.is_mobile,
        level: case.level,
        is_light_desktop: case.name.ends_with("ight"),
        is_disabled: false,
        is_gentle: case.name == "phoneGentle",
    };
    let mut sun = [0.5, 0.6, 0.4];
    for _ in 0..900 {
        now.frame = if dice.below(300) > 0 { now.frame + 1 } else { 1 };
        let reach = if dice.below(80) > 0 { 1.5 } else { 400. };
        now.x += dice.between(-reach, reach);
        now.y += dice.between(-reach, reach);
        now.yaw += dice.between(-0.1, 0.1);
        if dice.below(150) == 0 {
            now.eye_height = dice.between(1., 200.);
        }
        now.scene_version += usize::from(dice.below(40) == 0);
        now.scene_version += if dice.below(120) == 0 { 1000 } else { 0 };
        let turn = match dice.below(60) {
            0 => 0.3,
            _ if dice.below(25) == 0 => 0.0001,
            _ => 0.,
        };
        sun = sun.map(|part| part + dice.between(-turn, turn));
        sun[1] = js::max(sun[1], 0.1);
        let length = (sun[0] * sun[0] + sun[1] * sun[1] + sun[2] * sun[2]).sqrt();
        sun = sun.map(|part| part / length);
        now.sun = Vec3::from(sun);
        now.frame_divisor = 1 + dice.below(3);
        now.has_heavy_job = dice.below(8) == 0;
        let is_water_visible = dice.below(2) > 0;
        now.is_mirror_pending = dice.below(2) == 0 && is_water_visible;
        now.is_disabled = dice.below(70) == 0;
        shadows.step(&mut notes, &now);
        for cascade in 0..CASCADES {
            let number = notes.shown[cascade].map_or(-1., |map| notes.number(map));
            notes.log.number(number).numbers(&notes.matrices[cascade].elements);
        }
    }
    notes
}

#[test]
fn step_walk_through_city_draws_same_maps_as_old_game() {
    // Arrange
    let reference: Value = serde_json::from_str(include_str!("../../tests/frame.json")).unwrap();
    let case = |name, is_mobile, level| Case { name, is_mobile, level };
    let cases = [
        case("phone", true, 0),
        case("phoneGentle", true, 0),
        case("light", false, 0),
        case("middle", false, 1),
        case("high", false, 2),
        case("plainPhone", true, 1),
        case("plainLight", false, 0),
        case("plainHigh", false, 2),
    ];

    // Act
    let walks = cases.each_ref().map(|case| {
        let notes = walk(case);
        (case.name, notes.draws, notes.log.hex())
    });

    // Assert
    let expected = cases.each_ref().map(|case| {
        let name = format!("shadows.{}", case.name);
        let draws = reference[format!("{name}.draws")].as_u64().unwrap() as u32;
        (case.name, draws, reference[&name].as_str().unwrap().to_owned())
    });
    assert_eq!(walks, expected);
}
