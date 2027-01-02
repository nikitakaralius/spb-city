//! Фонтаны: чаши, их контуры и отдельные струи.

use std::sync::LazyLock;

use super::letters::LetterStream;
use crate::js;
use crate::math::length2;

/// Чаша фонтана.
#[derive(Clone, Debug, PartialEq)]
pub struct Fountain {
    pub x: f64,
    pub y: f64,
    pub radius: f64,
    /// Контур от середины, у круглой чаши его нет.
    pub outline: Option<Vec<[f64; 2]>>,
    pub basin: Option<Basin>,
}

/// Прямоугольная чаша с рядами струй.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Basin {
    pub length: f64,
    pub width: f64,
    pub cos_yaw: f64,
    pub sin_yaw: f64,
    /// Сколько рядов струй, бывает ноль.
    pub jet_rows: u32,
}

/// Место, длина, ширина, поворот в градусах, ряды струй.
const RECTANGULAR: [([f64; 2], [f64; 2], f64, u32); 6] = [
    ([407.0, -9744.4], [56.0, 27.6], -91.5, 2),
    ([404.4, -9617.5], [56.0, 27.6], 91.5, 2),
    ([450.2, -9718.0], [40.0, 8.6], 90.0, 1),
    ([448.6, -9641.0], [42.0, 8.6], 90.0, 1),
    ([465.2, -9679.4], [16.0, 15.0], 90.0, 0),
    ([2222.6, 1712.5], [52.0, 13.6], 75.0, 1),
];

/// Все фонтаны города.
pub fn fountains() -> &'static [Fountain] {
    static FOUNTAINS: LazyLock<Vec<Fountain>> = LazyLock::new(read_fountains);
    &FOUNTAINS
}

fn read_fountains() -> Vec<Fountain> {
    let mut stream = LetterStream::new(include_str!("../../data/fountains.txt"));
    let (mut x, mut y) = (0, 0);
    let mut fountains = vec![];
    while !stream.is_over() {
        let corner_count = stream.signed();
        x += stream.signed();
        y += stream.signed();
        let (mut radius, mut outline) = (0.0, None);
        if corner_count == 0 {
            radius = stream.signed() as f64 / 5.0;
        } else {
            let (mut dx, mut dy) = (0, 0);
            let mut corners = vec![];
            for _ in 0..corner_count {
                dx += stream.signed();
                dy += stream.signed();
                let corner = [dx as f64 / 5.0, dy as f64 / 5.0];
                radius = js::max(radius, length2(corner[0], corner[1]));
                corners.push(corner);
            }
            outline = Some(corners);
        }
        fountains.push(Fountain { x: x as f64 / 5.0, y: y as f64 / 5.0, radius, outline, basin: None });
    }
    fountains.extend(RECTANGULAR.map(|([x, y], [length, width], degrees, jet_rows)| {
        let yaw = (degrees * std::f64::consts::PI) / 180.0;
        let (cos_yaw, sin_yaw) = (js::cos(yaw), js::sin(yaw));
        let outline = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]].map(|[side_x, side_y]: [f64; 2]| {
            let (along, across) = ((side_x * length) / 2.0, (side_y * width) / 2.0);
            [along * cos_yaw - across * sin_yaw, along * sin_yaw + across * cos_yaw]
        });
        let basin = Basin { length, width, cos_yaw, sin_yaw, jet_rows };
        Fountain { x, y, radius: length / 2.0, outline: Some(outline.to_vec()), basin: Some(basin) }
    }));
    fountains
}

/// Струя без чаши: место, высота, сила.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Jet {
    pub x: f64,
    pub y: f64,
    pub height: f64,
    pub strength: f64,
}

/// Высокая струя и по четыре низких с каждой стороны.
pub fn extra_jets() -> [Jet; 9] {
    const CENTER: Jet = Jet { x: 219.5, y: -8193.2, height: 16.0, strength: 2.0 };
    std::array::from_fn(|i| match i {
        0 => CENTER,
        _ => {
            let step = if i < 5 { i as f64 - 5.0 } else { i as f64 - 4.0 };
            Jet { y: CENTER.y + step * 1.15, height: 5.0, ..CENTER }
        }
    })
}
