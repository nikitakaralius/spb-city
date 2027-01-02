//! Дома: номер дома служит индексом во всех колонках.

use std::ops::Range;

use indexmap::IndexMap;

use super::grid::{TILE_COUNT, hash01};
use super::pack::{Pack, Pen};

/// Арка в доме: номер ребра по всем контурам дома, место на ребре в метрах, узкая ли.
#[derive(Clone, Debug, PartialEq)]
pub struct Arch {
    pub edge: usize,
    pub offset: f64,
    pub is_narrow: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Buildings {
    pub count: usize,
    /// Сколько домов было в пакете: дальше идут части домов, разрезанных проездами.
    pub packed_count: usize,
    /// Верх в четвертях метра.
    pub height_quarters: Vec<u16>,
    /// Низ: у надстроек и частей над проездами он выше земли.
    pub base_height_quarters: Vec<u16>,
    /// Вид застройки: 0 старые дома, 1 сталинские, 2 хрущёвки и дальше по видам стен.
    pub style: Vec<u8>,
    /// Номер цвета в палитре плюс один, 0: цвета нет.
    pub wall_color: Vec<u16>,
    pub roof_color: Vec<u16>,
    pub roof_shape: Vec<u8>,
    pub roof_height_quarters: Vec<u16>,
    pub flags: Vec<u8>,
    pub point_x: Vec<f32>,
    pub point_y: Vec<f32>,
    /// Первый контур дома, дальше идут дворы. На один больше, чем домов.
    pub first_ring: Vec<u32>,
    /// Первая точка контура. На один больше, чем контуров.
    pub ring: Vec<u32>,
    /// Дома каждой плитки.
    pub tiles: Vec<Range<u32>>,
    pub arches: IndexMap<usize, Vec<Arch>>,
    pub no_shops: Vec<bool>,
    /// Номер улицы в названиях плюс один, 0: адреса нет.
    pub street: Vec<u16>,
    /// Номер строки в списке номеров домов.
    pub house_number: Vec<Option<u32>>,
    /// Своё зерно у частей разрезанных домов, у остальных ноль.
    pub seed: Vec<i32>,
    /// Название дома: номер в списке названий.
    pub name: IndexMap<usize, usize>,
}

impl Buildings {
    /// Контуры дома: первый внешний, остальные дворы.
    pub fn rings_of(&self, building: usize) -> Range<usize> {
        self.first_ring[building] as usize..self.first_ring[building + 1] as usize
    }

    pub fn points_of_ring(&self, ring: usize) -> Range<usize> {
        self.ring[ring] as usize..self.ring[ring + 1] as usize
    }

    /// Точки внешнего контура.
    pub fn outline_of(&self, building: usize) -> Range<usize> {
        self.points_of_ring(self.first_ring[building] as usize)
    }

    pub fn point(&self, index: usize) -> [f64; 2] {
        [f64::from(self.point_x[index]), f64::from(self.point_y[index])]
    }

    /// По первой точке контура дома узнаются ручные правки.
    pub fn first_point_of(&self, building: usize) -> [f64; 2] {
        self.point(self.ring[self.first_ring[building] as usize] as usize)
    }

    /// Дома плитки, за краем города пусто.
    pub fn in_tile(&self, tile: Option<usize>) -> Range<usize> {
        tile.and_then(|tile| self.tiles.get(tile)).map_or(0..0, |range| range.start as usize..range.end as usize)
    }

    /// Отдаёт лишнее место в длинных колонках.
    pub(super) fn tighten(&mut self) {
        for column in [&mut self.point_x, &mut self.point_y] {
            column.shrink_to_fit();
        }
        for column in [&mut self.first_ring, &mut self.ring] {
            column.shrink_to_fit();
        }
        self.street.shrink_to_fit();
        self.house_number.shrink_to_fit();
        self.seed.shrink_to_fit();
        self.arches.values_mut().for_each(Vec::shrink_to_fit);
    }

    pub(super) fn read(pack: &Pack<'_>) -> Self {
        let mut buildings = Self {
            count: pack.header.buildings,
            packed_count: pack.header.buildings,
            height_quarters: pack.column("b_h"),
            base_height_quarters: pack.column("b_mh"),
            style: pack.column("b_st"),
            wall_color: pack.column("b_bc"),
            roof_color: pack.column("b_rc"),
            roof_shape: pack.column("b_rs"),
            roof_height_quarters: pack.column("b_rh"),
            flags: pack.column("b_fl"),
            no_shops: vec![false; pack.header.buildings],
            ..Self::default()
        };
        buildings.read_outlines(pack);
        buildings.vary_old_house_heights();
        buildings
    }

    /// Первая точка дома отсчитана от предыдущего дома, остальные от соседней точки.
    fn read_outlines(&mut self, pack: &Pack<'_>) {
        let mut origins = pack.stream("b_xy0");
        let mut sizes = pack.stream("b_n");
        let mut steps = pack.stream("b_d");
        let (mut x, mut y) = (0, 0);
        for _ in 0..self.count {
            self.first_ring.push(self.ring.len() as u32);
            x += origins.signed();
            y += origins.signed();
            for ring in 0..=sizes.size() {
                let (mut point_x, mut point_y) = (x, y);
                self.ring.push(self.point_x.len() as u32);
                for point in 0..sizes.size() {
                    if ring > 0 || point > 0 {
                        point_x += steps.signed();
                        point_y += steps.signed();
                    }
                    self.point_x.push((point_x as f64 / 5.0) as f32);
                    self.point_y.push((point_y as f64 / 5.0) as f32);
                }
            }
        }
        self.first_ring.push(self.ring.len() as u32);
        self.ring.push(self.point_x.len() as u32);
    }

    /// Разные высоты у старых домов, которым в данных досталась одна и та же.
    fn vary_old_house_heights(&mut self) {
        for building in 0..self.count {
            let height = &mut self.height_quarters[building];
            if self.style[building] == 0 && self.flags[building] & 1 == 0 && [52, 59, 67, 75, 83, 91, 98, 114].contains(height) {
                *height += (hash01(building as f64, 9.0) * 6.0) as u16;
            }
        }
    }

    pub(super) fn read_tiles(&mut self, pack: &Pack<'_>) {
        let mut stream = pack.stream("b_tile");
        self.tiles = vec![0..0; TILE_COUNT];
        let (mut tile, mut start) = (0, 0);
        for _ in 0..stream.count / 2 {
            tile += stream.size();
            let count = stream.size() as u32;
            self.tiles[tile] = start..start + count;
            start += count;
        }
    }

    pub(super) fn read_arches(&mut self, pack: &Pack<'_>) {
        let mut stream = pack.stream("b_arch");
        let mut building = 0;
        for _ in 0..pack.header.arches {
            building += stream.size();
            let edge = stream.size();
            let offset = stream.unsigned() as f64 / 5.0;
            self.arches.entry(building).or_default().push(Arch { edge, offset, is_narrow: stream.unsigned() != 0 });
        }
    }

    pub(super) fn read_names(&mut self, pack: &Pack<'_>) {
        let mut stream = pack.stream("b_bname");
        let mut building = 0;
        for _ in 0..pack.header.building_names {
            building += stream.size();
            self.name.insert(building, stream.size());
        }
    }

    pub(super) fn read_addresses(&mut self, pack: &Pack<'_>) {
        let mut stream = pack.stream("b_street");
        let (mut street, mut address) = (0, 0);
        for _ in 0..self.count {
            street += stream.signed();
            self.street.push(street as u16);
            self.house_number.push((street != 0).then_some(address));
            address += u32::from(street != 0);
        }
    }
}

/// Проезд во двор.
#[derive(Clone, Debug)]
pub struct Passage {
    pub width: f64,
    /// Точки подряд: x, y, x, y.
    pub path: Vec<f64>,
    /// Арки на обоих концах.
    pub arches: [Option<ArchSpot>; 2],
}

/// Арка на карте: дом, направление стены, место.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArchSpot {
    pub building: usize,
    pub wall: [f64; 2],
    pub at: [f64; 2],
}

pub(super) fn read_passages(pack: &Pack<'_>) -> Vec<Passage> {
    let mut stream = pack.stream("b_pas");
    let mut pen = Pen::default();
    let read = |_| {
        let width = if stream.unsigned() != 0 { 2.4 } else { 3.6 };
        let size = stream.size();
        let path = (0..size).flat_map(|_| pen.step(&mut stream).map(|v| v / 5.0)).collect();
        Passage { width, path, arches: [None, None] }
    };
    (0..pack.header.passages).map(read).collect()
}
