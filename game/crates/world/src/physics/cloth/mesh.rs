use std::ops::Range;

use shared::js;

use super::art::SheetArt;
use super::parts::{Blueprint, Part, Sheet};

/// Дальше этого от начала координат сетку переносят к игроку.
const MAX_OFFSET: f64 = 300.0;

/// Сетка ткани без видеокарты.
#[derive(Clone, Debug)]
pub struct ClothMesh {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub colors: Vec<[f32; 4]>,
    /// Место в атласе; -1 у верёвок и зонтов, они одного цвета.
    pub uvs: Vec<[f32; 2]>,
    all_indices: Vec<u16>,
    /// Треугольники того, что сейчас видно.
    pub indices: Vec<u16>,
    /// Где в сцене начало координат, по x и z.
    pub origin: [f64; 2],
    /// Вершины, которые могли измениться в этом кадре.
    pub changed: Range<usize>,
    /// Какие-то части появились или пропали.
    pub(super) needs_reindex: bool,
    changes: ClothChanges,
}

/// Что, кроме мест вершин, залить на видеокарту.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ClothChanges {
    pub indices: bool,
    pub uvs: bool,
}

impl ClothMesh {
    pub(super) fn new(blueprint: Blueprint) -> Self {
        let Blueprint { colors, uvs, indices } = blueprint;
        Self {
            positions: vec![[0.0; 3]; colors.len()],
            normals: vec![[0.0; 3]; colors.len()],
            colors,
            uvs,
            all_indices: indices,
            indices: Vec::new(),
            origin: [0.0; 2],
            changed: 0..0,
            needs_reindex: true,
            changes: ClothChanges::default(),
        }
    }

    pub fn triangle_count(&self) -> usize {
        self.indices.len() / 3
    }

    /// Сколько индексов у всей ткани.
    pub fn index_capacity(&self) -> usize {
        self.all_indices.len()
    }

    /// Что изменилось с прошлого вопроса.
    pub fn take_changes(&mut self) -> ClothChanges {
        std::mem::take(&mut self.changes)
    }

    pub(super) fn show(&mut self, part: &mut Part, is_shown: bool) {
        part.is_shown = is_shown;
        self.needs_reindex = true;
    }

    /// Рисует на полотне картинку из атласа.
    pub(super) fn set_art(&mut self, sheet: &Sheet, art: SheetArt, is_mirrored: bool) {
        self.changes.uvs = true;
        let [x, y, width, height] = art.rect();
        let (columns, rows) = ((sheet.columns - 1) as f64, (sheet.rows - 1) as f64);
        for j in 0..sheet.rows {
            for i in 0..sheet.columns {
                let across = i as f64 / columns;
                let across = if is_mirrored { 1.0 - across } else { across };
                self.uvs[sheet.part.first_vertex + j * sheet.columns + i] =
                    [((x + 1.0 + (width - 2.0) * across) / 1024.0) as f32, ((y + 1.0 + ((height - 2.0) * j as f64) / rows) / 512.0) as f32];
            }
        }
    }

    pub(super) fn move_origin_to(&mut self, x: f64, z: f64) {
        if (x - self.origin[0]).abs() > MAX_OFFSET || (z - self.origin[1]).abs() > MAX_OFFSET {
            self.origin = [js::round(x), js::round(z)];
        }
    }

    /// Ставит вершину; место в сцене.
    pub(super) fn set(&mut self, vertex: usize, [x, y, z]: [f64; 3], normal: [f64; 3]) {
        self.positions[vertex] = [x as f32, y as f32, z as f32];
        self.normals[vertex] = normal.map(|part| part as f32);
    }

    /// Собирает треугольники видимых частей, если они поменялись.
    pub(super) fn reindex<'a>(&mut self, parts: impl Iterator<Item = &'a Part>) {
        if !std::mem::take(&mut self.needs_reindex) {
            return;
        }
        self.changes.indices = true;
        self.indices.clear();
        self.changed = self.positions.len()..0;
        for part in parts.filter(|part| part.is_shown) {
            let indices = &self.all_indices[part.indices.clone()];
            let end = indices.iter().max().map_or(0, |&last| usize::from(last) + 1);
            self.changed = self.changed.start.min(part.first_vertex)..self.changed.end.max(end);
            self.indices.extend_from_slice(indices);
        }
    }
}
