//! Посадки и площадки, которых нет в карте: сквер на Петроградской, аллеи, клумбы.

use std::f64::consts::PI;

use crate::js::{cos, sin};

/// Середина круглой площадки в сквере.
pub const ROUND_PLAZA_CENTER: [f64; 2] = [-522.0, 3103.1];

/// Дорожки сквера: круглая площадка и аллея от неё.
pub fn garden_paved_areas() -> [Vec<[f64; 2]>; 2] {
    let [x, y] = ROUND_PLAZA_CENTER;
    let plaza = (0..28).map(|i| (f64::from(i) * PI) / 14.0).map(|angle| [x + cos(angle) * 14.4, y + sin(angle) * 14.4]);
    let alley = vec![
        [-509.4, 3107.6],
        [-490.6, 3119.9],
        [-464.6, 3137.9],
        [-450.6, 3146.9],
        [-432.2, 3159.8],
        [-435.0, 3163.9],
        [-453.4, 3151.1],
        [-467.4, 3142.1],
        [-493.4, 3124.1],
        [-511.6, 3112.2],
    ];
    [plaza.collect(), alley]
}

/// Ряд деревьев от точки до точки.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TreeRow {
    pub from: [f64; 2],
    pub to: [f64; 2],
    /// Размер или порода, у обычных рядов не задан.
    pub kind: Option<u8>,
}

const fn row(from: [f64; 2], to: [f64; 2], kind: u8) -> TreeRow {
    TreeRow { from, to, kind: Some(kind) }
}

const fn plain_row(from: [f64; 2], to: [f64; 2]) -> TreeRow {
    TreeRow { from, to, kind: None }
}

pub const TREE_ROWS: [TreeRow; 22] = [
    row([2165.0, 1641.0], [2174.0, 1674.0], 1),
    row([2233.0, 1613.0], [2244.0, 1656.0], 1),
    plain_row([479.0, -9775.0], [476.0, -9701.0]),
    plain_row([475.0, -9659.0], [473.0, -9578.0]),
    plain_row([2252.0, 1664.0], [2268.0, 1724.0]),
    plain_row([2246.0, 1665.0], [2263.0, 1726.0]),
    plain_row([2178.0, 1684.0], [2194.0, 1744.0]),
    plain_row([2170.0, 1686.0], [2195.0, 1782.0]),
    row([-451.5, 3155.8], [-456.0, 3161.0], 1),
    row([-446.2, 3145.4], [-441.2, 3142.6], 1),
    row([-558.0, 3126.0], [-541.0, 3130.5], 2),
    row([-530.0, 3135.0], [-513.0, 3143.0], 2),
    row([-499.5, 3149.0], [-471.0, 3160.0], 2),
    row([-560.0, 3108.0], [-554.5, 3092.0], 2),
    row([-551.0, 3106.0], [-543.0, 3094.0], 2),
    row([-549.0, 3070.0], [-541.0, 3042.0], 2),
    row([-542.0, 3084.0], [-532.0, 3080.0], 2),
    row([-504.0, 3070.5], [-484.0, 3094.5], 2),
    row([-473.0, 3106.0], [-461.0, 3117.5], 2),
    row([-501.0, 3129.0], [-499.5, 3122.0], 2),
    row([-490.0, 3129.0], [-486.0, 3133.0], 2),
    row([-454.0, 3127.0], [-453.5, 3132.5], 2),
];

/// Кусты: место и полуразмеры пятна.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShrubBed {
    pub x: f64,
    pub y: f64,
    pub size: [f64; 2],
}

pub fn shrub_beds() -> impl Iterator<Item = ShrubBed> {
    let beds = [
        (311.5, [-9585.0, -9606.0, -9627.0, -9648.0], [1.1, 1.1]),
        (317.6, [-9713.0, -9733.0, -9753.0, -9773.0], [1.1, 1.1]),
        (473.0, [-9751.5, -9738.5, -9726.5, -9713.0], [1.2, 2.8]),
        (469.6, [-9644.0, -9630.0, -9617.0, -9603.0], [1.2, 2.8]),
    ];
    beds.into_iter().flat_map(|(x, rows, size)| rows.map(|y| ShrubBed { x, y, size }))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FlowerbedShape {
    Bowl,
    Ball,
    /// Поворот в градусах, длина и ширина.
    Carpet {
        degrees: f64,
        length: f64,
        width: f64,
    },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flowerbed {
    pub x: f64,
    pub y: f64,
    pub shape: FlowerbedShape,
}

pub fn flowerbeds() -> Vec<Flowerbed> {
    let carpet = |x, y, degrees, length, width| Flowerbed { x, y, shape: FlowerbedShape::Carpet { degrees, length, width } };
    let bowls = [30.0, 44.0, 58.0].into_iter().flat_map(|offset| [-9681.0 + offset, -9681.0 - offset]);
    let balls = shrub_beds().take(8);
    bowls
        .map(|y| Flowerbed { x: 367.0, y, shape: FlowerbedShape::Bowl })
        .chain(balls.map(|ShrubBed { x, y, .. }| Flowerbed { x, y, shape: FlowerbedShape::Ball }))
        .chain([carpet(2202.8, 1640.8, 72.3, 26.4, 8.6), carpet(-446.2, 3159.1, 35.2, 8.0, 1.5), carpet(-443.0, 3149.6, 35.2, 5.4, 1.4)])
        .collect()
}
