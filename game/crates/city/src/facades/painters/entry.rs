use std::collections::HashMap;

use shared::geometry::Rgb;

use super::Front;
use crate::facades::catalog::{Door, FacadeHouse};
use crate::facades::pen::{Emit, Pen, around, shade};

const IRON: Rgb = [53.0, 60.0, 65.0];

/// Дом с обмеренными входами.
pub(super) fn paint(front: &Front<'_>, doors: &HashMap<usize, Door>, emit: Emit<'_>) -> f64 {
    let Front { width, height, .. } = *front;
    let FacadeHouse { wall, trim, base, .. } = *front.house;
    let (shadow, light) = (shade(base, 0.73), shade(trim, 1.05));
    let (x, y) = (front.axes(), front.floors());
    let whole = [0.0, width];
    let mut pen = Pen::new(emit, |low, high| high > low, light, shadow);
    pen.rect(whole, [0.0, y[1]], 0.0, base, 2);
    pen.rect(whole, [y[1], height], 0.0, wall, 2);
    pen.rect(whole, [0.0, 0.49], 0.08, shadow, 1);
    pen.sill(whole, [y[1] - 0.11, y[1] + 0.09], [0.0, 0.21], trim, 1);
    for floor in y[..y.len() - 1].iter().skip(2) {
        pen.rect(whole, [floor - 0.12, *floor], 0.1, shade(wall, 0.88), 1);
        pen.rect(whole, [*floor, floor + 0.09], 0.17, trim, 1);
    }
    pen.rect(whole, [height - 0.51, height - 0.29], 0.15, shadow, 1);
    pen.sill(whole, [height - 0.29, height], [0.0, 0.4], trim, 1);
    for (i, &center) in x.iter().enumerate() {
        let before = if i > 0 { center - x[i - 1] } else { 2.0 * center };
        let after = x.get(i + 1).map_or(2.0 * (width - center), |next| next - center);
        let pitch = before.min(after);
        for j in 0..y.len() - 1 {
            let door = doors.get(&i).copied().filter(|_| j == 0);
            add_opening(&mut pen, front.house, [center, pitch], [y[j], y[j + 1] - y[j]], [j, y.len() - 2], door);
        }
    }
    height
}

/// Окно или дверь. `number`: номер этажа и номер последнего.
fn add_opening(
    pen: &mut Pen<'_>,
    house: &FacadeHouse,
    [x, pitch]: [f64; 2],
    [floor, step]: [f64; 2],
    number: [usize; 2],
    door: Option<Door>,
) {
    let light = shade(house.trim, 1.05);
    let (is_door, is_main) = (door.is_some(), matches!(door, Some(Door::Main | Door::Staircase)));
    let low = if is_door { 0.06 } else { floor + 0.215 * step };
    let high = floor + f64::min(0.78 * step, step - if number[0] == number[1] { 0.7 } else { 0.35 });
    let widest = match door {
        Some(Door::Main | Door::Staircase) => 1.01,
        Some(Door::Shop) => 0.97,
        Some(_) => 0.73,
        None => 0.79,
    };
    let radius = (pitch * if is_door { 0.315 } else { 0.26 }).min(widest);
    let [a, b] = around(x, radius);
    let frame = if is_main { light } else { house.trim };
    let level = number[0] as f64;
    let pane = match door {
        Some(Door::Shop) | None => [51.0 + level * 3.0, 67.0 + level * 4.0, 78.0 + level * 5.0],
        Some(_) => [83.0, 62.0, 49.0],
    };
    pen.rect([a - 0.13, b + 0.13], [if is_door { 0.0 } else { low - 0.1 }, high + 0.13], 0.13, frame, 1);
    pen.rect([a, b], [low, high], 0.21, pane, 2);
    let bar = high - (high - low) * if is_door { 0.225 } else { 0.31 };
    let bar_color = if is_door { IRON } else { frame };
    pen.rect([a, b], [bar, high - 0.1], 0.26, if is_door { IRON } else { shade(pane, 1.26) }, 0);
    pen.rect([a, b], [high - 0.1, high], 0.26, shade(pane, 0.67), 0);
    pen.rect(around(x, 0.041), [low, bar], 0.33, bar_color, 0);
    pen.rect([a, b], [bar - 0.035, bar + 0.055], 0.33, bar_color, 0);
    if !is_door {
        pen.rect([a - 0.18, b + 0.18], [low - 0.13, low], 0.3, light, 0);
        return;
    }
    pen.rect([a, b], [0.055, 0.2], 0.3, IRON, 0);
    if is_main {
        pen.sill([a - 0.24, b + 0.24], [high + 0.13, high + 0.27], [0.0, 0.37], house.trim, 1);
        for (edge, z) in [(a, 0.32), (b, 0.21)] {
            pen.side(edge, [low, high], [z, 0.53 - z], shade(house.base, 0.73), 1);
        }
    }
}
