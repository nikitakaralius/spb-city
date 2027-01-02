//! Действия с многоугольниками в сантиметрах: сложить, вычесть, раздуть. Перенос clipper-lib 6.4, порядок точек в ответе тот же.

mod offset;
mod sweep;

pub use offset::{Ends, JoinStyle, offset_paths, offset_paths_with};
pub use sweep::{Operation, Polygon, clip_paths, clip_to_polygons};

use shared::js::round;

pub const CLIP_SCALE: f64 = 100.0;

/// Точка в сантиметрах от угла плитки.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Point {
    pub x: i64,
    pub y: i64,
}

impl Point {
    pub const fn new(x: i64, y: i64) -> Self {
        Self { x, y }
    }

    /// Округляет место в метрах.
    pub fn from_meters([x, y]: [f64; 2]) -> Self {
        Self { x: round(x * CLIP_SCALE) as i64, y: round(y * CLIP_SCALE) as i64 }
    }

    pub fn to_meters(self) -> [f64; 2] {
        [self.x as f64 / CLIP_SCALE, self.y as f64 / CLIP_SCALE]
    }
}

pub type Path = Vec<Point>;

/// Контур в метрах становится путём с началом в углу плитки.
pub fn to_path(points: impl IntoIterator<Item = [f64; 2]>, [origin_x, origin_y]: [f64; 2]) -> Path {
    points.into_iter().map(|[x, y]| Point::from_meters([x - origin_x, y - origin_y])).collect()
}

/// Площадь со знаком, в квадратных сантиметрах.
pub fn area_of(path: &[Point]) -> f64 {
    if path.len() < 3 {
        return 0.0;
    }
    let mut area = 0.0;
    let mut last = path[path.len() - 1];
    for &point in path {
        area += (last.x + point.x) as f64 * (last.y - point.y) as f64;
        last = point;
    }
    -area * 0.5
}

pub(super) fn round_away(value: f64) -> i64 {
    (if value < 0.0 { (value - 0.5).ceil() } else { (value + 0.5).floor() }) as i64
}
