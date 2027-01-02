use std::collections::HashMap;
use std::sync::LazyLock;

use city::tiles::{BuildingTile, Instance, StreetModel, StreetTile};
use render::scene::Scene;
use shared::city::{CITY_MIN_X, CITY_MIN_Y, TILE_COLUMNS, TILE_ROWS, TILE_SIZE};
use shared::driving::posts::PostKind;
use shared::js::{atan2, cos, max, sin};
use shared::math::length2;
use std::f64::consts::PI;
use world::physics::contacts::{CarOwner, Contacts, Hit};
use world::physics::ground::ParkedCars;
use world::physics::standing::ParkedSpot;
use world::town::{BuiltTile, TileGuest, TownTile};
use world::traffic::drawing::ParkedTile;

use crate::car::street::ParkedPlace;

const SOLID_MODELS: [StreetModel; 12] = [
    StreetModel::Post(PostKind::TrafficLight),
    StreetModel::Post(PostKind::CrossingSign),
    StreetModel::BusStop,
    StreetModel::MetroPavilion,
    StreetModel::Statue,
    StreetModel::Bust,
    StreetModel::Bench,
    StreetModel::MetroStairs,
    StreetModel::Playground,
    StreetModel::Swing,
    StreetModel::Porch,
    StreetModel::MetroDoors,
];

/// Клетка занятого места, метры, и сколько их в ряду.
/// Так далеко от плитки рисуется машина, которой на стоянке больше нет.
const GONE: f32 = 1e9;
const CELL: f64 = 0.2;
const CELLS: u32 = 2600;
/// Ниже этого парапет переезжают.
const LOWEST_PARAPET: f64 = 0.35;
const YOUNG_TREE: f64 = 3.1;
const GROWN_TRUNK: f64 = 0.42;
const HIGHWAY_LAMP: u8 = 3;

/// Прямоугольник модели на высоте бампера: x и z середины, полуширина, полудлина. Меряет `game/tools/prop-footprints.ts`.
static FOOTPRINTS: LazyLock<HashMap<String, [f64; 4]>> =
    LazyLock::new(|| serde_json::from_str(include_str!("footprints.json")).expect("footprints.json: модель и четыре числа"));

/// Число после пересылки плитки: координаты там округлены до f32.
fn sent(value: f64) -> f64 {
    f64::from(value as f32)
}

/// Коробка предмета в осях города.
#[derive(Clone, Copy, Debug)]
struct SolidBox {
    /// Где стоит сама модель: по ней решают, близко ли она.
    place: [f64; 2],
    middle: [f64; 2],
    heading: f64,
    half: [f64; 2],
}

/// Круглое: фонарь или дерево. Место от угла плитки.
#[derive(Clone, Copy, Debug)]
struct Pole {
    at: [f64; 2],
    radius: f64,
}

/// Дальняя плитка: набережная, фонари, деревья.
#[derive(Clone, Debug)]
struct FarTile {
    origin: [f64; 2],
    descents: Vec<SolidBox>,
    parapets: Vec<(SolidBox, [[f64; 2]; 2])>,
    lamps: Vec<Pole>,
    trees: Vec<Pole>,
}

/// Близкая плитка: предметы и стоянки.
#[derive(Clone, Debug)]
struct NearTile {
    origin: [f64; 2],
    cells: Vec<u32>,
    props: Vec<SolidBox>,
    /// Пусто: машину со стоянки убрали.
    parked: Vec<Option<[f64; 4]>>,
    /// Те же стоянки для отрисовки, по четыре числа на машину.
    drawn: Vec<f32>,
}

fn prop_box(origin: [f64; 2], item: &Instance, [x, z, half_width, half_length]: [f64; 4]) -> SolidBox {
    let [right, _, down, angle, wide, _, long, _] = item.packed().map(sent);
    let place = [origin[0] + right, origin[1] - down];
    let (c, s) = (cos(angle), sin(angle));
    let (off_x, off_z) = (x * wide, z * long);
    SolidBox {
        place,
        middle: [place[0] + off_x * c + off_z * s, place[1] + off_x * s - off_z * c],
        heading: PI / 2.0 - angle,
        half: [half_width * wide, max(0.02, half_length * long)],
    }
}

fn is_near(at: [f64; 2], to: [f64; 2], reach: f64) -> bool {
    (at[0] - to[0]).abs() < reach && (at[1] - to[1]).abs() < reach
}

fn parapet_box(parapet: &city::tiles::Parapet) -> Option<(SolidBox, [[f64; 2]; 2])> {
    let (from, to, normal) = (parapet.from.map(sent), parapet.to.map(sent), parapet.normal.map(sent));
    if sent(parapet.height) < LOWEST_PARAPET {
        return None;
    }
    let half_thickness = sent(parapet.thickness) / 2.0;
    let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
    let middle = [0, 1].map(|axis| (from[axis] + to[axis]) / 2.0 - normal[axis] * half_thickness);
    let half = [length2(dx, dy) / 2.0 + 0.12, half_thickness + 0.1];
    Some((SolidBox { place: middle, middle, heading: atan2(dx, dy), half }, [from, to]))
}

impl FarTile {
    fn new(tile: &BuildingTile) -> Self {
        let descent = |stairs: &city::tiles::WaterStairs| {
            let (place, [nx, ny]) = (stairs.at.map(sent), stairs.normal.map(sent));
            SolidBox { place, middle: [place[0] - nx * 2.1, place[1] - ny * 2.1], heading: atan2(-ny, nx), half: [2.4, 0.25] }
        };
        let lamps = tile.lamps.iter().filter(|lamp| (lamp.kind as u8) < HIGHWAY_LAMP);
        let trunk = |height: f64| if height < YOUNG_TREE { height * 0.3 } else { GROWN_TRUNK };
        Self {
            origin: tile.origin,
            descents: tile.water_stairs.iter().map(descent).collect(),
            parapets: tile.parapets.iter().filter_map(parapet_box).collect(),
            lamps: lamps.map(|lamp| Pole { at: [sent(lamp.at[0]), sent(lamp.at[2])], radius: 0.16 }).collect(),
            trees: tile.plants.iter().map(|tree| Pole { at: [sent(tree.x), sent(tree.z)], radius: trunk(sent(tree.height)) }).collect(),
        }
    }

    fn gather(&self, contacts: &mut Contacts, [x, y]: [f64; 2], range: f64, poles: bool) {
        if !poles {
            for stairs in self.descents.iter().filter(|stairs| is_near(stairs.place, [x, y], range + 5.0)) {
                contacts.add_box(stairs.middle, stairs.heading, stairs.half, Hit::Solid);
            }
            for (wall, [from, to]) in &self.parapets {
                let is_far = |axis: usize, at: f64| from[axis].min(to[axis]) > at + range || from[axis].max(to[axis]) < at - range;
                if !is_far(0, x) && !is_far(1, y) {
                    contacts.add_box(wall.middle, wall.heading, wall.half, Hit::Solid);
                }
            }
            return;
        }
        let local = [x - self.origin[0], self.origin[1] - y];
        for pole in self.lamps.iter().chain(&self.trees).filter(|pole| is_near(pole.at, local, range)) {
            contacts.add_round([self.origin[0] + pole.at[0], self.origin[1] - pole.at[1]], pole.radius);
        }
    }
}

impl NearTile {
    fn new(tile: &StreetTile) -> Self {
        let boxes = |model: StreetModel| {
            let footprint = FOOTPRINTS[model.name()];
            tile.models.get(model).iter().map(move |item| prop_box(tile.origin, item, footprint))
        };
        let parked = |car: &city::tiles::ParkedCar| Some([car.at[0], car.at[1], car.yaw, car.look].map(sent));
        Self {
            origin: tile.origin,
            cells: tile.solid_cells.clone().unwrap_or_default(),
            props: SOLID_MODELS.into_iter().flat_map(boxes).collect(),
            parked: tile.parked_cars.iter().map(parked).collect(),
            drawn: tile.parked_cars.iter().flat_map(|car| [car.at[0], car.at[1], car.yaw, car.look].map(|x| x as f32)).collect(),
        }
    }

    /// Клетки 20 на 20 см, занятые на высоте пешехода. Нечётные зимой не мешают.
    fn gather_cells(&self, contacts: &mut Contacts, [x, y]: [f64; 2], range: f64, is_winter: bool) {
        let (left, top) = (self.origin[0] - 10.0, self.origin[1] + 510.0);
        let last = f64::from(CELLS - 1);
        let (column_min, column_max) = (max(0.0, ((x - range - left) / CELL).floor()), ((x + range - left) / CELL).floor().min(last));
        let (row_min, row_max) = (max(0.0, ((top - y - range) / CELL).floor()), ((top - y + range) / CELL).floor().min(last));
        if column_max < column_min || row_max < row_min {
            return;
        }
        for row in row_min as u32..=row_max as u32 {
            let first = (row * CELLS + column_min as u32) * 2;
            let end = (row * CELLS + column_max as u32) * 2 + 1;
            let start = self.cells.partition_point(|&cell| cell < first);
            for &cell in self.cells[start..].iter().take_while(|&&cell| cell <= end) {
                if cell & 1 == 1 && is_winter {
                    continue;
                }
                let (column, row) = (f64::from((cell >> 1) % CELLS), f64::from((cell >> 1) / CELLS));
                contacts.add_post([left + (column + 0.5) * CELL, top - row * CELL - 0.1]);
            }
        }
    }

    fn gather_props(&self, contacts: &mut Contacts, [x, y]: [f64; 2], range: f64) {
        for prop in &self.props {
            if (prop.place[0] - x).abs() > range + 5.0 || (prop.place[1] - y).abs() > range + 5.0 {
                continue;
            }
            contacts.add_box(prop.middle, prop.heading, prop.half, Hit::Solid);
        }
    }

    fn gather_parked(&self, contacts: &mut Contacts, tile: usize, [x, y]: [f64; 2], range: f64) {
        let local = [x - self.origin[0], self.origin[1] - y];
        for (index, car) in self.parked.iter().enumerate() {
            let Some([right, down, turn, _]) = *car else { continue };
            if is_near([right, down], local, range + 2.0) {
                let owner = CarOwner::Parked(ParkedSpot { tile, index });
                contacts.add_box([self.origin[0] + right, self.origin[1] - down], PI - turn, [2.15, 0.9], Hit::Car(Some(owner)));
            }
        }
    }
}

/// Загруженные плитки города глазами машины. Кладут, когда плитка приехала, убирают вместе с ней.
#[derive(Clone, Debug, Default)]
pub struct CarTiles {
    far: HashMap<usize, FarTile>,
    near: HashMap<usize, NearTile>,
    hidden: Vec<ParkedSpot>,
}

impl CarTiles {
    pub fn add_buildings(&mut self, tile: &BuildingTile) {
        self.far.insert(tile.tile, FarTile::new(tile));
    }

    pub fn add_street(&mut self, tile: &StreetTile) {
        self.near.insert(tile.tile, NearTile::new(tile));
    }

    pub fn remove_buildings(&mut self, tile: usize) {
        self.far.remove(&tile);
    }

    pub fn remove_street(&mut self, tile: usize) {
        self.near.remove(&tile);
    }

    pub fn has_buildings(&self, tile: usize) -> bool {
        self.far.contains_key(&tile)
    }

    pub fn has_street(&self, tile: usize) -> bool {
        self.near.contains_key(&tile)
    }

    /// Приехали ли все плитки вокруг: дома ближе `far` метров, улицы ближе `near`.
    pub fn are_ready(&self, x: f64, y: f64, far: f64, near: f64) -> bool {
        let reach = (far / TILE_SIZE).ceil() as i64;
        let around = |at: f64, count: usize| {
            let cell = (at / TILE_SIZE).floor() as i64;
            (cell - reach).max(0)..(cell + reach + 1).min(count as i64)
        };
        let is_ready = |row: i64, column: i64| {
            let tile = row as usize * TILE_COLUMNS + column as usize;
            let (dx, dy) = (CITY_MIN_X + (column as f64 + 0.5) * TILE_SIZE - x, CITY_MIN_Y + (row as f64 + 0.5) * TILE_SIZE - y);
            (length2(dx, dy) >= far || self.has_buildings(tile)) && (max(dx.abs(), dy.abs()) >= near || self.has_street(tile))
        };
        around(y - CITY_MIN_Y, TILE_ROWS).all(|row| around(x - CITY_MIN_X, TILE_COLUMNS).all(|column| is_ready(row, column)))
    }

    pub fn parked_count(&self, tile: usize) -> usize {
        self.near.get(&tile).map_or(0, |tile| tile.parked.len())
    }

    /// Пусто, если плитки нет или машину уже убрали.
    pub fn parked(&self, spot: ParkedSpot) -> Option<ParkedPlace> {
        let tile = self.near.get(&spot.tile)?;
        Some(ParkedPlace::in_tile(tile.origin, (*tile.parked.get(spot.index)?)?))
    }

    pub fn hide_parked(&mut self, spot: ParkedSpot) {
        let Some(tile) = self.near.get_mut(&spot.tile) else { return };
        if tile.parked.get_mut(spot.index).and_then(Option::take).is_some() {
            tile.drawn[spot.index * 4] = GONE;
            self.hidden.push(spot);
        }
    }

    /// Какие машины уехали со стоянок с прошлого вопроса: пешеход о них больше не спотыкается.
    pub fn take_hidden(&mut self) -> Vec<ParkedSpot> {
        std::mem::take(&mut self.hidden)
    }

    /// Не пускает пешехода сквозь машины на стоянке плитки.
    pub fn push_from_parked(&self, tile: usize, previous: [f64; 2], to: [f64; 2]) -> [f64; 2] {
        self.near.get(&tile).map_or(to, |tile| ParkedCars::new(tile.origin, &tile.drawn).push(previous, to))
    }

    /// Стоянки для `VehicleScene::parked`: убранные машины уже не видны.
    pub fn drawn_parked(&self) -> impl Iterator<Item = ParkedTile<'_>> {
        self.near.values().map(|tile| ParkedTile { origin: tile.origin, cars: &tile.drawn })
    }

    pub(super) fn gather(&self, contacts: &mut Contacts, tile: usize, at: [f64; 2], range: f64, is_winter: bool) {
        let (far, near) = (self.far.get(&tile), self.near.get(&tile));
        if let Some(near) = near {
            near.gather_cells(contacts, at, range, is_winter);
            near.gather_props(contacts, at, range);
        }
        if let Some(far) = far {
            far.gather(contacts, at, range, false);
        }
        if let Some(near) = near {
            near.gather_parked(contacts, tile, at, range);
        }
        if let Some(far) = far {
            far.gather(contacts, at, range, true);
        }
    }
}

/// Город строит плитки, машина узнаёт о каждой сама.
impl TileGuest for CarTiles {
    fn greet(&mut self, built: &BuiltTile) {
        match built {
            BuiltTile::City(tile) => self.add_buildings(tile),
            BuiltTile::Street(tile) => self.add_street(tile),
            BuiltTile::Failed(_) => {}
        }
    }

    fn settle(&mut self, _: &mut Scene, _: &TownTile) {}

    fn leave(&mut self, tile: usize) {
        self.remove_buildings(tile);
    }

    fn leave_street(&mut self, tile: usize) {
        self.remove_street(tile);
    }
}
