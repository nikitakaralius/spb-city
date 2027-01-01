//! Карнизы рисуют только рядом: из всего квартала отбираем отрезки вокруг смотрящего.

use crate::choose::Viewer;
use crate::city::{City, Role};
use crate::geometry::{Geometry, Part, WALL_STRIDE};
use glam::{DVec2, Vec2};
use std::ops::Range;

const RADIUS: f32 = 140.;

pub struct NearCornices {
    pub rows: Vec<u8>,
    /// участок в rows для каждой сетки города
    pub ranges: Vec<Range<u32>>,
    drawn_at: Option<(DVec2, f32)>,
}

impl NearCornices {
    pub fn new(city: &City) -> Self {
        Self { rows: Vec::new(), ranges: vec![0..0; city.header.meshes.len()], drawn_at: None }
    }

    /// Возвращает true, если отбор изменился.
    pub fn follow(&mut self, city: &City, geometry: &Geometry, viewer: &Viewer) -> bool {
        let height = (viewer.height - 20.).max(0.);
        let patience = if height > 8. { 24. } else { 8. };
        if self.drawn_at.is_some_and(|(place, was)| place.distance(viewer.place) < patience && (was - height).abs() < patience as f32) {
            return false;
        }
        self.drawn_at = Some((viewer.place, height));
        self.rows.clear();
        let reach = (RADIUS * RADIUS - height * height).max(0.) * 400.;
        for part in &geometry.parts {
            let mesh = &city.header.meshes[part.mesh];
            if mesh.role == Role::Cornice {
                let start = self.count();
                let local = Vec2::new(viewer.place.x as f32 - mesh.origin[0], -viewer.place.y as f32 - mesh.origin[2]) * 20.;
                self.take(geometry, part, local, reach);
                self.ranges[part.mesh] = start..self.count();
            }
        }
        true
    }

    fn count(&self) -> u32 {
        (self.rows.len() / WALL_STRIDE) as u32
    }

    fn take(&mut self, geometry: &Geometry, part: &Part, local: Vec2, reach: f32) {
        let rows = &geometry.walls[part.instances.start as usize * WALL_STRIDE..part.instances.end as usize * WALL_STRIDE];
        for row in rows.as_chunks::<WALL_STRIDE>().0 {
            let number = |at: usize| f32::from(i16::from_le_bytes([row[at], row[at + 1]]));
            let (start, end) = (Vec2::new(number(0), number(2)), Vec2::new(number(4), number(6)));
            let along = end - start;
            let nearest = start + along * ((local - start).dot(along) / along.length_squared().max(1.)).clamp(0., 1.);
            let (style, flags) = (row[19], row[20]);
            if nearest.distance_squared(local) <= reach && flags <= 127 && matches!(style, 0 | 1 | 6) {
                self.rows.extend_from_slice(row);
            }
        }
    }
}
