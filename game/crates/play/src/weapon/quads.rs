//! Плоские картинки перед глазами: вспышка, марка прицела, окуляр, след пули.

use shared::js::{self, cos, sin};
use shared::math::{Vec3, Vec4};

use super::aim::{Lens, Reticle};
use super::projection::GunLens;

/// Вершина спрайта: место на экране, цвет с прозрачностью, место внутри картинки.
pub type Sprite = [f64; 10];

/// След пули в мире.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tracer {
    pub from: Vec3,
    pub to: Vec3,
    pub age: f64,
}

/// Вспышка у ствола.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flash {
    pub center: Vec3,
    pub size: f64,
    pub turn: f64,
    pub strength: f64,
}

pub const TRACER_LIFE: f64 = 0.12;
const TRACER_SPEED: f64 = 420.0;
const TRACER_START: f64 = 6.0;
const NEAREST: f64 = 0.05;

const SQUARE: [[f64; 2]; 4] = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];
const TRIANGLES: [usize; 6] = [0, 1, 2, 0, 2, 3];
const FLASH_PETALS: [[f64; 2]; 3] = [[1.0, 0.35], [0.35, 1.0], [0.6, 0.6]];

fn quad(corners: [[f64; 4]; 4], [r, g, b, a]: [f64; 4]) -> [Sprite; 6] {
    TRIANGLES.map(|i| {
        let ([x, y, z, w], [u, v]) = (corners[i], SQUARE[i]);
        [x, y, z, w, r, g, b, a, u, v]
    })
}

/// Точка в осях камеры на экране.
fn project(x: f64, y: f64, z: f64, lens: GunLens) -> [f64; 4] {
    [x * lens[0], y * lens[1], -z * 1.002 - 0.02, -z]
}

pub fn flash_quads(Flash { center, size, turn, strength }: Flash, lens: GunLens) -> Vec<Sprite> {
    let petal = |(i, [width, height]): (usize, [f64; 2])| {
        let angle = turn + i as f64 * 0.5;
        let (s, c) = (sin(angle), cos(angle));
        let corners = SQUARE.map(|[u, v]| {
            let (x, y) = (u * width, v * height);
            project(center.x + (x * c - y * s) * size, center.y + (x * s + y * c) * size, center.z, lens)
        });
        quad(corners, if i == 2 { [1.0, 0.95, 0.75, strength] } else { [1.0, 0.6, 0.2, strength] })
    };
    FLASH_PETALS.into_iter().enumerate().flat_map(petal).collect()
}

fn square_at(at: Vec3, size: f64, lens: GunLens) -> [[f64; 4]; 4] {
    SQUARE.map(|[u, v]| project(at.x + u * size, at.y + v * size, at.z, lens))
}

pub fn reticle_quad(at: Vec3, Reticle { size, dot, ring }: Reticle, lens: GunLens) -> [Sprite; 6] {
    quad(square_at(at, size, lens), [dot, ring, 0.0, 1.0])
}

/// `mark`: сдвиг метки от середины окуляра, `open`: насколько окуляр открыт.
pub fn lens_quad(at: Vec3, Lens { radius, etched }: Lens, mark: [f64; 2], open: f64, lens: GunLens) -> [Sprite; 6] {
    quad(square_at(at, radius, lens), [mark[0] / radius, mark[1] / radius, open, f64::from(u8::from(etched))])
}

/// Летящий след пули. `to_clip` переводит точку мира в координаты экрана.
pub fn tracer_quads(Tracer { from, to, age }: Tracer, to_clip: &dyn Fn(Vec3) -> Vec4, aspect: f64) -> Option<[Sprite; 6]> {
    let delta = to - from;
    let length = js::hypot(&delta.to_array());
    let head = js::min(1.0, (age * TRACER_SPEED + TRACER_START) / length);
    let tail = js::clamp(((age - 0.035) * 60.0) / length, 0.0, head * 0.98);
    let [start, end] = [tail, head].map(|part| to_clip(from + delta * part));
    if start.w < NEAREST || end.w < NEAREST {
        return None;
    }
    let line = [(end.x / end.w - start.x / start.w) * aspect, end.y / end.w - start.y / start.w];
    let long = js::or(js::hypot(&line), 1.0);
    let edge = |point: Vec4, sign: f64| {
        let width = js::max(0.004, 0.012 / point.w) * point.w;
        let side = [(-line[1] / long / aspect) * width, (line[0] / long) * width];
        [point.x + side[0] * sign, point.y + side[1] * sign, 0.0, point.w]
    };
    Some(quad([edge(start, -1.0), edge(end, -1.0), edge(end, 1.0), edge(start, 1.0)], [1.0, 0.8, 0.45, 1.0 - age / TRACER_LIFE]))
}
