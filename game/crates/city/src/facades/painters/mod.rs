//! Кто чем рисует фасад: у каждой улицы и у домов с именем архитектора свой рисунок.

mod avenue;
mod corner;
mod documented;
mod east;
mod elevation;
mod entry;
mod harbour;
mod joined;
mod north;
mod side_wall;
mod street;
mod west;

use super::catalog::{CornerRow, FacadeHouse, Pattern};
use super::pen::{Emit, Point};
use shared::geometry::Rgb;

pub(super) use corner::paint_corner;
pub(super) use side_wall::paint_side_wall;

/// Фасад, который рисуется.
#[derive(Clone, Copy)]
pub(super) struct Front<'a> {
    pub house: &'a FacadeHouse,
    pub width: f64,
    pub height: f64,
    /// Где проезд насквозь.
    pub passage: Option<f64>,
    /// Низкая часть дома, обмеренная отдельно.
    pub low_part: Option<&'a CornerRow>,
}

impl Front<'_> {
    fn axes(&self) -> Vec<f64> {
        self.house.x.iter().map(|x| x * self.width).collect()
    }

    fn floors(&self) -> Vec<f64> {
        self.house.y.iter().map(|y| y * self.height).collect()
    }
}

/// Рисует фасад и возвращает высоту его верха.
pub(super) fn paint(front: &Front<'_>, is_special: bool, emit: Emit<'_>) -> f64 {
    if !front.house.is_compact {
        return paint_by_style(front, is_special, emit);
    }
    // на переполненной плитке плоские рамы верхних окон видны только вблизи
    let house = front.house;
    let frame_depth = match house.street {
        Some(_) => 0.085,
        None if house.pattern == Pattern::Entrance => 0.13,
        None => 0.08,
    };
    let ground = house.y[1] * front.height;
    let mut output = |points: &[Point], color: Rgb, detail: u8| {
        let is_frame = matches!(points, &[a, b, _, d, ..]
            if a[1] > ground && b[0] - a[0] < 2.6 && d[1] - a[1] > 1.0 && points.iter().all(|point| point[2] == frame_depth));
        emit(points, color, if detail == 1 && is_frame { 0 } else { detail });
    };
    paint_by_style(front, is_special, &mut output)
}

fn paint_by_style(front: &Front<'_>, is_special: bool, emit: Emit<'_>) -> f64 {
    let house = front.house;
    if house.is_documented {
        return documented::paint(front, emit);
    }
    if house.is_avenue {
        return avenue::paint(front, emit);
    }
    if house.is_east {
        return east::paint(front, emit);
    }
    if let Some(street) = &house.street {
        return match street.harbour {
            _ if street.is_north => north::paint(front, street, emit),
            Some(style) => harbour::paint(front, street, style, emit),
            None => street::paint(front, street, emit),
        };
    }
    if let Some(doors) = &house.entry {
        return entry::paint(front, doors, emit);
    }
    if let Some(style) = house.west {
        return west::paint(front, style, emit);
    }
    if is_special { joined::paint(front, emit) } else { elevation::paint(front, emit) }
}
