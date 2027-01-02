//! Маска земли в том виде, в каком её берёт видеокарта, и дорожки для пешеходов.

use shared::city::TILE_SIZE;
use shared::math::length2;

use super::site::Site;
use crate::landmarks::summer_garden::is_in_summer_garden;

/// Точек в строке маски.
const SIDE: usize = 1024;

/// Дорожка двора или парка.
#[derive(Clone, Debug, PartialEq, wincode::SchemaRead, wincode::SchemaWrite)]
pub struct YardPath {
    pub width: f64,
    pub points: Vec<[f64; 2]>,
}

/// Газон ли в этой точке города.
pub(super) fn is_lawn(mask: &[u8], [left, bottom]: [f64; 2], [x, y]: [f64; 2]) -> bool {
    let place = |meters: f64| ((meters * SIDE as f64) / TILE_SIZE).floor().clamp(0.0, SIDE as f64 - 1.0) as usize;
    let pixel = (place(TILE_SIZE - (y - bottom)) * SIDE + place(x - left)) * 4;
    mask[pixel] > 200 && mask[pixel + 1] < 60 && mask[pixel + 2] < 60
}

/// По биту на точку маски, младший бит первый.
pub(super) fn grass_bits(mask: &[u8]) -> Vec<u8> {
    let is_grass = |[red, green, blue, _]: &[u8; 4]| *red > 175 && *green < 50 && *blue < 50;
    let pack = |pixels: &[[u8; 4]]| pixels.iter().enumerate().fold(0, |bits, (i, pixel)| bits | u8::from(is_grass(pixel)) << i);
    mask.as_chunks::<4>().0.chunks(8).map(pack).collect()
}

/// Размывает асфальт по соседям и сжимает маску до пяти бит на цвет.
pub(super) fn pack_blurred(mask: &mut [u8]) -> Vec<u16> {
    blur_green(mask);
    super::super::ground_mask::pack_mask(mask)
}

fn blend(previous: u8, current: u8, next: u8) -> u8 {
    ((u16::from(previous) + 2 * u16::from(current) + u16::from(next) + 2) >> 2) as u8
}

/// Сначала строки, затем столбцы.
fn blur_green(mask: &mut [u8]) {
    const GREEN: usize = 1;
    let pixels = mask.as_chunks_mut::<4>().0;
    for row in pixels.chunks_mut(SIDE) {
        let mut previous = row[0][GREEN];
        for x in 0..SIDE {
            let current = row[x][GREEN];
            let next = row.get(x + 1).map_or(current, |pixel| pixel[GREEN]);
            row[x][GREEN] = blend(previous, current, next);
            previous = current;
        }
    }
    let mut above: Vec<u8> = pixels[..SIDE].iter().map(|pixel| pixel[GREEN]).collect();
    for i in 0..pixels.len() {
        let current = pixels[i][GREEN];
        let next = pixels.get(i + SIDE).map_or(current, |pixel| pixel[GREEN]);
        pixels[i][GREEN] = blend(above[i % SIDE], current, next);
        above[i % SIDE] = current;
    }
}

/// Дорожки плитки длиннее девяти метров.
pub(super) fn yard_paths(site: &Site<'_>) -> Vec<YardPath> {
    const DRIVEWAY: u8 = 3;
    let mut paths = vec![];
    for path in site.plan.paths.in_tile(site.tile) {
        let points = path.points.as_chunks::<2>().0;
        if !site.is_in_tile(points[0]) || is_in_summer_garden(points[0][0], points[0][1]) {
            continue;
        }
        let length = points.windows(2).fold(0.0, |sum, pair| sum + length2(pair[1][0] - pair[0][0], pair[1][1] - pair[0][1]));
        if length > 9.0 {
            paths.push(YardPath { width: if path.kind == DRIVEWAY { 3.6 } else { 1.7 }, points: points.to_vec() });
        }
    }
    paths
}
