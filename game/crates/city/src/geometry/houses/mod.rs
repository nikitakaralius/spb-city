//! Дома: вид, цвета, стены, навесы и крыши.

mod balconies;
mod canopy;
mod colors;
mod cover;
mod fronts;
mod outbuildings;
mod outline;
mod roofs;
mod shapes;

pub use balconies::{BalconyColumn, balcony_columns, is_balcony_bay};
pub use canopy::{Canopy, CanopyKind, add_canopy_supports, describe_canopy};
pub use colors::variant_palette;
pub use cover::{EdgeSpan, NeighbourCover, is_edge_covered, split_edge_by_cover};
pub use fronts::{
    BayWindow, CORNER_TURRET_MARGIN, CORNER_TURRET_RADIUS, Entrance, Front, bay_windows, corner_turret_center, entrance_spots, has_portico,
    is_rare_facade, is_street_facade, main_facade_edge, shopfront, street_front, turret_corner,
};
pub use outbuildings::{NeighbourHouses, entrance_edges, outbuilding_variant};
pub use outline::{OrientedSize, OutlineMetrics, oriented_size, outline_metrics};
pub use roofs::{DomeShape, Dormer, RoofItem, RoofParts, RoofPlan, add_dome, add_roof, add_roof_caps};
pub use shapes::{Boxed, add_box, add_soffit};

use std::collections::HashMap;

use shared::city::{Arch, Buildings, City, hash01};
use shared::geometry::Rgb;
use shared::js::{imul, round};

use crate::tiles::{CityPlan, bounds_of, is_sleeping_district};
use outline::is_inside_ring;

/// Контур: точки по порядку, последняя соединена с первой.
pub type Ring = Vec<[f64; 2]>;

/// Размер клетки, по которым ищутся соседи вплотную, и клетки для частей над землёй, в метрах.
const COVER_CELL: f64 = 40.0;
const TALL_CELL: f64 = 60.0;

/// Что известно о домах города заранее.
pub struct HouseIndex {
    facade_kinds: Vec<u8>,
    /// Дома от шести метров, стоящие на земле, по клеткам, которые они накрывают.
    covers: HashMap<[i32; 2], Vec<u32>>,
    /// Части домов, поднятые над землёй, по клетке первой точки.
    raised: HashMap<[i32; 2], Vec<u32>>,
    is_shopping_street: Vec<bool>,
}

fn cells_under([x0, y0, x1, y1]: [f64; 4], size: f64, margin: i32) -> impl Iterator<Item = [i32; 2]> {
    let cell = move |v: f64| (v / size).floor() as i32;
    let rows = cell(y0) - margin..=cell(y1) + margin;
    (cell(x0) - margin..=cell(x1) + margin).flat_map(move |column| rows.clone().map(move |row| [column, row]))
}

impl HouseIndex {
    pub fn new(city: &City) -> Self {
        let buildings = &city.buildings;
        let mut index = Self {
            facade_kinds: vec![],
            covers: HashMap::new(),
            raised: HashMap::new(),
            is_shopping_street: city.names.iter().map(|name| fronts::is_shopping_street(name)).collect(),
        };
        let houses = || (0..buildings.count).map(|number| House { city, index: &index, number });
        let is_cover = |number: usize| buildings.height_quarters[number] >= 24 && buildings.flags[number] & 2 == 0;
        let (mut covers, mut raised) = (HashMap::<_, Vec<u32>>::new(), HashMap::<_, Vec<u32>>::new());
        for house in houses() {
            let number = house.number;
            let base = buildings.base_height_quarters[number];
            if base < 9 && is_cover(number) {
                for cell in cells_under(house.bounds(), COVER_CELL, 0) {
                    covers.entry(cell).or_default().push(number as u32);
                }
            }
            if base > 9 {
                let cell = house.first_point().map(|v| (v / TALL_CELL).floor() as i32);
                raised.entry(cell).or_default().push(number as u32);
            }
        }
        index.facade_kinds = houses().map(|house| house.find_facade_kind()).collect();
        Self { covers, raised, ..index }
    }
}

/// Один дом города.
#[derive(Clone, Copy)]
pub struct House<'a> {
    city: &'a City,
    index: &'a HouseIndex,
    pub number: usize,
}

impl CityPlan {
    pub fn house(&self, number: usize) -> House<'_> {
        House { city: &self.city, index: &self.houses, number }
    }
}

impl<'a> House<'a> {
    fn buildings(&self) -> &'a Buildings {
        &self.city.buildings
    }

    /// Зерно дома, по нему выбирается всё случайное.
    pub fn seed(&self) -> i32 {
        let own = self.buildings().seed[self.number];
        if own != 0 {
            return own;
        }
        let [x, y] = self.first_point().map(|v| round(v * 4.0));
        (imul(x, 73856093.0) ^ imul(y, 19349663.0)) | 1
    }

    /// Случайное число дома от 0 до 1, своё у каждой соли.
    pub fn roll(&self, salt: f64) -> f64 {
        hash01(f64::from(self.seed()), salt)
    }

    /// Случайное число, одинаковое у домов одного района.
    pub fn district_roll(&self, salt: f64) -> f64 {
        let [x, y] = self.first_point().map(|v| (v / 420.0).floor());
        hash01(x + salt * 77.0, y)
    }

    pub fn first_point(&self) -> [f64; 2] {
        self.buildings().first_point_of(self.number)
    }

    /// Внешний контур, за ним дворы.
    pub fn rings(&self) -> Vec<Ring> {
        let buildings = self.buildings();
        let points_of = |ring| buildings.points_of_ring(ring).map(|point| buildings.point(point)).collect();
        buildings.rings_of(self.number).map(points_of).collect()
    }

    pub fn outline(&self) -> Ring {
        let buildings = self.buildings();
        buildings.outline_of(self.number).map(|point| buildings.point(point)).collect()
    }

    fn bounds(&self) -> [f64; 4] {
        let buildings = self.buildings();
        bounds_of(buildings.outline_of(self.number).map(|point| buildings.point(point)))
    }

    pub fn style(&self) -> u8 {
        self.buildings().style[self.number]
    }

    /// Новый дом под старину и прочее, чему старые украшения не положены.
    pub fn is_new_build(&self) -> bool {
        self.buildings().flags[self.number] & 1 != 0
    }

    /// Верх стен над землёй.
    pub fn top(&self) -> f64 {
        f64::from(self.buildings().height_quarters[self.number]) / 4.0
    }

    pub fn base(&self) -> f64 {
        f64::from(self.buildings().base_height_quarters[self.number]) / 4.0
    }

    pub fn roof_shape(&self) -> u8 {
        self.buildings().roof_shape[self.number]
    }

    pub fn roof_rise(&self) -> f64 {
        f64::from(self.buildings().roof_height_quarters[self.number]) / 4.0
    }

    /// Цвет стен из карты.
    pub fn tagged_wall_color(&self) -> Option<Rgb> {
        self.palette_color(self.buildings().wall_color[self.number])
    }

    pub fn tagged_roof_color(&self) -> Option<Rgb> {
        self.palette_color(self.buildings().roof_color[self.number])
    }

    fn palette_color(&self, index: u16) -> Option<Rgb> {
        usize::from(index).checked_sub(1).map(|index| self.city.palette[index])
    }

    pub fn arches(&self) -> &'a [Arch] {
        self.buildings().arches.get(&self.number).map_or(&[], |arches| arches)
    }

    /// Вид фасада высотного дома, 0: фасад обычный.
    pub fn facade_kind(&self) -> u8 {
        self.index.facade_kinds[self.number]
    }

    fn find_facade_kind(&self) -> u8 {
        let style = self.style();
        if !matches!(style, 2 | 3 | 8) || self.top() - self.base() < 6.0 {
            return 0;
        }
        let floor_height = match style {
            2 => 2.8,
            3 => 3.0,
            _ => 3.1,
        };
        let floors = round((self.top() - 0.8) / floor_height);
        match style {
            3 if floors > 2.0 => 7,
            8 if floors >= 8.0 => 6,
            8 if floors >= 4.0 => 2,
            2 if floors > 16.0 => 7,
            2 if floors > 6.0 => {
                let roll = self.district_roll(1.0);
                let is_long_slab = floors < 11.0 && oriented_size(&self.outline()).length > 58.0;
                match is_long_slab {
                    true if roll < 0.6 => 3,
                    false if roll < 0.4 => 4,
                    _ => 5,
                }
            }
            2 if floors > 2.0 => 1,
            _ => 0,
        }
    }

    /// Серия дома, по ней выбираются цвет и узор фасада.
    pub fn series(&self) -> u8 {
        let own = self.roll(12.0);
        let roll = if own < 0.2 { own * 5.0 } else { self.district_roll(3.0) };
        let [x, y] = self.first_point();
        let limits = if is_sleeping_district(x, y) {
            [0.24, 0.5, 0.72, if y > 0.0 { 0.94 } else { 0.84 }]
        } else {
            [0.72, 0.84, 0.93, f64::INFINITY]
        };
        limits.iter().filter(|&&limit| roll >= limit).count() as u8
    }

    /// Серия и случайное число дома одним числом для материала стены.
    pub fn encoded_series(&self) -> f64 {
        (f64::from(self.series()) * 51.0 + (self.roll(1.0) * 50.9).floor()) / 255.0 + 0.0001
    }

    /// Части домов, которые стоят на этой крыше или вровень с ней.
    pub fn raised_neighbours(&self) -> Vec<House<'a>> {
        let buildings = self.buildings();
        let top = i32::from(buildings.height_quarters[self.number]);
        cells_under(self.bounds(), TALL_CELL, 1)
            .filter_map(|cell| self.index.raised.get(&cell))
            .flatten()
            .map(|&other| House { number: other as usize, ..*self })
            .filter(|other| {
                let base = i32::from(buildings.base_height_quarters[other.number]);
                other.number != self.number && (base - top).abs() <= 6
            })
            .collect()
    }

    fn contains(&self, x: f64, y: f64) -> bool {
        let buildings = self.buildings();
        let rings = buildings.rings_of(self.number).map(|ring| buildings.points_of_ring(ring));
        rings.fold(false, |is_inside, ring| is_inside ^ is_inside_ring(ring.len(), |i| buildings.point(ring.start + i), x, y))
    }
}

impl CityPlan {
    /// Закрывает ли точку другой дом плитки. `height`: он должен быть выше, `max_base`: его низ не выше.
    pub fn is_inside_neighbour(&self, tile: usize, own: usize, [x, y]: [f64; 2], height: f64, max_base: f64) -> bool {
        self.buildings_in(tile).filter(|&number| number != own).any(|number| {
            let other = self.house(number);
            let [px, py] = other.first_point();
            let is_near = (px - x).abs() <= 260.0 && (py - y).abs() <= 260.0;
            other.base() <= max_base && other.top() >= height + 0.5 && is_near && other.contains(x, y)
        })
    }
}
