use std::f64::consts::PI;

use shared::geometry::Rgb;

use super::{Front, elevation, paint_corner};
use crate::facades::catalog::{Balcony, FacadeHouse, Pattern, Portal, PortalShape, Surface};
use crate::facades::pen::{Emit, Pen, Point, arc_from_right, around, shade, steps};

/// Какая доля стены приходится на низкий дом.
const LOW_SHARE: f64 = 0.44109;
/// Сколько осей окон у низкого дома.
const LOW_AXES: usize = 10;

/// Простой дом с подъездом и дом Маковкиной из двух частей разной высоты.
pub(super) fn paint(front: &Front<'_>, emit: Emit<'_>) -> f64 {
    let Front { house, width, height, passage, low_part } = *front;
    match house.pattern {
        Pattern::Laboratory | Pattern::Entrance => {
            let part = Part { x: front.axes(), y: front.floors(), width, top: height, colors: [house.wall, house.base], roof: None };
            paint_part(house, &part, emit);
            return height + 0.2;
        }
        Pattern::Makovkina => {}
        _ => return elevation::paint(front, emit),
    }
    let split = width * LOW_SHARE;
    if let Some(row) = low_part {
        let mut far = |points: &[Point], color: Rgb, detail: u8| {
            if detail >= row.far_detail {
                emit(points, color, detail);
            }
        };
        paint_corner(&row.house, [split, height], None, &mut far);
    } else {
        let top = house.low_height.expect("у двойного дома обмерена низкая часть");
        let mut x = front.axes();
        x.truncate(LOW_AXES);
        let part = Part {
            x,
            y: vec![0.0, house.y[1] * height, 0.751 * top, top],
            width: split,
            top,
            colors: [[225.0, 178.0, 74.0], [156.0, 122.0, 67.0]],
            roof: Some(height),
        };
        paint_part(house, &part, emit);
    }
    let high = FacadeHouse {
        x: house.x[LOW_AXES..].iter().map(|share| (width * share - split) / (width - split)).collect(),
        pattern: Pattern::Plain,
        portal: Portal { axis: 0.0, shape: PortalShape::Segment },
        doors: vec![4],
        wide_axes: vec![0, 4, 8],
        balconies: house.balconies.iter().map(|balcony| Balcony { axis: balcony.axis - LOW_AXES as f64, ..*balcony }).collect(),
        ..house.clone()
    };
    let mut shifted = |points: &[Point], color: Rgb, detail: u8| {
        let points: Vec<Point> = points.iter().map(|&[x, y, z]| [x + split, y, z]).collect();
        emit(&points, color, detail);
    };
    let high = Front { house: &high, width: width - split, height, passage: passage.map(|at| at - split), low_part: None };
    elevation::paint(&high, &mut shifted)
}

/// Дом или его часть.
struct Part {
    x: Vec<f64>,
    y: Vec<f64>,
    width: f64,
    top: f64,
    /// Цвета стены и цоколя.
    colors: [Rgb; 2],
    /// Высота крыши, до которой от низкой части поднимается железный фартук.
    roof: Option<f64>,
}

fn paint_part(house: &FacadeHouse, part: &Part, emit: Emit<'_>) {
    const GLASS: Rgb = [60.0, 73.0, 81.0];
    let Part { x: axes, y: floors, width, top, colors: [wall, base], roof } = part;
    let (width, top, trim) = (*width, *top, house.trim);
    let (is_pair, is_laboratory) = (roof.is_some(), house.pattern == Pattern::Laboratory);
    let shadow = shade(trim, 0.6);
    let whole = [0.0, width];
    let mut pen = Pen::new(emit, |low, high| high > low, shadow, shadow);
    pen.rect(whole, [0.0, floors[1]], 0.0, *base, 2);
    pen.rect(whole, [floors[1], top], 0.0, *wall, 2);
    if let &Some(roof) = roof {
        pen.face(&[[0.0, top, 0.0], [width, top, 0.0], [width, roof, -0.5], [0.0, roof, -0.5]], [104.0, 105.0, 101.0], 2);
    }
    if house.surface == Surface::Rusticated || is_laboratory {
        for y in steps(0.73, floors[1] - 0.28, 0.4) {
            pen.rect(whole, [y, y + 0.06], 0.06, shadow, 0);
        }
    }
    for &level in &floors[1..] {
        let depth = if level == top { 0.38 } else { 0.19 };
        pen.rect(whole, [level - 0.31, level - 0.21], 0.11, shadow, 1);
        pen.rect(whole, [level - 0.21, level], depth, trim, 1);
        pen.underside(whole, level - 0.21, [0.0, depth], shadow, 1);
    }
    for (i, &x) in axes.iter().enumerate() {
        let before = if i > 0 { x - axes[i - 1] } else { x * 2.0 };
        let after = axes.get(i + 1).map_or(2.0 * (width - x), |next| next - x);
        let radius = (before.min(after) * 0.28).min(0.83);
        // у низкого дома третья ось заложена
        let is_blind = is_pair && i == 2;
        for j in 0..floors.len() - 1 {
            let is_door = !is_pair && j == 0 && i as f64 == house.portal.axis;
            let has_arch = is_laboratory && j == 0;
            let step = floors[j + 1] - floors[j];
            let low = if is_door { 0.1 } else { floors[j] + step * 0.21 };
            let high = floors[j] + step * 0.77 - if has_arch { radius } else { 0.0 };
            let pane = match () {
                () if is_blind => *wall,
                () if is_door => [54.0, 44.0, 37.0],
                () => GLASS,
            };
            pen.rect([x - radius - 0.13, x + radius + 0.13], [low - 0.08, high + 0.1], 0.13, trim, 1);
            pen.rect(around(x, radius), [low, high], 0.21, pane, 2);
            if has_arch {
                for (radius, z, color) in [(radius + 0.12, 0.18, trim), (radius, 0.27, pane)] {
                    let edge = |k: f64| arc_from_right([x, high], [radius, radius], z, k * PI / 8.0);
                    for k in (0..8).map(f64::from) {
                        pen.face(&[[x, high, z], edge(k), edge(k + 1.0)], color, 1);
                    }
                }
            }
            if is_blind {
                continue;
            }
            let bar = if has_arch { high - 0.08 } else { low + (high - low) * 0.69 };
            pen.rect(around(x, radius), [bar, bar + 0.09], 0.31, trim, 0);
            pen.rect(around(x, 0.04), [low, high], 0.31, trim, 0);
            if !is_door {
                pen.rect([x - radius - 0.16, x + radius + 0.16], [low - 0.14, low], 0.29, trim, 0);
            }
            if j == 1 {
                pen.rect([x - radius - 0.17, x + radius + 0.17], [high + 0.1, high + 0.23], 0.32, trim, 0);
            }
        }
    }
}
