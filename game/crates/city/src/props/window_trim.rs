//! Лепнина окон: подоконники, сандрики, замки и маскароны.

use shared::geometry::{FacadeTrim, Rgb};
use shared::js::{max, min, round};
use shared::math::fract;

use crate::geometry::FacadeGrid;

/// Здесь витрин и лепнины нет: точка и радиус.
pub const NO_SHOPFRONT_ZONES: [[f64; 3]; 1] = [[769.0, -484.0, 9.0]];

/// Фасад, на который ставится лепнина.
#[derive(Clone, Copy, Debug)]
pub struct TrimmedFacade {
    pub grid: FacadeGrid,
    /// Сталинский дом, иначе дореволюционный.
    pub is_stalinist: bool,
    /// Низ дома над землёй.
    pub base: f64,
    pub wall_color: Rgb,
    /// На первом этаже витрины: подоконников там нет.
    pub has_shop: bool,
}

/// Деталь у окна.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TrimPiece {
    pub kind: FacadeTrim,
    /// Место вдоль стены и высота.
    pub along: f64,
    pub height: f64,
    pub width: f64,
    pub stretch: f64,
    /// Три цвета по восемь бит.
    pub color: u32,
}

/// Яркость канала на свету, приближённо.
fn to_linear(channel: f64) -> f64 {
    channel * channel * (channel * 0.3 + 0.7)
}

/// Цвет лепнины: между цветом стены и белым.
fn trim_color(wall: Rgb, seed: f64) -> u32 {
    let tint = 0.35 + 0.45 * fract(seed * 19.1);
    let wall_share = if fract(seed * 53.9) >= 0.62 { 0.7 } else { 0.0 };
    let white = [0.88, 0.86, 0.8].map(to_linear);
    (0..3).fold(0, |packed, i| {
        let channel = to_linear(wall[i] / 255.0);
        let pale = white[i] * (1.0 - wall_share) + (channel * 1.35 + 0.05) * wall_share;
        let mixed = channel * 1.05 * (1.0 - tint) + pale * tint;
        packed * 256 + min(255.0, round(max(0.0, mixed).sqrt() * 255.0)) as u32
    })
}

/// Расставляет лепнину по окнам фасада. `is_free`: место вдоль стены, этаж и половина ширины окна.
pub fn window_trim(facade: &TrimmedFacade, is_free: impl Fn(f64, u32, f64) -> bool) -> Vec<TrimPiece> {
    let TrimmedFacade { grid, is_stalinist, base, wall_color, has_shop } = *facade;
    let FacadeGrid { floor_count, floor_height, first_floor, bay_count, bay_width, seed } = grid;
    let mut pieces = vec![];
    if seed <= 0.12 {
        return pieces;
    }
    let opening = if is_stalinist { 0.7 } else { 0.56 + 0.17 * fract(seed * 11.3) };
    let height_share = 0.55 + 0.08 * fract(seed * 5.7);
    let frame = 0.1 + 0.09 * fract(seed * 23.1);
    let has_accent = base < 1.0 && bay_count > 6 && bay_count % 2 == 1 && fract(seed * 3.3) < 0.6;
    let style = fract(seed * 41.3);
    let color = trim_color(wall_color, seed);
    for (floor, bay) in (0..floor_count).flat_map(|floor| (0..bay_count).map(move |bay| (floor, bay))) {
        let is_accent = has_accent && (f64::from(bay) - f64::from(bay_count) * 0.5 + 0.5).abs() < 1.6;
        let half = min(if is_accent { opening * 1.12 } else { opening }, bay_width * 0.3);
        let along = (f64::from(bay) + 0.5) * bay_width;
        let floor_y = first_floor + f64::from(floor) * floor_height;
        if !is_free(along, floor, half) {
            continue;
        }
        let mut add = |kind: FacadeTrim, height: f64, width: f64, stretch: f64| {
            pieces.push(TrimPiece { kind, along, height, width, stretch, color });
        };
        if floor == 0 {
            if !has_shop && bay_count >= 6 && (bay + (seed * 6.0) as u32) % 6 != 3 {
                add(FacadeTrim::WindowSill, floor_y + 1.0, 2.0 * (half + frame) + 0.1, 1.0);
            }
            continue;
        }
        let share = match floor {
            _ if floor == floor_count - 1 && floor_count > 3 => 0.5,
            1 => 0.66,
            _ => height_share,
        };
        let top = floor_y + 0.72 + floor_height * share;
        let head = 2.0 * (half + frame + 0.17);
        add(FacadeTrim::WindowSill, floor_y + 0.72, 2.0 * (half + frame) + 0.16, 1.0);
        if floor == 1 && floor_count > 2 {
            let pediment = if seed > 0.62 {
                FacadeTrim::TriangularPediment
            } else if style < 0.45 {
                FacadeTrim::CurvedPediment
            } else {
                FacadeTrim::StraightPediment
            };
            add(pediment, top, head, 1.0);
        } else if floor < floor_count - 1 || floor_count < 4 {
            if (floor + (style * 3.0) as u32).is_multiple_of(3) {
                add(FacadeTrim::StraightPediment, top - 0.1, head, 1.0);
            } else if style < 0.65 {
                add(FacadeTrim::Mascaron, top, 0.95, 1.0);
            } else {
                add(FacadeTrim::Keystone, top, 0.85, 0.75);
            }
        }
    }
    pieces
}
