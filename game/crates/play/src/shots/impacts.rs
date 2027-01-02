use render::particles::Puff;
use shared::js;
use shared::math::Vec3;
use shared::random::Random;

use super::ballistics::before;
use super::{Aftermath, Hit, LooseThing, Spill, Surface, Target, TargetKind, is_stone, wall_normal};
use crate::weapon::catalog::v;

/// Звук удара из города.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Thud {
    Melon,
    Box,
    Splash,
    Metal,
}

impl Thud {
    pub const fn key(self) -> &'static str {
        match self {
            Self::Melon => "melon",
            Self::Box => "box",
            Self::Splash => "splash",
            Self::Metal => "metal",
        }
    }
}

/// Сила удара: `punch` толкает предметы, `force` роняет людей.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Blow {
    pub punch: f64,
    pub force: f64,
    pub pellets: u32,
}

/// Что прибавить к скорости предмета. Он ещё и просыпается, если лежал.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Push {
    pub velocity: Vec3,
    pub spin_x: f64,
    pub spin_z: f64,
}

/// Одно попадание со всем, что о нём нужно знать следам.
#[derive(Clone, Copy, Debug)]
pub struct Strike {
    point: Vec3,
    dir: Vec3,
    blow: Blow,
    /// Чуть перед поверхностью.
    at: Vec3,
    back: Vec3,
    zoom: f64,
    loudness: f64,
}

/// Сноп частиц без места и скорости.
struct Burst {
    count: f64,
    scatter: f64,
    size: f64,
    life: f64,
    gravity: f64,
    color: [f64; 3],
    alpha: f64,
}

const STAIN_REACH: f64 = 4.5;
const STAIN_STEP: f64 = 0.06;
const FOOT_OF_WALL: f64 = 0.35;

/// Брызги крови, их скорость вдоль пули и вверх.
const GORE: [(Burst, f64, f64); 4] = [
    (Burst { count: 75.0, scatter: 3.4, size: 0.03, life: 0.9, gravity: 9.8, color: [0.26, 0.006, 0.006], alpha: 1.0 }, 4.5, 1.8),
    (Burst { count: 40.0, scatter: 2.8, size: 0.026, life: 0.8, gravity: 9.8, color: [0.32, 0.008, 0.008], alpha: 1.0 }, -2.8, 1.6),
    (Burst { count: 16.0, scatter: 3.0, size: 0.065, life: 1.2, gravity: 9.8, color: [0.13, 0.004, 0.004], alpha: 1.0 }, 1.5, 3.0),
    (Burst { count: 12.0, scatter: 1.6, size: 0.2, life: 0.5, gravity: 1.0, color: [0.24, 0.01, 0.01], alpha: 0.4 }, 0.8, 0.4),
];
const SPLINTERS: Burst = Burst { count: 14.0, scatter: 2.0, size: 0.025, life: 0.6, gravity: 9.8, color: [0.7, 0.62, 0.48], alpha: 1.0 };
const THING_DUST: Burst = Burst { count: 4.0, scatter: 0.8, size: 0.1, life: 0.6, gravity: 0.3, color: [0.4, 0.37, 0.33], alpha: 0.2 };
const METAL_SPARKS: Burst = Burst { count: 26.0, scatter: 4.0, size: 0.02, life: 0.6, gravity: 9.8, color: [6.0, 3.2, 0.9], alpha: 1.0 };
const METAL_FLASH: Burst = Burst { count: 2.0, scatter: 0.0, size: 0.12, life: 0.07, gravity: 9.8, color: [6.0, 4.0, 1.8], alpha: 0.8 };
const CRUMBS: Burst = Burst { count: 18.0, scatter: 2.0, size: 0.028, life: 0.7, gravity: 9.8, color: [0.5, 0.46, 0.4], alpha: 1.0 };
const STONE_DUST: Burst = Burst { count: 8.0, scatter: 1.1, size: 0.13, life: 1.0, gravity: 0.3, color: [0.36, 0.33, 0.3], alpha: 0.2 };
const STONE_SPARKS: Burst = Burst { count: 5.0, scatter: 2.8, size: 0.012, life: 0.2, gravity: 6.0, color: [5.0, 2.8, 0.9], alpha: 1.0 };

fn emit<World: Aftermath + ?Sized>(world: &mut World, place: Vec3, velocity: Vec3, burst: &Burst, zoom: f64) {
    world.emit(&Puff {
        count: burst.count as usize,
        place,
        velocity,
        spread: burst.scatter,
        size: burst.size * zoom,
        life: burst.life,
        gravity: burst.gravity,
        color: burst.color,
        alpha: burst.alpha,
    });
}

fn stain_wall<World: Aftermath + ?Sized>(world: &mut World, point: Vec3, ray: Vec3, is_first: bool, random: &mut dyn Random) {
    let along = |distance: f64| point + ray * distance;
    let mut t = 0.3;
    while t < STAIN_REACH {
        let at = along(t);
        if at.y < FOOT_OF_WALL {
            return;
        }
        if is_stone(world, at) {
            let Vec3 { x, y, z } = along(t - STAIN_STEP);
            if let Some(normal) = wall_normal(world, v(x, y, z)) {
                let size = (if is_first { 0.6 } else { 0.25 }) + random.unit() * 0.35;
                world.stain(Spill { x, y, z, size, grow: 6.0, normal: Some(normal), delay: t * 0.1 }, random);
            }
            return;
        }
        t += STAIN_STEP;
    }
}

fn wound<World: Aftermath + ?Sized>(world: &mut World, target: &Target, strike: &Strike, random: &mut dyn Random) {
    let Strike { point, dir, blow, at, zoom, loudness, .. } = *strike;
    let is_fresh = !target.is_down && !target.is_grazed && !matches!(target.kind, TargetKind::Player { .. });
    world.hit_person(target, dir, blow.force, random);
    for i in 0..if is_fresh { 7 } else { 1 } {
        let mut drift = |value: f64, amount: f64| value + if i == 0 { 0.0 } else { random.spread(amount) };
        let ray = v(drift(dir.x, 0.4), drift(dir.y, 0.3), drift(dir.z, 0.4));
        stain_wall(world, point, ray, i == 0, random);
    }
    for (drops, push, lift) in &GORE {
        let count = js::round(drops.count * if is_fresh { 1.0 } else { 0.22 });
        let velocity = v(dir.x * push, dir.y * push + lift, dir.z * push);
        emit(world, at, velocity, &Burst { count, ..*drops }, js::min(2.5, zoom));
    }
    world.sound(Thud::Melon, js::min(1.0, loudness * if is_fresh { 1.8 } else { 0.9 }));
    if is_fresh {
        world.sound(Thud::Box, loudness);
    }
}

fn strike_thing<World: Aftermath + ?Sized>(world: &mut World, body: &LooseThing, strike: &Strike, random: &mut dyn Random) {
    let Strike { dir, at, back, blow, zoom, loudness, .. } = *strike;
    let share = js::min(1.0, body.inverse_mass * 4.0);
    let speed = blow.punch * share;
    let velocity = v(dir.x * speed, dir.y * speed + speed * 0.25, dir.z * speed);
    world.push(body.id, Push { velocity, spin_x: random.spread(6.0) * share, spin_z: random.spread(6.0) * share });
    emit(world, at, v(back.x, back.y + 0.8, back.z), &SPLINTERS, zoom);
    emit(world, at, back * 0.3, &THING_DUST, zoom);
    world.sound(Thud::Box, loudness);
}

fn strike_metal<World: Aftermath + ?Sized>(world: &mut World, Strike { at, back, zoom, loudness, .. }: &Strike) {
    emit(world, *at, v(back.x, back.y + 0.8, back.z), &METAL_SPARKS, *zoom);
    emit(world, *at, Vec3::ZERO, &METAL_FLASH, *zoom);
    world.sound(Thud::Metal, *loudness);
}

fn strike_stone<World: Aftermath + ?Sized>(world: &mut World, is_ground: bool, Strike { at, back, zoom, .. }: &Strike) {
    let lift = if is_ground { v(back.x * 0.4, 1.8, back.z * 0.4) } else { *back };
    emit(world, *at, lift, &CRUMBS, *zoom);
    emit(world, *at, v(lift.x * 0.35, lift.y * 0.35 + 0.25, lift.z * 0.35), &STONE_DUST, *zoom);
    emit(world, *at, *back, &STONE_SPARKS, *zoom);
}

/// Что остаётся от попадания: частицы, звук, толчок предмета, падение человека и пятна на стене за ним.
pub fn strike<World: Aftermath + ?Sized>(world: &mut World, hit: &Hit, dir: Vec3, blow: Blow, random: &mut dyn Random) {
    let Hit { surface: Some(surface), distance, point, body, target } = *hit else { return };
    let far = distance / 25.0;
    let strike = Strike {
        point,
        dir,
        blow,
        at: before(point, dir, if surface == Surface::Metal { 0.2 } else { 0.05 }),
        back: dir.map(|value| -value * 1.6),
        zoom: js::min(5.0, 1.0 + distance / 9.0),
        loudness: 0.5 / (1.0 + far * far) / f64::from(blow.pellets).sqrt(),
    };
    match (target, body) {
        (Some(Target { kind: TargetKind::Player { is_metal: true }, .. }), _) => strike_metal(world, &strike),
        (Some(target), _) => wound(world, &target, &strike, random),
        (None, Some(body)) => strike_thing(world, &body, &strike, random),
        (None, None) => match surface {
            Surface::Water => {
                world.splash(strike.at, 0.35);
                world.sound(Thud::Splash, strike.loudness);
            }
            Surface::Metal => strike_metal(world, &strike),
            _ => strike_stone(world, surface == Surface::Ground, &strike),
        },
    }
}
