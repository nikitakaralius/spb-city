//! Юг города: линии электропередачи, бетонный забор и высокие мачты.

use super::Clearing;
use crate::js::{atan2, cos, sin};

pub const TALL_MASTS: [[f64; 2]; 3] = [[-7100.0, 4932.8], [-6846.9, 4650.0], [-6233.3, 4432.2]];

/// Красные огни мачт: место и высота.
pub fn mast_warning_lights() -> impl Iterator<Item = [f64; 3]> {
    TALL_MASTS.into_iter().flat_map(|[x, y]| {
        let around = (0..6).map(move |i| {
            let angle = f64::from(i) * 2.1;
            [x + 2.3 * cos(angle), y + 2.3 * sin(angle), if i < 3 { 62.0 } else { 121.0 }]
        });
        std::iter::once([x, y, 181.0]).chain(around)
    })
}

const HEAVY_POWER_LINE: [[f64; 2]; 13] = [
    [-1992.0, -6721.0],
    [-2061.0, -6867.0],
    [-2137.0, -7031.0],
    [-2193.0, -7167.0],
    [-2256.0, -7312.0],
    [-2321.0, -7331.0],
    [-2465.0, -7244.0],
    [-2604.0, -7164.0],
    [-2743.0, -7084.0],
    [-2899.0, -6992.0],
    [-3069.0, -6893.0],
    [-3235.0, -6802.0],
    [-3373.0, -6737.0],
];

const LIGHT_POWER_LINE: [[f64; 2]; 11] = [
    [-1980.0, -7091.0],
    [-2037.0, -7060.0],
    [-2120.0, -7040.0],
    [-2189.0, -7198.0],
    [-2245.0, -7325.0],
    [-2323.0, -7347.0],
    [-2473.0, -7259.0],
    [-2614.0, -7177.0],
    [-2751.0, -7098.0],
    [-2906.0, -7006.0],
    [-3077.0, -6907.0],
];

/// Опора линии, повёрнутая по направлению проводов.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pole {
    pub x: f64,
    pub y: f64,
    pub angle: f64,
}

fn poles(line: &[[f64; 2]]) -> Vec<Pole> {
    let pole = |(i, &[x, y]): (usize, &[f64; 2])| {
        let (before, after) = (line[i.saturating_sub(1)], line[(i + 1).min(line.len() - 1)]);
        Pole { x, y, angle: atan2(after[1] - before[1], after[0] - before[0]) }
    };
    line.iter().enumerate().map(pole).collect()
}

pub fn heavy_poles() -> Vec<Pole> {
    poles(&HEAVY_POWER_LINE)
}

pub fn light_poles() -> Vec<Pole> {
    poles(&LIGHT_POWER_LINE)
}

pub const CONCRETE_FENCE: [[f64; 2]; 2] = [[-2310.0, -7505.0], [-2245.2, -7353.0]];

pub fn clearings() -> Vec<Clearing> {
    let [start, end] = CONCRETE_FENCE;
    let along_fence = |i| {
        let at = |axis: usize| start[axis] + ((end[axis] - start[axis]) * f64::from(i)) / 20.0;
        Clearing::new(at(0), at(1), 3.4)
    };
    let mut clearings = vec![Clearing::new(-895.4, -7819.9, 9.0)];
    clearings.extend([heavy_poles(), light_poles()].concat().into_iter().map(|pole| Clearing::new(pole.x, pole.y, 4.5)));
    clearings.extend((0..21).map(along_fence));
    clearings
}
