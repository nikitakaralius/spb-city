//! Дворы: что стоит на площадках и у стен.

use std::f64::consts::PI;

use shared::city::{TILE_SIZE, hash01};
use shared::js::{atan2, cos, max, sin};

use crate::props::scatter::StreetSpace;
use crate::props::{Prop, StreetKit};

/// Площадка двора.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct YardPlot {
    pub at: [f64; 2],
    pub yaw: f64,
    /// Половины длины и ширины.
    pub half: [f64; 2],
    pub seed: f64,
}

impl YardPlot {
    fn point(&self, along: f64, across: f64) -> [f64; 2] {
        let (c, s) = (cos(self.yaw), sin(self.yaw));
        [self.at[0] + c * along - s * across, self.at[1] + s * along + c * across]
    }
}

/// Луч до стены и её поворот.
struct NearWall {
    distance: f64,
    angle: f64,
}

/// Ближайшая стена по восьми сторонам. `turn`: поворот первого луча.
fn find_wall(space: &impl StreetSpace, at: [f64; 2], turn: f64, reach: f64) -> Option<NearWall> {
    let mut nearest = None;
    let mut best = reach;
    for k in 0..8 {
        let angle = f64::from(k) * PI / 4.0 + turn;
        let distance = space.wall_distance(at, [cos(angle), sin(angle)], reach);
        if distance < best {
            best = distance;
            nearest = Some(NearWall { distance, angle });
        }
    }
    nearest
}

/// Поворот стены: по двум лучам рядом с `angle`.
fn wall_yaw(space: &impl StreetSpace, at: [f64; 2], angle: f64, reach: f64) -> f64 {
    let [[ax, ay], [bx, by]] = [angle - 0.08, angle + 0.08].map(|angle| {
        let distance = space.wall_distance(at, [cos(angle), sin(angle)], reach);
        [cos(angle) * distance, sin(angle) * distance]
    });
    atan2(by - ay, bx - ax)
}

/// Расставляет предметы по площадкам двора и у стен. Если площадок на карте нет, а плитка далеко от центра
/// (`is_far`), площадки ищутся на газонах.
pub fn furnish_yards(plots: &[YardPlot], is_far: bool, origin: [f64; 2], space: &mut impl StreetSpace, kit: &mut StreetKit<'_>) {
    if plots.is_empty() && is_far {
        find_plots(origin, space).iter().for_each(|plot| furnish_plot(plot, origin, space, kit));
    } else {
        plots.iter().for_each(|plot| furnish_plot(plot, origin, space, kit));
    }
    furnish_walls(origin, space, kit);
}

fn find_plots([left, bottom]: [f64; 2], space: &impl StreetSpace) -> Vec<YardPlot> {
    let mut plots = vec![];
    for attempt in 0..160 {
        if plots.len() >= 26 {
            break;
        }
        let attempt = f64::from(attempt);
        let seed = hash01(left + attempt * 17.0, bottom - attempt * 5.0);
        let x = left + 10.0 + (TILE_SIZE - 20.0) * hash01(left - attempt * 3.0, bottom + attempt * 11.0);
        let y = bottom + 10.0 + (TILE_SIZE - 20.0) * hash01(bottom - attempt * 5.0, left + attempt * 3.0);
        let is_lawn = |[dx, dy]: [f64; 2]| space.is_on_lawn([x + dx, y + dy]);
        if ![[0.0, 0.0], [3.0, 0.0], [-3.0, 0.0], [0.0, 3.0], [0.0, -3.0]].into_iter().all(is_lawn)
            || space.is_near_road([x, y], 3.0)
            || space.is_obstructed([x, y], 2.5)
        {
            continue;
        }
        let Some(wall) = find_wall(space, [x, y], 0.2, 26.0).filter(|wall| (5.0..=25.0).contains(&wall.distance)) else { continue };
        plots.push(YardPlot { at: [x, y], yaw: wall_yaw(space, [x, y], wall.angle, 50.0), half: [4.5, 4.5], seed });
    }
    plots
}

fn furnish_plot(plot: &YardPlot, origin: [f64; 2], space: &mut impl StreetSpace, kit: &mut StreetKit<'_>) {
    let [length, width] = plot.half;
    let roll = plot.seed * 17.0 % 1.0;
    let seed = plot.seed * 41.0 % 1.0;
    let yaw = plot.yaw + if plot.seed * 67.0 % 1.0 < 0.5 { PI } else { 0.0 };
    let mut put = |prop: Prop, along: f64, across: f64, radius: f64| {
        let at = plot.point(along, across);
        if space.claim(at, radius) {
            kit.place(prop, [at[0] - origin[0], at[1] - origin[1], 0.15], yaw, seed);
        }
    };
    match roll {
        ..0.22 => {
            put(Prop::TyreBed, length * 0.4, 0.0, 1.3);
            if seed < 0.35 {
                put(Prop::Swan, -length * 0.45, width * 0.3, 0.6);
            }
        }
        ..0.25 => put(Prop::Swan, length * 0.5, -width * 0.4, 0.6),
        ..0.47 => put(Prop::Laundry, 0.0, 0.0, 2.6),
        ..0.6 => put(Prop::RugBeater, length * 0.3, width * 0.2, 1.2),
        ..0.74 => put(Prop::DominoTable, -length * 0.3, 0.0, 1.2),
        ..0.8 if width > 4.4 => put(Prop::Dovecote, 0.0, 0.0, 1.8),
        ..0.9 => put(Prop::TyreBed, -length * 0.4, width * 0.2, 1.3),
        _ => {}
    }
}

/// Гаражи, будки, кольца, перекладины и мусорки у стен.
fn furnish_walls(origin: [f64; 2], space: &mut impl StreetSpace, kit: &mut StreetKit<'_>) {
    let [left, bottom] = origin;
    for attempt in 0..130 {
        let attempt = f64::from(attempt);
        let roll = hash01(left + attempt * 13.0, bottom + attempt * 7.0);
        let x = left + 8.0 + (TILE_SIZE - 16.0) * hash01(left + attempt * 3.0, bottom - attempt * 11.0);
        let y = bottom + 8.0 + (TILE_SIZE - 16.0) * hash01(bottom + attempt * 5.0, left - attempt * 3.0);
        if space.is_near_road([x, y], 7.0) || space.is_on_lawn([x, y]) {
            continue;
        }
        let Some(wall) = find_wall(space, [x, y], 0.13, 16.0).filter(|wall| wall.distance >= 3.4) else { continue };
        // предмет, отступ от стены, половины длины и ширины
        let (prop, depth, half) = match roll {
            ..0.2 => {
                let count = 3 + (roll * 20.0) as u32 % 3;
                (Prop::Garages { count }, 3.6, [f64::from(count) * 1.6, 3.0])
            }
            ..0.3 => (Prop::TransformerBooth, 3.4, [2.4, 2.4]),
            ..0.4 => (Prop::BasketballHoop, 1.0, [0.8, 0.8]),
            ..0.5 => (Prop::RugBeater, 2.4, [1.3, 1.3]),
            ..0.58 => (Prop::GarbageBins, 2.4, [2.0, 2.0]),
            _ => continue,
        };
        let (c, s) = (cos(wall.angle), sin(wall.angle));
        let mut yaw = wall_yaw(space, [x, y], wall.angle, 40.0);
        if sin(yaw) * c - cos(yaw) * s > 0.0 {
            yaw += PI;
        }
        let at = [x + c * (wall.distance - depth), y + s * (wall.distance - depth)];
        let place = YardPlot { at, yaw, half, seed: roll };
        if is_clear(&place, space) && space.claim(at, max(half[0], half[1])) {
            kit.place(prop, [at[0] - left, at[1] - bottom, 0.15], yaw, roll * 37.0 % 1.0);
        }
    }
}

/// Под предметом нет домов, машин, газона и дороги.
fn is_clear(place: &YardPlot, space: &impl StreetSpace) -> bool {
    let [length, width] = place.half;
    [-length, -length / 2.0, 0.0, length / 2.0, length].into_iter().all(|along| {
        [-width, 0.0, width].into_iter().all(|across| {
            let at = place.point(along, across);
            !space.is_obstructed(at, 0.3) && !space.is_on_lawn(at) && !space.is_near_road(at, 1.5)
        })
    })
}
