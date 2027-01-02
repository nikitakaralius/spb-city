use shared::js::{cos, max, min, pow, sin};
use shared::math::lerp;
use std::f64::consts::PI;

use super::around::Around;
use super::walk::Walking;
use super::{EYES, Player};
use crate::physics::ground::GROUND_HEIGHT;

/// Плитка со спуском может быть соседней.
const AROUND: [[f64; 2]; 5] = [[0.0, 0.0], [40.0, 0.0], [-40.0, 0.0], [0.0, 40.0], [0.0, -40.0]];
/// На сколько метров от воды ставит спуск.
const STAIRS_DEPTH: f64 = 3.2;

/// Спуск к воде рядом.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct NearStairs {
    /// Где окажется поднявшийся.
    pub landing: [f64; 2],
    pub distance: f64,
}

/// Плавный подъём из воды или со льда.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Climb {
    progress: f64,
    duration: f64,
    from: [f64; 3],
    to: [f64; 3],
}

pub(super) fn find_stairs(around: &Around<'_>, [x, y]: [f64; 2], reach: f64) -> Option<NearStairs> {
    let mut nearest = reach * reach;
    let mut found = None;
    for [dx, dy] in AROUND {
        for stairs in around.tile_at(x + dx, y + dy).into_iter().flat_map(|tile| &tile.water_stairs) {
            let ([at_x, at_y], [normal_x, normal_y]) = (stairs.at, stairs.normal);
            let squared = (at_x - x) * (at_x - x) + (at_y - y) * (at_y - y);
            if squared < nearest {
                nearest = squared;
                let landing = [at_x - normal_x * STAIRS_DEPTH, at_y - normal_y * STAIRS_DEPTH];
                found = Some(NearStairs { landing, distance: squared.sqrt() });
            }
        }
    }
    found
}

/// Твёрдое место на берегу, куда дотянуться руками.
pub(super) fn find_climb_spot(around: &Around<'_>, [x, y]: [f64; 2]) -> Option<[f64; 2]> {
    let ground = around.ground;
    let mut radius = 1.0;
    while radius < 4.4 {
        for i in 0..16 {
            let angle = f64::from(i) * 0.3927;
            let (sin, cos) = (sin(angle), cos(angle));
            let edge = [x + sin * radius, y + cos * radius];
            if ground.is_water(edge[0], edge[1]) {
                continue;
            }
            let steps = [1.5, 1.1, 0.7].map(|step| [edge[0] + sin * step, edge[1] + cos * step]);
            let is_firm =
                |&[x, y]: &[f64; 2]| !ground.is_water(x, y) && !ground.is_inside_building(x, y) && ground.height(x, y, 1.0).is_some();
            if let Some(spot) = steps.into_iter().find(is_firm) {
                return Some(spot);
            }
        }
        radius += 0.6;
    }
    None
}

impl Walking {
    /// Начинает подъём. `ground`: на какую высоту, пусто: какая там земля.
    pub(super) fn start_climb(&mut self, player: &mut Player, around: &Around<'_>, [x, y]: [f64; 2], duration: f64, ground: Option<f64>) {
        let ground = ground.or_else(|| around.ground.height(x, y, 30.0)).unwrap_or(GROUND_HEIGHT);
        let from = [player.x, player.y, player.eye_height];
        self.climb = Some(Climb { progress: 0.0, duration, from, to: [x, y, ground + EYES] });
        player.is_swimming = false;
        self.velocity = [0.0; 2];
    }

    pub(super) fn step_climb(&mut self, player: &mut Player, mut climb: Climb, dt: f64) {
        climb.progress += dt / climb.duration;
        let t = min(1.0, climb.progress);
        let eased = t * t * (3.0 - 2.0 * t);
        let rise = min(1.0, t * 1.5);
        let ([from_x, from_y, from_z], [x, y, z]) = (climb.from, climb.to);
        let share = pow(max(0.0, (t - 0.3) / 0.7), 1.4);
        player.x = lerp(from_x, x, share);
        player.y = lerp(from_y, y, share);
        player.eye_height = lerp(from_z, z, rise * rise * (3.0 - 2.0 * rise)) + sin(t * PI) * 0.14;
        player.ground = player.feet();
        player.camera_height = player.eye_height;
        player.roll = sin(t * 9.0) * 0.018 * (1.0 - t);
        player.pitch_offset = -0.12 * sin(eased * PI);
        self.climb = (t < 1.0).then_some(climb);
        if t >= 1.0 {
            player.rise = 0.0;
            player.is_in_air = false;
            self.bounce.speed = -1.0;
        }
        self.last = Some([player.x, player.y]);
        player.velocity = [0.0; 2];
    }
}
