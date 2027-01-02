//! Дорога, размеченная по длине, и её раскладка на полосы.

use crate::city::Road;
use crate::js;

/// Точка на дороге: место, высота, единичное направление езды, уклон.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TrackPoint {
    pub x: f64,
    pub y: f64,
    pub height: f64,
    pub dx: f64,
    pub dy: f64,
    pub slope: f64,
}

#[derive(Clone, Debug)]
pub struct RoadTrack {
    /// Расстояние от начала до каждой точки.
    pub distances: Vec<f64>,
}

impl RoadTrack {
    pub fn new(road: &Road) -> Self {
        let mut distances = vec![0.0];
        for i in 1..road.point_count() {
            let (a, b) = (road.point(i - 1), road.point(i));
            distances.push(distances[i - 1] + js::hypot(&[b[0] - a[0], b[1] - a[1]]));
        }
        Self { distances }
    }

    pub fn length(&self) -> f64 {
        self.distances[self.distances.len() - 1]
    }

    /// Место в `along` метрах от начала для едущего в сторону `direction`. Дорога та же, по которой размечали.
    pub fn sample(&self, road: &Road, along: f64, direction: f64) -> Option<TrackPoint> {
        if along < 0.0 || along > self.length() {
            return None;
        }
        let i = (1..self.distances.len()).find(|&i| self.distances[i] >= along && self.distances[i] != self.distances[i - 1])?;
        let n = self.distances[i] - self.distances[i - 1];
        let t = (along - self.distances[i - 1]) / n;
        let (a, b) = (road.point(i - 1), road.point(i));
        let (u, v) = (b[0] - a[0], b[1] - a[1]);
        let height = road.height(i - 1);
        let slope = (road.height(i) - height) / n;
        Some(TrackPoint {
            x: a[0] + t * u,
            y: a[1] + t * v,
            height: height + t * n * slope,
            dx: direction * u / n,
            dy: direction * v / n,
            slope: direction * slope,
        })
    }
}

/// Сколько на дороге полос и какой они ширины.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LaneLayout {
    pub lane_count: u32,
    pub lane_width: f64,
    /// Для шейдера дороги: после какой полосы справа проходит осевая, 0 у односторонних; бит 16 есть всегда.
    pub shader_bits: u32,
}

impl LaneLayout {
    /// `None`: число полос неизвестно или не подходит к ширине.
    pub fn of(road: &Road) -> Option<Self> {
        let rules = road.rules.as_ref()?;
        let lanes = rules.lanes?;
        let lane_count = lanes.total();
        let width = road.width / f64::from(lane_count);
        if !(1..=15).contains(&lane_count) || (road.lane_count != 0 && road.lane_count != lane_count) || width < 1.9 {
            return None;
        }
        let inset = rules.lines.as_ref().and_then(|lines| lines.inset).unwrap_or(0.0);
        let divider = if lanes.backward != 0 { lanes.forward } else { 0 };
        Some(Self { lane_count, lane_width: (road.width - inset) / f64::from(lane_count), shader_bits: 16 | divider })
    }
}

/// Какие разделители шейдер дороги рисует сам.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DividerMode {
    /// Все.
    Shader = 0,
    /// Осевую рисует отдельный проход.
    WithoutCenter = 1,
    /// Никаких.
    Nothing = 2,
}

impl DividerMode {
    pub fn of(road: &Road) -> Self {
        if road.clips_dashes {
            return Self::Nothing;
        }
        let Some(lines) = road.rules.as_ref().and_then(|rules| rules.lines.as_ref()) else { return Self::Shader };
        if lines.is_unmarked {
            Self::Nothing
        } else if LaneLayout::of(road).is_none() {
            Self::Shader
        } else if lines.forward.is_some() || lines.backward.is_some() || lines.is_approach {
            Self::Nothing
        } else {
            Self::WithoutCenter
        }
    }
}
