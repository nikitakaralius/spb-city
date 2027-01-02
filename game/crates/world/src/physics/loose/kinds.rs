//! Виды свободных предметов и их тела.

use std::sync::{Arc, LazyLock};

use shared::math::Vec3;

use crate::physics::rigid::{BodyBox, BodySpec, BodyType, Knock, Ring, TouchPoint};

/// Тело предмета. Снеговик собран из трёх, манекен из одиннадцати частей.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Thing {
    Urn,
    Scooter,
    Cone,
    Chair,
    Table,
    Pin,
    BowlingBall,
    Ball,
    Cardboard,
    Bottle,
    Litter,
    Bag,
    Goal,
    Clod,
    SnowmanBase,
    SnowmanTorso,
    SnowmanHead,
    Mannequin(usize),
}

pub const MANNEQUIN_PARTS: usize = 11;

const PLAIN: [Thing; 17] = [
    Thing::Urn,
    Thing::Scooter,
    Thing::Cone,
    Thing::Chair,
    Thing::Table,
    Thing::Pin,
    Thing::BowlingBall,
    Thing::Ball,
    Thing::Cardboard,
    Thing::Bottle,
    Thing::Litter,
    Thing::Bag,
    Thing::Goal,
    Thing::Clod,
    Thing::SnowmanBase,
    Thing::SnowmanTorso,
    Thing::SnowmanHead,
];

static TYPES: LazyLock<Vec<(Thing, Arc<BodyType>)>> = LazyLock::new(|| {
    let things = PLAIN.into_iter().chain((0..MANNEQUIN_PARTS).map(Thing::Mannequin));
    things.map(|thing| (thing, BodyType::new(spec(thing)))).collect()
});

/// Готовый тип тела: у одного вида всегда один и тот же.
pub fn body_type(thing: Thing) -> Arc<BodyType> {
    let found = TYPES.iter().find(|(known, _)| *known == thing);
    Arc::clone(&found.expect("в таблице есть все виды").1)
}

/// Где части стоящего манекена: середины над опорой.
pub const MANNEQUIN_PLACES: [[f64; 3]; MANNEQUIN_PARTS] = [
    [0.0, 0.95, 0.0],
    [0.0, 1.29, 0.0],
    [0.0, 1.72, 0.0],
    [0.215, 1.33, 0.0],
    [0.23, 1.02, 0.02],
    [-0.215, 1.33, 0.0],
    [-0.23, 1.02, 0.02],
    [0.09, 0.68, 0.0],
    [0.09, 0.235, 0.0],
    [-0.09, 0.68, 0.0],
    [-0.09, 0.235, 0.0],
];

/// Соединение частей манекена: какие, точка на стоящем и предел сгиба.
pub(super) const MANNEQUIN_JOINTS: [(usize, usize, [f64; 3], f64); 10] = [
    (1, 0, [0.0, 1.05, 0.0], 0.45),
    (2, 1, [0.0, 1.56, 0.0], 0.55),
    (3, 1, [0.2, 1.46, 0.0], -0.9),
    (4, 3, [0.225, 1.18, 0.01], -0.75),
    (5, 1, [-0.2, 1.46, 0.0], -0.9),
    (6, 5, [-0.225, 1.18, 0.01], -0.75),
    (7, 0, [0.09, 0.89, 0.0], -0.25),
    (8, 7, [0.09, 0.465, 0.0], -0.55),
    (9, 0, [-0.09, 0.89, 0.0], -0.25),
    (10, 9, [-0.09, 0.465, 0.0], -0.55),
];

fn boxes<const N: usize>(list: [[f64; 6]; N]) -> Vec<BodyBox> {
    list.map(|[x, y, z, hx, hy, hz]| BodyBox { center: Vec3::new(x, y, z), half: Vec3::new(hx, hy, hz) }).into()
}

fn points<const N: usize>(list: [[f64; 4]; N]) -> Vec<TouchPoint> {
    list.map(|[x, y, z, radius]| TouchPoint { at: Vec3::new(x, y, z), radius }).into()
}

fn rings<const N: usize>(list: [[f64; 2]; N]) -> Vec<Ring> {
    list.map(|[height, radius]| Ring { height, radius }).into()
}

/// Четыре точки по углам.
fn corners(x: f64, y: f64, z: f64, radius: f64) -> Vec<TouchPoint> {
    points([[x, y, z, radius], [-x, y, z, radius], [x, y, -z, radius], [-x, y, -z, radius]])
}

fn limb(mass: f64, radius: f64, length: f64) -> BodySpec {
    BodySpec {
        restitution: 0.15,
        friction: 0.5,
        knock: Some(Knock::Plastic),
        buoyancy: 2.2,
        angular_damping: 1.6,
        boxes: boxes([[0.0, 0.0, 0.0, radius * 0.85, length / 2.0, radius * 0.85]]),
        points: points([[0.0, length / 2.0 - radius, 0.0, radius], [0.0, -length / 2.0 + radius, 0.0, radius]]),
        ..BodySpec::new(mass, [radius * 2.2, length, radius * 2.2])
    }
}

fn mannequin(part: usize) -> BodySpec {
    let plastic = |mass, size| BodySpec {
        restitution: 0.15,
        friction: 0.5,
        knock: Some(Knock::Plastic),
        buoyancy: 2.2,
        angular_damping: 1.4,
        ..BodySpec::new(mass, size)
    };
    match part {
        0 => BodySpec {
            boxes: boxes([[0.0, 0.0, 0.0, 0.15, 0.1, 0.1]]),
            points: [corners(0.09, -0.03, 0.04, 0.07), corners(0.09, 0.04, 0.04, 0.06)].concat(),
            ..plastic(9.0, [0.32, 0.22, 0.22])
        },
        1 => BodySpec {
            boxes: boxes([[0.0, 0.0, 0.0, 0.17, 0.22, 0.1]]),
            points: [corners(0.1, 0.15, 0.03, 0.07), corners(0.07, -0.18, 0.03, 0.06)].concat(),
            ..plastic(16.0, [0.36, 0.5, 0.24])
        },
        2 => BodySpec {
            restitution: 0.25,
            buoyancy: 2.4,
            boxes: boxes([[0.0, 0.0, 0.0, 0.08, 0.11, 0.09]]),
            points: points([[0.0, 0.03, 0.0, 0.095], [0.0, -0.06, 0.01, 0.075]]),
            ..plastic(4.0, [0.18, 0.24, 0.2])
        },
        3 | 5 => limb(2.0, 0.045, 0.3),
        4 | 6 => limb(1.4, 0.038, 0.32),
        7 | 9 => limb(5.0, 0.07, 0.44),
        _ => BodySpec {
            points: points([[0.0, 0.18, 0.0, 0.05], [0.0, -0.19, 0.0, 0.04], [0.0, -0.2, 0.12, 0.03]]),
            ..limb(3.4, 0.05, 0.46)
        },
    }
}

fn snow(mass: f64, diameter: f64, restitution: f64, angular_damping: f64) -> BodySpec {
    BodySpec { restitution, friction: 0.9, knock: Some(Knock::Snow), buoyancy: 1.4, angular_damping, ..BodySpec::ball(mass, diameter) }
}

fn spec(thing: Thing) -> BodySpec {
    match thing {
        Thing::Urn => BodySpec {
            restitution: 0.22,
            friction: 0.55,
            knock: Some(Knock::Metal),
            buoyancy: 1.5,
            ..BodySpec::cylinder(11.0, 0.18, 0.25, 0.77)
        },
        Thing::Scooter => BodySpec {
            restitution: 0.12,
            friction: 0.55,
            knock: Some(Knock::Metal),
            buoyancy: 0.7,
            boxes: boxes([
                [-0.04, -0.27, -0.02, 0.08, 0.045, 0.48],
                [-0.04, 0.16, 0.47, 0.035, 0.44, 0.04],
                [-0.04, 0.63, 0.42, 0.25, 0.03, 0.03],
            ]),
            points: points([
                [-0.04, -0.32, 0.5, 0.1],
                [-0.04, -0.32, -0.5, 0.1],
                [0.15, -0.405, -0.12, 0.012],
                [0.04, -0.28, 0.3, 0.03],
                [-0.12, -0.28, 0.3, 0.03],
                [0.04, -0.28, -0.35, 0.03],
                [-0.12, -0.28, -0.35, 0.03],
                [0.2, 0.63, 0.42, 0.025],
                [-0.28, 0.63, 0.42, 0.025],
                [-0.04, 0.2, 0.47, 0.03],
                [-0.04, 0.45, 0.45, 0.03],
            ]),
            ..BodySpec::new(13.0, [0.45, 1.0, 1.0])
        },
        Thing::Cone => BodySpec {
            restitution: 0.25,
            friction: 0.8,
            knock: Some(Knock::Plastic),
            buoyancy: 2.4,
            boxes: boxes([[0.0, -0.18, 0.0, 0.17, 0.03, 0.17], [0.0, 0.06, 0.0, 0.09, 0.22, 0.09], [0.0, 0.36, 0.0, 0.04, 0.12, 0.04]]),
            points: [corners(0.16, -0.19, 0.16, 0.02), corners(0.16, -0.16, 0.16, 0.02), points([[0.0, 0.47, 0.0, 0.03]])].concat(),
            rings: rings([[0.1, 0.105], [0.45, 0.035]]),
            ..BodySpec::new(2.6, [0.36, 0.5, 0.36])
        },
        Thing::Chair => BodySpec {
            restitution: 0.18,
            friction: 0.5,
            knock: Some(Knock::Metal),
            buoyancy: 1.1,
            boxes: boxes([[0.0, 0.02, 0.0, 0.2, 0.025, 0.2], [0.0, 0.27, -0.2, 0.2, 0.18, 0.02], [0.0, -0.22, 0.0, 0.17, 0.2, 0.17]]),
            points: [
                corners(0.185, -0.43, 0.185, 0.012),
                points([[0.18, 0.44, -0.21, 0.02], [-0.18, 0.44, -0.21, 0.02]]),
                corners(0.19, 0.02, 0.19, 0.02),
            ]
            .concat(),
            ..BodySpec::new(4.2, [0.42, 0.8, 0.42])
        },
        Thing::Table => BodySpec {
            restitution: 0.12,
            friction: 0.55,
            knock: Some(Knock::Metal),
            buoyancy: 1.1,
            boxes: boxes([
                [0.0, 0.36, 0.0, 0.33, 0.02, 0.33],
                [0.0, -0.02, 0.0, 0.04, 0.36, 0.04],
                [0.0, -0.34, 0.0, 0.2, 0.03, 0.2],
                [0.0, 1.15, 0.0, 0.03, 0.8, 0.03],
            ]),
            points: [
                corners(0.2, -0.355, 0.2, 0.012),
                corners(0.24, 0.36, 0.24, 0.02),
                points([[1.0, 1.72, 0.0, 0.03], [-1.0, 1.72, 0.0, 0.03], [0.0, 1.72, 1.0, 0.03], [0.0, 1.72, -1.0, 0.03]]),
            ]
            .concat(),
            rings: rings([[0.36, 0.35]]),
            ..BodySpec::new(19.0, [0.7, 1.1, 0.7])
        },
        Thing::Pin => BodySpec {
            restitution: 0.55,
            friction: 0.5,
            knock: Some(Knock::Plastic),
            buoyancy: 2.0,
            angular_damping: 0.9,
            ..BodySpec::cylinder(0.7, 0.085, 0.05, 0.6)
        },
        Thing::BowlingBall => BodySpec {
            restitution: 0.2,
            friction: 0.3,
            knock: Some(Knock::Plastic),
            buoyancy: 0.8,
            angular_damping: 0.1,
            ..BodySpec::ball(9.0, 0.4)
        },
        Thing::Ball => BodySpec {
            restitution: 0.74,
            friction: 0.55,
            knock: Some(Knock::Ball),
            buoyancy: 7.0,
            angular_damping: 0.35,
            ..BodySpec::ball(0.43, 0.23)
        },
        Thing::Cardboard => BodySpec {
            restitution: 0.12,
            friction: 0.65,
            knock: Some(Knock::Cardboard),
            buoyancy: 3.0,
            ..BodySpec::cuboid(3.2, [0.52, 0.4, 0.4])
        },
        Thing::Bottle => BodySpec {
            restitution: 0.3,
            friction: 0.35,
            knock: Some(Knock::Glass),
            buoyancy: 2.4,
            angular_damping: 1.2,
            ..BodySpec::cylinder(0.45, 0.036, 0.03, 0.26)
        },
        Thing::Litter => BodySpec {
            restitution: 0.15,
            friction: 0.7,
            buoyancy: 3.5,
            angular_damping: 3.0,
            is_windblown: true,
            ..BodySpec::cuboid(0.06, [0.11, 0.1, 0.11])
        },
        Thing::Bag => BodySpec {
            is_ball: true,
            restitution: 0.05,
            friction: 0.5,
            buoyancy: 6.0,
            angular_damping: 0.0,
            ..BodySpec::new(0.05, [0.32, 0.44, 0.2])
        },
        Thing::Goal => BodySpec {
            restitution: 0.12,
            friction: 0.9,
            knock: Some(Knock::Metal),
            buoyancy: 0.5,
            boxes: boxes([
                [-1.2, 0.0, 0.35, 0.035, 0.62, 0.035],
                [1.2, 0.0, 0.35, 0.035, 0.62, 0.035],
                [0.0, 0.6, 0.35, 1.2, 0.035, 0.035],
                [0.0, 0.0, -0.38, 1.2, 0.6, 0.03],
                [-1.2, -0.1, 0.0, 0.02, 0.5, 0.36],
                [1.2, -0.1, 0.0, 0.02, 0.5, 0.36],
            ]),
            points: [
                corners(1.18, -0.6, 0.36, 0.02),
                points([[1.18, 0.6, 0.35, 0.03], [-1.18, 0.6, 0.35, 0.03], [1.18, 0.5, -0.36, 0.02], [-1.18, 0.5, -0.36, 0.02]]),
            ]
            .concat(),
            ..BodySpec::new(46.0, [2.5, 1.3, 0.8])
        },
        Thing::Clod => snow(0.9, 0.24, 0.05, 1.6),
        Thing::SnowmanBase => snow(38.0, 0.86, 0.02, 2.6),
        Thing::SnowmanTorso => snow(17.0, 0.62, 0.02, 2.6),
        Thing::SnowmanHead => snow(7.0, 0.44, 0.03, 2.4),
        Thing::Mannequin(part) => mannequin(part),
    }
}
