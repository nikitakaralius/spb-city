//! Дороги: ломаные с шириной, полосами и высотами.

use super::pack::{Pack, Pen};
use crate::driving::rules::{RoadControls, RoadRules};
use crate::math::length2;

/// Бортик вдоль дороги: сторона (-1 или 1), от какой точки и до какой, номера дробные.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Curb {
    pub side: f64,
    pub from: f64,
    pub to: f64,
}

#[derive(Clone, Debug, Default)]
pub struct Road {
    /// Место в списке дорог города.
    pub index: usize,
    /// 0 магистраль, 1..3 улицы, 4 дворы, 5 рельсы и съезды, 6 пешеходные.
    pub class: u8,
    pub is_bridge: bool,
    pub is_one_way: bool,
    pub is_over_water: bool,
    pub width: f64,
    pub lane_count: u32,
    /// Номер названия плюс один, 0: без названия.
    pub name_index: usize,
    /// Точки подряд: x, y, x, y.
    pub points: Vec<f32>,
    /// Высота в каждой точке, `None`: дорога лежит на земле.
    pub heights: Option<Vec<f32>>,
    /// Правила движения и знаки, есть только у карты с `routes.json`.
    pub rules: Option<RoadRules>,
    pub controls: RoadControls,
    /// Высшая точка моста, у остальных ноль.
    pub peak_height: f64,
    /// Насколько съезд приподнят над остальным полотном, ноль: не приподнят.
    pub track_lift: f64,
    pub max_sidewalk_offset: Option<f64>,
    pub curbs: Vec<Curb>,
    /// Нормали стыка с соседней дорогой в начале и в конце.
    pub joins: [Option<[f64; 2]>; 2],
    /// Мост не над водой.
    pub is_dry: bool,
    /// Полотно строится отдельно.
    pub has_own_deck: bool,
    /// Половина моста Александра Невского: 1 или 2, у остальных дорог 0.
    pub nevsky_half: u8,
    /// Широкий настил у набережной, в данных его нет.
    pub is_extra_deck: bool,
    /// Из короткой сети широких дорог, проспектом не считается.
    pub is_short_network: bool,
    /// Полосы рисует отдельный проход: их надо обрезать у трамвайных путей.
    pub clips_dashes: bool,
}

impl Road {
    pub fn point_count(&self) -> usize {
        self.points.len() / 2
    }

    pub fn point(&self, index: usize) -> [f64; 2] {
        [f64::from(self.points[index * 2]), f64::from(self.points[index * 2 + 1])]
    }

    pub fn first_point(&self) -> [f64; 2] {
        self.point(0)
    }

    pub fn last_point(&self) -> [f64; 2] {
        self.point(self.point_count() - 1)
    }

    /// Высота в точке ломаной, на земле ноль.
    pub fn height(&self, index: usize) -> f64 {
        self.heights.as_ref().map_or(0.0, |heights| f64::from(heights[index]))
    }

    pub fn join_at(&self, index: usize) -> Option<[f64; 2]> {
        match index {
            0 => self.joins[0],
            _ if index + 1 == self.point_count() => self.joins[1],
            _ => None,
        }
    }

    pub fn is_high_bridge(&self) -> bool {
        self.peak_height > 2.7
    }

    /// Широкая улица, у которой строятся полосы и разделитель.
    pub fn is_wide(&self) -> bool {
        self.class > 0 && self.class < 3 && self.width >= 10.0 && !self.is_short_network
    }

    pub(super) fn starts_at(&self, at: [f64; 2]) -> bool {
        let start = self.first_point();
        (start[0] - at[0]).abs() < 0.6 && (start[1] - at[1]).abs() < 0.6
    }

    pub(crate) fn length(&self) -> f64 {
        (1..self.point_count()).fold(0.0, |length, i| {
            let (a, b) = (self.point(i - 1), self.point(i));
            length + length2(b[0] - a[0], b[1] - a[1])
        })
    }
}

/// Эти мосты в пакете мостами не отмечены.
const UNMARKED_BRIDGES: [usize; 2] = [16669, 16677];

pub(super) fn read_roads(pack: &Pack<'_>) -> Vec<Road> {
    let mut stream = pack.stream("g_rd");
    let mut points = pack.stream("g_rp");
    let mut heights = pack.stream("g_rz");
    let mut pen = Pen::default();
    let read = |index| {
        let flags = stream.unsigned();
        let width = stream.unsigned() as f64 / 2.0;
        let lane_count = stream.unsigned() as u32;
        let name_index = stream.size();
        let size = stream.size();
        let has_heights = stream.unsigned() != 0;
        Road {
            index,
            class: (flags & 7) as u8,
            is_bridge: flags & 8 != 0 || UNMARKED_BRIDGES.contains(&index),
            is_one_way: flags & 16 != 0,
            is_over_water: flags & 32 != 0,
            width,
            lane_count,
            name_index,
            points: (0..size).flat_map(|_| pen.step(&mut points).map(|v| (v / 4.0) as f32)).collect(),
            heights: has_heights.then(|| (0..size).map(|_| (heights.unsigned() as f64 / 5.0) as f32).collect()),
            ..Road::default()
        }
    };
    (0..pack.header.roads).map(read).collect()
}

/// Ломаные трамвайных и железных путей.
pub(super) fn read_tracks(pack: &Pack<'_>, key: &str, count: usize) -> Vec<Vec<f32>> {
    let mut stream = pack.stream(key);
    let mut pen = Pen::default();
    let read = |_| {
        let size = stream.size();
        (0..size).flat_map(|_| pen.step(&mut stream).map(|v| (v / 4.0) as f32)).collect()
    };
    (0..count).map(read).collect()
}
