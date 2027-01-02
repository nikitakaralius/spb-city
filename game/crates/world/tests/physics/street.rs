//! Улица из проверок старой игры: стены, дорога, канал с парапетом, ветер, машины и прохожие.

use std::cell::RefCell;
use std::rc::Rc;

use render::water::Sea;
use serde_json::{Value, json};
use shared::city::{Buildings, Road};
use shared::geometry::PropMesh;
use shared::js;
use shared::motion::PlayerMode;
use shared::random::{Random, SeededRandom};
use world::physics::ground::{ParkedCar, ParkedCars, WallSegment};
use world::physics::loose::{EmbankmentWall, MovingTram, Passerby, PlayerBody, PropTile, ShapeBuilder, Spot, SpotKind, Street, StreetCar};
use world::weather::Gust;

pub const FRAME: f64 = 1.0 / 60.0;
const ORIGIN: f64 = -250.0;
/// Сколько раз старая игра садилась рисовать атлас ткани, прежде чем он был готов.
const ATLAS_PARTS: u32 = 8;

/// Общий случай улицы. Старая игра тратила по четыре случайных числа на имя каждой сетки и по восемь на картинку,
/// и записанное поведение это помнит.
#[derive(Clone)]
pub struct StreetRandom(Rc<RefCell<SeededRandom>>);

const GEOMETRY_DRAWS: usize = 4;
const TEXTURE_DRAWS: usize = 8;

impl Random for StreetRandom {
    fn unit(&mut self) -> f64 {
        self.0.borrow_mut().unit()
    }
}

impl StreetRandom {
    /// Улица начинается с двух готовых сеток: катера и машины.
    pub fn new() -> Self {
        let mut random = Self(Rc::new(RefCell::new(SeededRandom::new(7))));
        random.name_meshes(2, 0);
        random
    }

    pub fn name_meshes(&mut self, geometries: usize, textures: usize) {
        for _ in 0..geometries * GEOMETRY_DRAWS + textures * TEXTURE_DRAWS {
            self.unit();
        }
    }
}

/// Строит модель из полосок вместо коробок и цилиндров: так делали проверки старой игры.
#[derive(Default)]
struct StripShape(PropMesh);

impl StripShape {
    fn strip(&mut self, rings: &[Vec<[f64; 3]>], color: [f64; 4]) {
        let Self(mesh) = self;
        let rows: Vec<Vec<u32>> =
            rings.iter().map(|ring| ring.iter().map(|&point| mesh.add_vertex(point, [0.0, 1.0, 0.0], color)).collect()).collect();
        for pair in rows.windows(2) {
            for i in 1..pair[1].len() {
                mesh.indices.extend([pair[0][i - 1], pair[0][i], pair[1][i]]);
            }
        }
    }
}

impl ShapeBuilder for StripShape {
    fn mesh(&mut self) -> &mut PropMesh {
        &mut self.0
    }

    fn block(&mut self, [x, y, z]: [f64; 3], [width, height, depth]: [f64; 3], color: [f64; 4]) {
        let ring = |level: f64| vec![[x - width / 2.0, level, z - depth / 2.0], [x + width / 2.0, level, z + depth / 2.0]];
        self.strip(&[ring(y), ring(y + height)], color);
    }

    fn cylinder(&mut self, [x, y, z]: [f64; 3], profile: &[[f64; 2]], color: [f64; 4], _segments: u32, _scale: [f64; 2]) {
        let rings: Vec<_> =
            profile.iter().map(|&[radius, height]| vec![[x - radius, y + height, z], [x + radius, y + height, z]]).collect();
        self.strip(&rings, color);
    }

    fn loft(&mut self, rings: &[Vec<[f64; 3]>], color: [f64; 4]) {
        self.strip(rings, color);
    }
}

pub fn strips(shape: &mut dyn FnMut(&mut dyn ShapeBuilder)) -> PropMesh {
    let mut strips = StripShape::default();
    shape(&mut strips);
    strips.0
}

/// Первые двенадцать знаков md5 всех чисел подряд.
pub fn digest(bytes: &[u8]) -> String {
    format!("{:x}", md5::compute(bytes))[..12].to_owned()
}

pub fn bytes_of(numbers: impl IntoIterator<Item = f32>) -> Vec<u8> {
    numbers.into_iter().flat_map(f32::to_le_bytes).collect()
}

pub fn index_digest(indices: &[u16]) -> String {
    digest(&indices.iter().flat_map(|index| index.to_le_bytes()).collect::<Vec<_>>())
}

pub struct TestStreet {
    pub frame: u32,
    pub mode: PlayerMode,
    pub is_rich: bool,
    pub water: f64,
    pub winter: f64,
    pub wetness: f64,
    /// На восток, на север и порывы.
    pub wind: [f64; 3],
    pub player: PlayerBody,
    pub drag: f64,
    pub cars: Vec<StreetCar>,
    pub standing_cars: Vec<StreetCar>,
    pub passersby: Vec<Passerby>,
    pub trams: Vec<MovingTram>,
    pub driven: Option<StreetCar>,
    pub tile: PropTile,
    pub city: TestCity,
}

/// То, что на улице не меняется, и ветер этого кадра.
pub struct TestCity {
    sea: Sea,
    buildings: Buildings,
    roads: Vec<Road>,
    walls: Vec<WallSegment>,
    parapets: Vec<EmbankmentWall>,
    time: f64,
    wind: [f64; 3],
}

impl TestCity {
    fn new() -> Self {
        let wall = |[x0, y0, x1, y1]: [f64; 4]| WallSegment { from: [x0, y0], to: [x1, y1], top: 99.0, bottom: -99.0, is_fence: false };
        let walls = [
            [40.0, -20.0, 90.0, -20.0],
            [90.0, -20.0, 90.0, -62.0],
            [52.0, -30.0, 52.0, -36.0],
            [70.0, -50.0, 84.0, -50.0],
            [70.0, -61.0, 84.0, -61.0],
            [40.0, -75.0, 90.0, -75.0],
        ];
        let mut tiles = vec![0..0; 200];
        tiles[0] = 0..2;
        Self {
            sea: Sea::default(),
            buildings: Buildings {
                count: 2,
                packed_count: 2,
                height_quarters: vec![60, 60],
                base_height_quarters: vec![0, 0],
                flags: vec![0, 0],
                point_x: vec![70.0, 84.0, 84.0, 70.0, 70.0, 84.0, 84.0, 70.0],
                point_y: vec![-50.0, -50.0, -47.0, -47.0, -61.0, -61.0, -64.0, -64.0],
                first_ring: vec![0, 1, 2],
                ring: vec![0, 4, 8],
                tiles,
                ..Buildings::default()
            },
            roads: vec![Road { class: 1, width: 8.0, points: vec![30.0, -66.0, 100.0, -66.0], ..Road::default() }],
            walls: walls.map(wall).to_vec(),
            parapets: EmbankmentWall::unpack(&[])
                .into_iter()
                .chain([EmbankmentWall { from: [30.0, 9.0], to: [100.0, 9.0], thickness: 0.4, top: 0.9, outward: [0.0, 0.0] }])
                .collect(),
            time: 0.0,
            wind: [0.0; 3],
        }
    }
}

impl Street for TestCity {
    fn tile_of(&self, x: f64, y: f64) -> Option<usize> {
        let index = ((x - ORIGIN) / 500.0).floor() + ((y - ORIGIN) / 500.0).floor() * 10.0;
        (index >= 0.0).then_some(index as usize)
    }

    fn walls(&self, _tile: Option<usize>) -> &[WallSegment] {
        &self.walls
    }

    fn parapets(&self, tile: Option<usize>) -> &[EmbankmentWall] {
        if tile == Some(0) { &self.parapets } else { &[] }
    }

    fn buildings(&self) -> &Buildings {
        &self.buildings
    }

    fn is_inside_building(&self, _x: f64, _y: f64) -> bool {
        false
    }

    fn is_water(&self, _x: f64, y: f64) -> bool {
        y > 10.0 && y < 60.0
    }

    fn ground(&self, x: f64, y: f64, _level: f64) -> Option<f64> {
        (!self.is_water(x, y)).then_some(0.15)
    }

    fn deck(&self, _x: f64, _y: f64, _level: f64) -> Option<f64> {
        None
    }

    fn roads(&self) -> &[Road] {
        &self.roads
    }

    fn roads_at(&self, _x: f64, _y: f64) -> &[usize] {
        &[0]
    }

    fn wind(&self, x: f64, y: f64, _time: f64) -> Gust {
        let [east, north, gust] = self.wind;
        let x = east + js::sin(self.time + x * 0.1);
        let y = north + js::cos(self.time * 0.7 + y * 0.1);
        Gust { x, y, gust, speed: js::hypot(&[x, y]) }
    }

    fn wave(&self, x: f64, y: f64) -> f64 {
        self.sea.height(x, y)
    }

    fn flow(&self, x: f64, y: f64) -> [f64; 2] {
        self.sea.flow(x, y)
    }

    fn ice_cover(&self, x: f64, y: f64) -> f64 {
        self.sea.ice_cover(x, y)
    }
}

/// Место: номер вида, точка, поворот и случайное число.
pub fn spot(code: u8, x: f64, y: f64, yaw: f64, seed: f64) -> Spot {
    Spot { kind: SpotKind::from_code(code).expect("вид предмета"), at: [x, y], yaw, seed }
}

impl TestStreet {
    pub fn new(spots: Vec<Spot>, parked: &[[f64; 4]]) -> Self {
        let cars = parked.iter().map(|&[x, z, yaw, look]| ParkedCar { x, z, yaw, look }).collect();
        let origin = [ORIGIN; 2];
        Self {
            frame: 0,
            mode: PlayerMode::Walk,
            is_rich: true,
            water: -1.6,
            winter: 0.0,
            wetness: 0.0,
            wind: [2.0, 1.0, 0.4],
            player: PlayerBody { x: 60.0, y: -44.0, eyes: 1.87, yaw: 0.0, velocity: [0.0; 2], is_swimming: false },
            drag: 0.0,
            cars: Vec::new(),
            standing_cars: Vec::new(),
            passersby: Vec::new(),
            trams: Vec::new(),
            driven: None,
            tile: PropTile { index: 0, arrival: 0, origin, spots, parked: ParkedCars { origin, cars } },
            city: TestCity::new(),
        }
    }

    pub fn time(&self) -> f64 {
        f64::from(self.frame) * FRAME
    }

    pub fn next_frame(&mut self) {
        self.frame += 1;
    }

    /// Ветер этого кадра. Зовётся после всех правок улицы.
    pub fn blow(&mut self) {
        self.city.time = self.time();
        self.city.wind = self.wind;
    }
}

/// Рисует следующую часть атласа ткани.
pub fn atlas_painter(mut random: StreetRandom) -> impl FnMut() -> bool {
    let mut parts = 0;
    move || {
        parts += 1;
        if parts == ATLAS_PARTS {
            random.name_meshes(0, 1);
        }
        parts == ATLAS_PARTS
    }
}

/// Рисуемое состояние сетки.
pub struct Drawn<'a> {
    pub is_visible: bool,
    pub shadow: u32,
    pub indices: &'a [u16],
    pub shape: Vec<u8>,
    pub bones: Vec<u8>,
    pub origin: [f64; 2],
}

impl Drawn<'_> {
    pub fn to_json(&self) -> Value {
        json!({
            "range": { "start": 0, "count": self.indices.len() },
            "shown": self.is_visible,
            "shadow": self.shadow,
            "indices": index_digest(self.indices),
            "shape": digest(&self.shape),
            "bones": digest(&self.bones),
            "origin": [self.origin[0], 0, self.origin[1]],
        })
    }
}
