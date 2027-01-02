//! Сетка плиток города и перевод широты с долготой в метры карты.

use crate::js;

pub const TILE_SIZE: f64 = 500.0;
pub const TILE_COLUMNS: usize = 65;
pub const TILE_ROWS: usize = 67;
pub const TILE_COUNT: usize = TILE_COLUMNS * TILE_ROWS;
pub const CITY_MIN_X: f64 = -15000.0;
pub const CITY_MIN_Y: f64 = -17000.0;

/// Номер плитки, `None` за краем города.
pub fn tile_index_at(x: f64, y: f64) -> Option<usize> {
    let column = ((x - CITY_MIN_X) / TILE_SIZE).floor();
    let row = ((y - CITY_MIN_Y) / TILE_SIZE).floor();
    let inside = column >= 0.0 && row >= 0.0 && column < TILE_COLUMNS as f64 && row < TILE_ROWS as f64;
    inside.then(|| column as usize + TILE_COLUMNS * row as usize)
}

pub fn project_lon_lat(lon: f64, lat: f64) -> [f64; 2] {
    let meters_per_lon = 111320.0 * js::cos((59.93905 * std::f64::consts::PI) / 180.0);
    [(lon - 30.3158) * meters_per_lon, (lat - 59.93905) * (111320.0 * 1.0009)]
}

/// Постоянное случайное число от 0 до 1 для точки или номера.
pub fn hash01(x: f64, y: f64) -> f64 {
    let mixed = js::int32(x).wrapping_mul(374761393).wrapping_add(js::int32(y).wrapping_mul(668265263)) as u32;
    let mixed = (mixed ^ mixed >> 13).wrapping_mul(1274126177);
    f64::from(mixed ^ mixed >> 16) / 4294967296.0
}
