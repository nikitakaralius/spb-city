use std::f64::consts::PI;

use shared::city::{Road, TILE_SIZE, hash01};
use shared::js::{atan2, cos, round, sin};

use super::{CurbSpot, CurbWalk, StreetSpace, is_central, is_in_tile, walk_curbs};
use crate::props::loose::{LooseKind, LooseProp, LooseProps};

/// Расставляет по улицам конусы, коробки, бутылки, манекены, комья снега, снеговиков, растяжки и бельё во дворах.
pub fn scatter_loose_props<'a>(
    roads: impl Iterator<Item = &'a Road>,
    origin: [f64; 2],
    space: &mut impl StreetSpace,
    loose: &mut LooseProps,
) {
    let is_central = is_central(origin);
    let walk = CurbWalk { narrowest: 4.0, stride: if is_central { 13.0 } else { 26.0 } };
    let first_step = |road: &Road, side: f64| 11.0 + hash01(road.index as f64, side + 71.0) * 20.0;
    walk_curbs(roads, origin, &walk, first_step, |spot| {
        let roll = hash01(spot.index() * 13.0 + spot.edge, spot.along * 3.0 + spot.side);
        let seed = hash01(spot.index() * 7.0 + spot.edge, spot.along * 11.0 + spot.side);
        scatter_at(spot, space, loose, [roll, seed], is_central);
        if is_central && spot.road.class < 4 && seed > 0.955 && spot.side > 0.0 {
            loose.push(LooseProp::new(LooseKind::Banner, spot.at, along_yaw(spot), roll));
        }
    });
    if is_in_tile(origin, [60.0, -50.0]) {
        add_bowling_alley(loose);
    }
    if is_central {
        add_clothes_lines(origin, space, loose);
    }
}

/// Поворот вдоль улицы, как его считает страница: от севера.
fn along_yaw(spot: &CurbSpot<'_>) -> f64 {
    atan2(spot.direction[0], spot.direction[1])
}

fn can_place(space: &mut impl StreetSpace, at: [f64; 2], radius: f64) -> bool {
    !space.is_near_road(at, 0.0) && space.claim(at, radius)
}

fn scatter_at(spot: &CurbSpot<'_>, space: &mut impl StreetSpace, loose: &mut LooseProps, [roll, seed]: [f64; 2], is_central: bool) {
    let yaw = along_yaw(spot);
    let to_road = atan2(spot.normal[0], spot.normal[1]) + PI;
    let ([dx, dy], [nx, ny]) = (spot.direction, spot.normal);
    let beside = |offset: f64, shift: f64| {
        let [x, y] = spot.aside(offset);
        [x + dx * shift, y + dy * shift]
    };
    match roll {
        ..0.17 if is_central => {}
        ..0.27 => {
            let count = 3.0 + (seed * 3.0).trunc();
            if can_place(space, beside(0.7, 0.0), 0.8) {
                for k in 0..count as u32 {
                    let at = beside(0.45 + f64::from(k & 1) * 0.2, (f64::from(k) - count / 2.0) * 1.25);
                    loose.push(LooseProp::new(LooseKind::Cone, at, yaw + f64::from(k), seed));
                }
            }
        }
        ..0.4 => {
            let at = beside(2.2, 0.0);
            if space.wall_distance(at, spot.normal, 9.0) < 9.0 && can_place(space, at, 0.75) {
                add_boxes(loose, at, spot, seed);
            }
        }
        ..0.47 => {
            let [x, y] = beside(1.7, 0.0);
            if can_place(space, [x, y], 0.4) {
                for k in 0..3 {
                    let (k, odd) = (f64::from(k), f64::from(k & 1));
                    let at = [x + dx * k * 0.14 + nx * odd * 0.1, y + dy * k * 0.14 + ny * odd * 0.1];
                    loose.push(LooseProp::new(LooseKind::Bottle, at, seed * 6.0 + k, (seed + k * 0.33) % 1.0));
                }
            }
        }
        ..0.5 if is_central => {
            let wall = space.wall_distance(beside(1.6, 0.0), spot.normal, 7.0);
            let at = beside(1.0 + wall, 0.0);
            if wall > 1.4 && wall < 7.0 && can_place(space, at, 0.5) {
                loose.push(LooseProp::new(LooseKind::Mannequin, at, to_road, seed));
            }
        }
        0.9.. => {
            for k in 0..2 + (seed * 4.0) as u32 {
                let k = f64::from(k);
                let at = beside(0.7 + ((k * 5.0 + seed * 9.0) % 3.0) * 0.35, k * 0.42 - 0.8);
                if can_place(space, at, 0.15) {
                    loose.push(LooseProp::new(LooseKind::Clod, at, k, (seed + k * 0.3) % 1.0));
                }
            }
        }
        ..0.545 => {
            let at = beside(2.6, 0.0);
            if can_place(space, at, 0.8) {
                loose.push(LooseProp::new(LooseKind::Snowman, at, to_road, seed));
            }
        }
        _ => {}
    }
}

/// Штабель картонных коробок.
fn add_boxes(loose: &mut LooseProps, [x, y]: [f64; 2], spot: &CurbSpot<'_>, seed: f64) {
    let ([dx, dy], [nx, ny]) = (spot.direction, spot.normal);
    let yaw = along_yaw(spot);
    let mut put = |at: [f64; 2], yaw: f64, seed: f64| loose.push(LooseProp::new(LooseKind::Cardboard, at, yaw, seed));
    put([x - dx * 0.33, y - dy * 0.33], yaw + 0.1, 0.1 + seed * 0.2);
    put([x + dx * 0.33, y + dy * 0.33], yaw - 0.14, 0.4 + seed * 0.2);
    put([x, y], yaw + seed, 0.7 + seed * 0.3);
    if seed < 0.5 {
        put([x + nx * 0.62, y + ny * 0.62], yaw + seed * 3.0, seed);
    }
}

/// Мячи, ворота и кегли на Дворцовой.
fn add_bowling_alley(loose: &mut LooseProps) {
    for ([x, y], seed) in [([57.0, -47.0], 0.1), ([61.0, -46.0], 0.4), ([44.0, -44.0], 0.75)] {
        loose.push(LooseProp::new(LooseKind::Ball, [x, y], 0.0, seed));
    }
    loose.push(LooseProp::new(LooseKind::Goal, [84.0, -44.0], PI * 1.5, 0.5));
    for row in 0..4 {
        for k in 0..=row {
            let at = [63.0 + f64::from(row) * 0.44, -41.0 + (f64::from(k) - f64::from(row) / 2.0) * 0.5];
            loose.push(LooseProp::new(LooseKind::Pin, at, 0.0, 0.5));
        }
    }
    loose.push(LooseProp::new(LooseKind::BowlingBall, [60.6, -41.0], 0.0, 0.5));
}

/// Бельё, мяч и снеговик в закрытых дворах центра: стены видны во все восемь сторон.
fn add_clothes_lines([left, bottom]: [f64; 2], space: &mut impl StreetSpace, loose: &mut LooseProps) {
    let mut placed = 0;
    for attempt in 0..150 {
        if placed >= 7 {
            break;
        }
        let attempt = f64::from(attempt);
        let roll = hash01(left + attempt * 7.0, bottom - attempt * 3.0);
        let [x, y] = [left + TILE_SIZE * roll, bottom + TILE_SIZE * hash01(bottom + attempt * 11.0, left + attempt)];
        if !can_place(space, [x, y], 1.9) {
            continue;
        }
        let wall = |k: u32| {
            let angle = f64::from(k) * PI / 4.0;
            space.wall_distance([x, y], [cos(angle), sin(angle)], 30.0)
        };
        if !(0..8).map(wall).all(|distance| (2.6..30.0).contains(&distance)) {
            continue;
        }
        placed += 1;
        let around = |turn: f64, reach: f64| [x + cos(roll * 9.0 + turn) * reach, y + sin(roll * 9.0 + turn) * reach];
        loose.push(LooseProp::new(LooseKind::ClothesLine, [x, y], roll * 6.0, roll));
        loose.push(LooseProp::new(LooseKind::Ball, around(0.0, 3.4), 0.0, roll));
        if roll > 0.5 {
            loose.push(LooseProp::new(LooseKind::Snowman, around(2.0, 3.6), roll * 20.0, roll));
        }
    }
}

/// Детская площадка или качели.
#[derive(Clone, Copy, Debug)]
pub struct Playground {
    pub at: [f64; 2],
    pub is_swing: bool,
}

/// Мяч, бельё и снеговик у площадок. Вызывается последним, когда площадки плитки уже стоят.
/// Площадки идут первыми, качели за ними.
pub fn scatter_playground_props(
    playgrounds: impl IntoIterator<Item = Playground>,
    origin: [f64; 2],
    space: &mut impl StreetSpace,
    loose: &mut LooseProps,
) {
    for Playground { at: [x, y], is_swing } in playgrounds {
        let roll = hash01(round(x), round(y));
        let around = |angle: f64, reach: f64| [x + cos(angle) * reach, y + sin(angle) * reach];
        let free = (0..8).map(f64::from).find_map(|k| {
            let angle = roll * 6.0 + k * 0.8;
            let at = around(angle, 4.5 + k * 0.4);
            (is_in_tile(origin, at) && can_place(space, at, 0.4)).then_some((at, angle))
        });
        let Some((at, angle)) = free else { continue };
        loose.push(LooseProp::new(LooseKind::Ball, at, angle, roll));
        let line = around(angle + 2.0, 7.0);
        if !is_swing && roll < 0.6 && can_place(space, line, 1.6) {
            loose.push(LooseProp::new(LooseKind::ClothesLine, line, roll * 6.0, roll));
        }
        let snowman = around(angle + 3.6, 6.0);
        if roll > 0.45 && can_place(space, snowman, 0.8) {
            loose.push(LooseProp::new(LooseKind::Snowman, snowman, roll * 9.0, roll));
        }
    }
}
