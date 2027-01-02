use shared::js::{self, cos, sin};
use shared::math::{Vec3, Vec4};

use super::simulation::{Puff, WISP_LIFE, Wisp};
use crate::weapon::quads::Sprite;

/// Камера для дыма.
#[derive(Clone, Copy)]
pub struct SmokeView<'a> {
    /// Место в мире на экране.
    pub to_clip: &'a dyn Fn(Vec3) -> Vec4,
    /// Приближение.
    pub zoom: f64,
    pub aspect: f64,
}

struct Spot {
    clip: Vec4,
    width: f64,
    alpha: f64,
    trail: u32,
    mark: f64,
}

const SMOOTHING: usize = 5;
const NEAREST: f64 = 0.05;
const CORNERS: [[f64; 2]; 6] = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];

/// Место звена, усреднённое с соседями по струйке.
fn smoothed(wisps: &[Wisp], i: usize) -> Vec3 {
    let reach = SMOOTHING.min(i).min(wisps.len() - 1 - i);
    let near = wisps[i - reach..=i + reach].iter().filter(|wisp| wisp.trail == wisps[i].trail);
    let sum = near.clone().fold(Vec3::ZERO, |sum, wisp| sum + wisp.drifting.at);
    let count = near.count() as f64;
    Vec3::new(sum.x / count, sum.y / count, sum.z / count)
}

fn spot_of(wisps: &[Wisp], i: usize, view: &SmokeView) -> Spot {
    let Wisp { drifting, strength, trail, mark } = wisps[i];
    let age = drifting.age;
    Spot {
        clip: (view.to_clip)(smoothed(wisps, i)),
        width: 0.006 + age * 0.03,
        alpha: 0.95 * strength * (age / 0.08).min(1.0) * js::pow(1.0 - age / WISP_LIFE, 1.4),
        trail,
        mark,
    }
}

impl Spot {
    fn joins(&self, near: &Self) -> bool {
        self.trail == near.trail && self.clip.w > NEAREST && near.clip.w > NEAREST
    }

    fn on_screen(&self, aspect: f64) -> [f64; 2] {
        [(self.clip.x / self.clip.w) * aspect, self.clip.y / self.clip.w]
    }
}

fn sideways(before: [f64; 2], after: [f64; 2]) -> [f64; 2] {
    let (x, y) = (after[0] - before[0], after[1] - before[1]);
    let length = js::hypot(&[x, y]);
    if length > 1e-5 { [-y / length, x / length] } else { [1.0, 0.0] }
}

/// Левая и правая точки струйки у этого звена.
fn wisp_edge(spots: &[Spot], i: usize, view: &SmokeView, [r, g, b]: [f64; 3]) -> [Sprite; 2] {
    let SmokeView { zoom, aspect, .. } = *view;
    let spot = &spots[i];
    let near =
        |index: Option<usize>| index.and_then(|index| spots.get(index)).filter(|near| spot.joins(near)).unwrap_or(spot).on_screen(aspect);
    let side = sideways(near(i.checked_sub(1)), near(Some(i + 1)));
    let reach = spot.width * zoom;
    let Vec4 { x, y, w, .. } = spot.clip;
    [-1.0, 1.0].map(|across| {
        [x + (side[0] / aspect) * reach * across, y + side[1] * reach * across, 0.0, w, r, g, b, spot.alpha, across, spot.mark * 7.0]
    })
}

pub fn wisp_quads(wisps: &[Wisp], view: &SmokeView, color: [f64; 3]) -> Vec<Sprite> {
    let spots: Vec<Spot> = (0..wisps.len()).map(|i| spot_of(wisps, i, view)).collect();
    let edges: Vec<[Sprite; 2]> = (0..spots.len()).map(|i| wisp_edge(&spots, i, view, color)).collect();
    let pairs = spots.windows(2).zip(edges.windows(2));
    pairs
        .filter(|(spots, _)| spots[0].joins(&spots[1]))
        .flat_map(|(_, edges)| {
            let ([left, right], [next_left, next_right]) = (edges[0], edges[1]);
            [left, right, next_right, left, next_right, next_left]
        })
        .collect()
}

fn puff_quad(puff: &Puff, view: &SmokeView, [r, g, b]: [f64; 3]) -> Option<[Sprite; 6]> {
    let SmokeView { to_clip, zoom, aspect } = *view;
    let Puff { drifting, life, size, seed } = *puff;
    let (age, clip) = (drifting.age, to_clip(drifting.at));
    if clip.w < NEAREST {
        return None;
    }
    let reach = (size + age.sqrt() * 0.13) * zoom;
    let alpha = 0.3 * (age / 0.03).min(1.0) * js::pow(1.0 - age / life, 1.5);
    let (s, c) = (sin(seed + age), cos(seed + age));
    Some(
        CORNERS.map(|[u, v]| {
            [clip.x + ((u * c - v * s) * reach) / aspect, clip.y + (u * s + v * c) * reach, 0.0, clip.w, r, g, b, alpha, u, v]
        }),
    )
}

pub fn puff_quads(puffs: &[Puff], view: &SmokeView, color: [f64; 3]) -> Vec<Sprite> {
    puffs.iter().filter_map(|puff| puff_quad(puff, view, color)).flatten().collect()
}
