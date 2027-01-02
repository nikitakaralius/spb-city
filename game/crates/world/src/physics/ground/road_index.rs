use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use shared::city::{CITY_MIN_X, CITY_MIN_Y, Road, TILE_COUNT, TILE_SIZE, tile_index_at};
use shared::math::{length2, lerp};

const REMEMBERED: usize = 60;

/// Дороги каждой плитки по номерам. Последний список у того, что за краем города.
pub struct RoadIndex {
    all: Vec<Vec<usize>>,
    elevated: Vec<Vec<usize>>,
    near: Mutex<HashMap<[i32; 3], Arc<[usize]>>>,
}

fn slot(tile: Option<usize>) -> usize {
    tile.unwrap_or(TILE_COUNT)
}

/// Плитки вдоль дороги с запасом 20 м в стороны.
fn tiles_along(road: &Road) -> Vec<usize> {
    let mut tiles = Vec::new();
    for index in 0..road.point_count().saturating_sub(1) {
        let (from, to) = (road.point(index), road.point(index + 1));
        let steps = (length2(to[0] - from[0], to[1] - from[1]) / 100.0).ceil().max(1.0);
        for step in 0..=steps as usize {
            let share = step as f64 / steps;
            let (x, y) = (lerp(from[0], to[0], share), lerp(from[1], to[1], share));
            for [dx, dy] in [[0.0, 0.0], [20.0, 0.0], [-20.0, 0.0], [0.0, 20.0], [0.0, -20.0]] {
                let tile = slot(tile_index_at(x + dx, y + dy));
                if !tiles.contains(&tile) {
                    tiles.push(tile);
                }
            }
        }
    }
    tiles
}

impl RoadIndex {
    pub fn new(roads: &[Road]) -> Self {
        let mut all = vec![Vec::new(); TILE_COUNT + 1];
        let mut elevated = vec![Vec::new(); TILE_COUNT + 1];
        for (index, road) in roads.iter().enumerate() {
            for tile in tiles_along(road) {
                all[tile].push(index);
                if road.is_bridge || road.heights.is_some() {
                    elevated[tile].push(index);
                }
            }
        }
        Self { all, elevated, near: Mutex::default() }
    }

    pub fn in_tile(&self, tile: Option<usize>) -> &[usize] {
        &self.all[slot(tile)]
    }

    /// Мосты и дороги с высотой.
    pub fn elevated_in(&self, tile: Option<usize>) -> &[usize] {
        &self.elevated[slot(tile)]
    }

    pub fn near(&self, x: f64, y: f64, radius: i32) -> Arc<[usize]> {
        let key = [((x - CITY_MIN_X) / TILE_SIZE).floor() as i32, ((y - CITY_MIN_Y) / TILE_SIZE).floor() as i32, radius];
        let mut near = self.near.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(roads) = near.get(&key) {
            return Arc::clone(roads);
        }
        let mut roads = Vec::new();
        for row in -radius..=radius {
            for column in -radius..=radius {
                let tile = tile_index_at(x + f64::from(column) * TILE_SIZE, y + f64::from(row) * TILE_SIZE);
                let fresh: Vec<usize> = self.in_tile(tile).iter().copied().filter(|road| !roads.contains(road)).collect();
                roads.extend(fresh);
            }
        }
        let roads: Arc<[usize]> = roads.into();
        if near.len() > REMEMBERED {
            near.clear();
        }
        near.insert(key, Arc::clone(&roads));
        roads
    }
}
