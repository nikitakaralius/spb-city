use std::f64::consts::PI;

use shared::js::{self, atan2, round};
use shared::math::length2;

use super::WALL_DEPTH;

/// Ворота: середина, ширина и высота.
#[derive(Clone, Copy)]
pub struct Arch {
    pub x: f64,
    pub width: f64,
    pub top: f64,
}

/// Малый фронтон: середина и ширина.
#[derive(Clone, Copy)]
pub struct Pediment {
    pub x: f64,
    pub width: f64,
}

/// Места окон, колонн, фронтонов и арок.
#[derive(Default)]
struct Places {
    windows: Vec<f64>,
    columns: Vec<f64>,
    pediments: Vec<Pediment>,
    arches: Vec<Arch>,
}

/// Разметка одного фасада.
pub struct FacadeLayout {
    pub index: usize,
    pub middle: [f64; 2],
    pub degrees: f64,
    pub half_length: f64,
    pub wall_end: f64,
    /// Углы дома наружу.
    pub is_start_convex: bool,
    pub is_end_convex: bool,
    pub is_main_front: bool,
    pub is_plain_front: bool,
    pub windows: Vec<f64>,
    pub columns: Vec<f64>,
    pub pediments: Vec<Pediment>,
    pub arches: Vec<Arch>,
}

fn is_convex_turn(edge: [f64; 4], next: [f64; 4]) -> bool {
    (edge[2] - edge[0]) * (next[3] - next[1]) - (edge[3] - edge[1]) * (next[2] - next[0]) > 0.0
}

/// Длинный главный фасад.
fn place_main_front() -> Places {
    let mut places = Places::default();
    for side in [1.0, -1.0] {
        places.pediments.push(Pediment { x: side * 31.0, width: 5.0 });
        places.columns.extend([37.4, 36.1, 33.2, 28.8, 24.6, 13.6, 12.2, 7.2, 5.8].map(|x| side * x));
        places.windows.extend([34.9, 31.0, 26.7, 22.3, 19.0, 15.7].map(|x| side * x));
    }
    places.arches =
        vec![Arch { x: -9.8, width: 4.0, top: 7.7 }, Arch { x: 0.0, width: 5.6, top: 8.7 }, Arch { x: 9.8, width: 4.0, top: 7.7 }];
    places
}

fn place_side_front(length: f64, middle_y: f64, is_plain: bool, is_start_convex: bool, is_end_convex: bool) -> Places {
    let mut places = Places::default();
    if length < 3.2 {
        return places;
    }
    let half_length = length / 2.0;
    let bays = js::max(1.0, round((length - 1.0) / 4.15));
    let bay_width = (length - 1.6) / bays;
    let count = bays as u32;
    let has_dense_columns = middle_y > 195.0 || length < 17.0;
    places.windows.extend((0..count).map(|i| -half_length + 0.8 + (f64::from(i) + 0.5) * bay_width));
    if length <= 5.6 || is_plain {
        return places;
    }
    for i in 0..=count {
        let x = -half_length + 0.8 + f64::from(i) * bay_width;
        if i == 0 {
            if is_start_convex {
                places.columns.push(x + 0.15);
            }
        } else if i == count {
            if is_end_convex {
                places.columns.push(x - 0.15);
            }
        } else if has_dense_columns || i % 3 == 0 {
            places.columns.push(x);
        }
    }
    if is_start_convex && is_end_convex {
        if length > 14.0 && count > 2 {
            places.columns.extend([half_length - 2.15, -(half_length - 2.15)]);
        }
        if length > 11.0 && length < 17.0 {
            places.pediments.push(Pediment { x: 0.0, width: 4.6 });
        }
    }
    places
}

impl FacadeLayout {
    /// По стороне контура. Слишком короткая ничего не даёт.
    pub fn new(edges: &[[f64; 4]], index: usize) -> Option<Self> {
        let edge = edges[index];
        let [x0, y0, x1, y1] = edge;
        let length = length2(x1 - x0, y1 - y0);
        if length < 1.0 {
            return None;
        }
        let is_start_convex = is_convex_turn(edges[(index + edges.len() - 1) % edges.len()], edge);
        let is_end_convex = is_convex_turn(edge, edges[(index + 1) % edges.len()]);
        let [middle_x, middle_y] = [(x0 + x1) / 2.0, (y0 + y1) / 2.0];
        let half_length = length / 2.0;
        let is_main_front = length > 70.0;
        let is_plain_front = x0 + x1 > -160.0 && middle_x > -80.0 && middle_x < -5.0 && middle_y > 165.0 && middle_y < 255.0;
        let Places { windows, mut columns, pediments, arches } = if is_main_front {
            place_main_front()
        } else {
            place_side_front(length, middle_y, is_plain_front, is_start_convex, is_end_convex)
        };
        columns.sort_by(f64::total_cmp);
        Some(Self {
            index,
            middle: [middle_x, middle_y],
            degrees: atan2(y1 - y0, x1 - x0) * 180.0 / PI,
            half_length,
            wall_end: half_length + if is_end_convex { WALL_DEPTH } else { 0.0 },
            is_start_convex,
            is_end_convex,
            is_main_front,
            is_plain_front,
            windows,
            columns,
            pediments,
            arches,
        })
    }

    /// Насколько стена заходит за начало, чтобы закрыть угол.
    pub fn start_overhang(&self) -> f64 {
        if self.is_start_convex { WALL_DEPTH } else { 0.0 }
    }
}
