//! Состав застройки вокруг точки: по нему считается, сколько машин и какие.

use crate::city::{Buildings, City, Road, TILE_SIZE, tile_index_at};
use crate::js;

/// Плотность застройки и доли жилья, центра и промзоны.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TileUsage {
    pub density: f64,
    pub home: f64,
    pub center: f64,
    pub industrial: f64,
}

/// Состав застройки всех плиток города.
#[derive(Clone, Debug)]
pub struct CityUsage {
    tiles: Vec<TileUsage>,
}

/// Площадь всех этажей дома.
fn floor_area(buildings: &Buildings, building: usize) -> f64 {
    let first_ring = buildings.first_ring[building] as usize;
    let (start, end) = (buildings.ring[first_ring] as usize, buildings.ring[first_ring + 1] as usize);
    let point = |i: usize| (f64::from(buildings.point_x[i]), f64::from(buildings.point_y[i]));
    let mut area = 0.0;
    let mut previous = end - 1;
    for i in start..end {
        let ((x, y), (previous_x, previous_y)) = (point(i), point(previous));
        area += previous_x * y - x * previous_y;
        previous = i;
    }
    let height = f64::from(buildings.height_quarters[building]) - f64::from(buildings.base_height_quarters[building]);
    (area.abs() / 2.0) * js::max(1.0, height / 13.0)
}

impl CityUsage {
    pub fn new(city: &City) -> Self {
        let buildings = &city.buildings;
        let usage_of = |tile: &std::ops::Range<u32>| {
            let (mut total, mut home, mut center, mut industrial) = (0.0, 0.0, 0.0, 0.0);
            for building in tile.start as usize..tile.end as usize {
                let area = floor_area(buildings, building);
                let style = buildings.style[building];
                total += area;
                if matches!(style, 0 | 6 | 10) {
                    center += area;
                }
                match style {
                    5 => industrial += area,
                    7 => industrial += area * 0.5,
                    4 | 6 => {}
                    _ => home += area,
                }
            }
            let share = js::or(total, 1.0);
            TileUsage {
                density: total / (TILE_SIZE * TILE_SIZE),
                home: home / share,
                center: center / share,
                industrial: industrial / share,
            }
        };
        Self { tiles: buildings.tiles.iter().map(usage_of).collect() }
    }

    /// Среднее по плитке и по четырём точкам в двухстах метрах.
    pub fn around(&self, x: f64, y: f64) -> TileUsage {
        let mut mix = TileUsage::default();
        for [dx, dy] in [[0.0, 0.0], [200.0, 0.0], [-200.0, 0.0], [0.0, 200.0], [0.0, -200.0]] {
            let Some(tile) = tile_index_at(x + dx, y + dy) else { continue };
            let usage = &self.tiles[tile];
            mix.density += usage.density / 5.0;
            mix.home += usage.home / 5.0;
            mix.center += usage.center / 5.0;
            mix.industrial += usage.industrial / 5.0;
        }
        mix
    }
}

/// Средняя точка ломаной, не середина по длине.
pub fn road_mid_point(road: &Road) -> [f64; 2] {
    road.point(road.points.len() / 4)
}
