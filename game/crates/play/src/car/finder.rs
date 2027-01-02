use std::f64::consts::PI;

use canvas::Canvas;
use shared::js::{hypot, round};
use shared::math::Vec3;
use shared::view::{CameraMatrices, MapPlace, mark_place};

use crate::weapon::map_tile::fill_mark;

const ROOF: f64 = 1.9;
const DOT: f64 = 8.0;
const MOST_ON_MAP: usize = 3;
const COLOR: &str = "#14171a";
/// Силуэт машины на миникарте, вид сбоку.
const SIDE_VIEW: [[f64; 2]; 8] =
    [[-15.0, 7.0], [-15.0, 0.0], [-10.0, -1.0], [-6.0, -8.0], [6.0, -8.0], [10.0, -1.0], [15.0, 0.0], [15.0, 7.0]];
const WHEELS: [f64; 2] = [-8.0, 8.0];
const WHEEL: f64 = 3.0;

/// Общую машину показывать на экране не дальше `reach` метров. `is_hurried`: на ней сейчас быстрее.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Advice {
    pub reach: f64,
    pub is_hurried: bool,
}

/// Машина, которую игрок может найти.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FoundCar {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl FoundCar {
    fn distance(&self, [x, y]: [f64; 2]) -> f64 {
        hypot(&[self.x - x, self.y - y])
    }
}

/// Что показать на экране.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Offer {
    /// Кнопка «Машина»: игрок рядом и может сесть.
    Board,
    /// Метка над крышей: место на экране от -1 до 1, вверх положительное, и метры до машины.
    Mark { at: [f64; 2], distance: u32, is_hurried: bool },
}

/// Показывает, где стоит машина игрока, и предлагает сесть, когда он подошёл.
#[derive(Clone, Copy, Debug, Default)]
pub struct CarFinder {
    /// Машины общие, как в бою: метку на экране включает совет.
    pub is_shared: bool,
    pub advice: Advice,
}

impl CarFinder {
    /// `parked`: машина, пока игрок не за рулём. `is_marked`: игрок включил метку своей машины.
    pub fn offer(
        &self,
        parked: Option<FoundCar>,
        player: [f64; 2],
        is_on_foot: bool,
        can_board: bool,
        is_marked: bool,
        camera: &CameraMatrices,
    ) -> Option<Offer> {
        let car = parked?;
        if can_board {
            return Some(Offer::Board);
        }
        let distance = car.distance(player);
        let is_wanted = if self.is_shared { distance < self.advice.reach } else { is_marked };
        (is_on_foot && is_wanted).then(|| Offer::Mark {
            at: mark_place(camera.to_clip(Vec3::new(car.x, car.z + ROOF, -car.y))),
            distance: round(distance) as u32,
            is_hurried: self.advice.is_hurried,
        })
    }
}

/// Ближайшие общие машины на миникарте.
pub fn draw_shared(canvas: &mut Canvas, free: &[FoundCar], player: [f64; 2], yaw: f64, scale: f64, edge: f64) {
    let map = MapPlace::new(player, yaw, scale, edge);
    let mut near: Vec<&FoundCar> = free.iter().filter(|car| car.distance(player) < edge / scale).collect();
    near.sort_by(|a, b| a.distance(player).total_cmp(&b.distance(player)));
    for car in near.into_iter().take(MOST_ON_MAP) {
        let [x, y] = map.place([car.x, car.y]);
        canvas.begin_path();
        canvas.move_to(x + SIDE_VIEW[0][0], y + SIDE_VIEW[0][1]);
        for [right, down] in &SIDE_VIEW[1..] {
            canvas.line_to(x + right, y + down);
        }
        canvas.close_path();
        fill_mark(canvas, COLOR);
        canvas.begin_path();
        for right in WHEELS {
            canvas.arc(x + right, y + 8.0, WHEEL, 0.0, PI * 2.0);
        }
        fill_mark(canvas, COLOR);
    }
}

/// Своя машина на миникарте.
pub fn draw_found(canvas: &mut Canvas, car: FoundCar, player: [f64; 2], yaw: f64, scale: f64, edge: f64) {
    let [x, y] = MapPlace::new(player, yaw, scale, edge).place([car.x, car.y]);
    canvas.begin_path();
    canvas.arc(x, y, DOT, 0.0, PI * 2.0);
    fill_mark(canvas, COLOR);
}
