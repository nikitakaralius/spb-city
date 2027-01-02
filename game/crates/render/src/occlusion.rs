use indexmap::IndexMap;
use shared::city::{CITY_MIN_X, CITY_MIN_Y, City, TILE_COLUMNS, TILE_ROWS, TILE_SIZE};
use shared::js;
use shared::math::length2;
use std::collections::HashMap;
use std::f64::consts::PI;
use std::ops::Range;
use std::sync::Arc;

const BINS: usize = 2880;
const BINS_PER_RADIAN: f64 = BINS as f64 / (PI * 2.);
/// Для каждого кольца свой горизонт: стены ближе его границы.
const RINGS: [f64; 4] = [45., 110., 220., 420.];
const FAR_RADIUS: f64 = 420.;
const NEAR_RADIUS: f64 = 70.;
const PASSAGE_CELL: f64 = 60.;
const CACHED_TILES: usize = 60;
const NOWHERE: f64 = 1e9;

/// Наклон линии крыш в каждую сторону света, по кольцу на массив.
type Horizon = [Vec<f32>; 4];

/// Дом, который точно закрывает вид: стоит на земле, без арок и проездов.
#[derive(Clone, Debug)]
struct Occluder {
    min: [f64; 2],
    max: [f64; 2],
    top: f64,
    outline: Range<usize>,
}

/// Отсекает скрытое за домами: строит линию крыш вокруг глаза и сравнивает с ней коробки.
#[derive(Debug, Default)]
pub struct HorizonOcclusion {
    city: Option<Arc<City>>,
    /// точки проездов во дворы по клеткам
    passages: HashMap<(i32, i32), Vec<[f64; 2]>>,
    occluders: IndexMap<usize, Vec<Occluder>>,
    directions: Vec<[f64; 2]>,
    far: Horizon,
    near: Horizon,
    far_eye: [f64; 3],
    near_eye: [f64; 3],
    eye: [f64; 3],
    is_active: bool,
    /// ничего не прятать
    pub is_off: bool,
}

fn empty_horizon() -> Horizon {
    std::array::from_fn(|_| vec![0.; BINS])
}

fn cell_of(v: f64) -> i32 {
    (v / PASSAGE_CELL).floor() as i32
}

fn slot_of(bin: i64) -> usize {
    bin.rem_euclid(BINS as i64) as usize
}

fn collect_passages(city: &City) -> HashMap<(i32, i32), Vec<[f64; 2]>> {
    let mut cells: HashMap<_, Vec<_>> = HashMap::new();
    for passage in &city.passages {
        let points: Vec<[f64; 2]> = passage.path.as_chunks().0.to_vec();
        for pair in points.windows(2) {
            let [[x, y], [next_x, next_y]] = [pair[0], pair[1]];
            let steps = js::max((length2(next_x - x, next_y - y) / 6.).ceil(), 1.);
            for step in 0..=steps as usize {
                let [x, y] = [x + ((next_x - x) * step as f64) / steps, y + ((next_y - y) * step as f64) / steps];
                cells.entry((cell_of(x), cell_of(y))).or_default().push([x, y]);
            }
        }
    }
    cells
}

/// Поднимает линию крыш по одной стене. Точки отсчитаны от глаза.
fn raise(horizon: &mut Horizon, directions: &[[f64; 2]], [start_x, start_y]: [f64; 2], [end_x, end_y]: [f64; 2], height: f64) {
    let cross = start_x * end_y - start_y * end_x;
    if cross.abs() < 0.001 {
        return;
    }
    let mut start = js::atan2(start_y, start_x) * BINS_PER_RADIAN;
    let mut end = js::atan2(end_y, end_x) * BINS_PER_RADIAN;
    if cross < 0. {
        std::mem::swap(&mut start, &mut end);
    }
    if end < start {
        end += BINS as f64;
    }
    let (first, last) = ((start - 0.5).ceil() as i64, (end - 0.5).floor() as i64);
    if last < first || last - first > BINS as i64 / 2 {
        return;
    }
    let (dx, dy) = (end_y - start_y, start_x - end_x);
    let offset = start_x * dx + start_y * dy;
    for bin in first..=last {
        let slot = slot_of(bin);
        let distance = offset / (directions[slot][0] * dx + directions[slot][1] * dy);
        if distance.is_nan() || distance <= 0.05 {
            continue;
        }
        let slope = height / distance;
        for ring in (0..4).rev().take_while(|&ring| distance < RINGS[ring]) {
            let known = &mut horizon[ring][slot];
            if slope > f64::from(*known) {
                *known = slope as f32;
            }
        }
    }
}

impl HorizonOcclusion {
    /// None: домов нет, прятать нечему.
    pub fn new(city: Option<Arc<City>>) -> Self {
        let angle = |bin: usize| (bin as f64 + 0.5) / BINS_PER_RADIAN;
        Self {
            passages: city.as_deref().map(collect_passages).unwrap_or_default(),
            city,
            occluders: IndexMap::new(),
            directions: (0..BINS).map(|bin| [js::cos(angle(bin)), js::sin(angle(bin))]).collect(),
            far: empty_horizon(),
            near: empty_horizon(),
            far_eye: [NOWHERE, 0., 0.],
            near_eye: [NOWHERE, 0., 0.],
            eye: [0.; 3],
            is_active: false,
            is_off: false,
        }
    }

    /// Дальняя и ближняя линии крыш по кольцам.
    pub fn horizons(&self) -> [&[Vec<f32>; 4]; 2] {
        [&self.far, &self.near]
    }

    fn has_passage(&self, min: [f64; 2], max: [f64; 2]) -> bool {
        let [low, high] = [min.map(|v| v - 3.), max.map(|v| v + 3.)];
        let inside = |&[x, y]: &[f64; 2]| x > low[0] && x < high[0] && y > low[1] && y < high[1];
        (cell_of(low[0])..=cell_of(high[0]))
            .flat_map(|x| (cell_of(low[1])..=cell_of(high[1])).map(move |y| (x, y)))
            .any(|cell| self.passages.get(&cell).is_some_and(|points| points.iter().any(inside)))
    }

    fn find_occluders(&self, city: &City, tile: usize) -> Vec<Occluder> {
        let buildings = &city.buildings;
        let is_plain = |&building: &usize| {
            let (base, top) = (buildings.base_height_quarters[building], buildings.height_quarters[building]);
            base <= 1
                && i32::from(top) - i32::from(base) >= 20
                && buildings.flags[building] & 2 == 0
                && !buildings.arches.contains_key(&building)
        };
        let measure = |building: usize| {
            let outline = buildings.outline_of(building);
            let (mut min, mut max) = ([1e9; 2], [-1e9; 2]);
            for point in outline.clone().map(|index| buildings.point(index)) {
                for axis in 0..2 {
                    min[axis] = js::min(min[axis], point[axis]);
                    max[axis] = js::max(max[axis], point[axis]);
                }
            }
            Occluder { min, max, top: f64::from(buildings.height_quarters[building]) / 4. - 0.3, outline }
        };
        buildings.in_tile(Some(tile)).filter(is_plain).map(measure).filter(|house| !self.has_passage(house.min, house.max)).collect()
    }

    fn rebuild(&mut self, mut horizon: Horizon, from: f64, to: f64) -> Horizon {
        let Some(city) = self.city.clone() else { return horizon };
        horizon.iter_mut().for_each(|ring| ring.fill(-9.));
        let [eye_x, eye_y, eye_z] = self.eye;
        let tiles = |eye: f64, min: f64, count: usize| {
            let (first, last) = (((eye - to - min) / TILE_SIZE).floor(), ((eye + to - min) / TILE_SIZE).floor());
            js::max(first, 0.) as i64..=js::min(last, count as f64 - 1.) as i64
        };
        for row in tiles(eye_y, CITY_MIN_Y, TILE_ROWS) {
            for column in tiles(eye_x, CITY_MIN_X, TILE_COLUMNS) {
                let tile = row as usize * TILE_COLUMNS + column as usize;
                if !self.occluders.contains_key(&tile) {
                    let found = self.find_occluders(&city, tile);
                    self.occluders.insert(tile, found);
                    if self.occluders.len() > CACHED_TILES {
                        self.occluders.shift_remove_index(0);
                    }
                }
                for house in &self.occluders[&tile] {
                    let dx = js::max(js::max(house.min[0] - eye_x, eye_x - house.max[0]), 0.);
                    let dy = js::max(js::max(house.min[1] - eye_y, eye_y - house.max[1]), 0.);
                    let squared = dx * dx + dy * dy;
                    if squared >= to * to || squared < from * from {
                        continue;
                    }
                    let point = |index: usize| {
                        let [x, y] = city.buildings.point(index);
                        [x - eye_x, y - eye_y]
                    };
                    let mut previous = point(house.outline.end - 1);
                    for next in house.outline.clone().map(point) {
                        raise(&mut horizon, &self.directions, previous, next, house.top - eye_z);
                        previous = next;
                    }
                }
            }
        }
        horizon
    }

    /// Ставит глаз: координаты карты и высота. Высоко над крышами ничего не прячем.
    pub fn set_eye(&mut self, eye: [f64; 3], is_enabled: bool) {
        self.is_active = is_enabled && eye[2] < 45. && self.city.is_some();
        if !self.is_active {
            return;
        }
        self.eye = eye;
        let drift = |from: [f64; 3]| [0, 1, 2].map(|axis: usize| (eye[axis] - from[axis]).abs());
        let [x, y, z] = drift(self.far_eye);
        if x + y + z * 3. > 2. {
            self.far_eye = eye;
            let far = std::mem::take(&mut self.far);
            self.far = self.rebuild(far, NEAR_RADIUS - 3., FAR_RADIUS);
            self.near_eye[0] = NOWHERE;
        }
        let [x, y, z] = drift(self.near_eye);
        if x + y + z > 0.02 {
            self.near_eye = eye;
            let near = std::mem::take(&mut self.near);
            self.near = self.rebuild(near, 0., NEAR_RADIUS);
        }
    }

    /// Вся ли коробка за домами. Координаты карты: y на север.
    pub fn is_box_hidden(&self, [min_x, min_y]: [f64; 2], [max_x, max_y]: [f64; 2], top: f64) -> bool {
        if !self.is_active {
            return false;
        }
        let [eye_x, eye_y, eye_z] = self.eye;
        let dx = js::max(js::max(min_x - eye_x, eye_x - max_x), 0.);
        let dy = js::max(js::max(min_y - eye_y, eye_y - max_y), 0.);
        let distance = length2(dx, dy);
        let Some(ring) = RINGS.iter().rposition(|&reach| reach <= distance) else { return false };
        let center = js::atan2((min_y + max_y) / 2. - eye_y, (min_x + max_x) / 2. - eye_x);
        let (mut low, mut high) = (1e9, -1e9);
        for [x, y] in [[min_x, min_y], [min_x, max_y], [max_x, min_y], [max_x, max_y]] {
            let mut angle = js::atan2(y - eye_y, x - eye_x) - center;
            angle -= js::round(angle / (PI * 2.)) * PI * 2.;
            low = js::min(low, angle);
            high = js::max(high, angle);
        }
        let reach = if top > eye_z {
            distance
        } else {
            length2(js::max((min_x - eye_x).abs(), (max_x - eye_x).abs()), js::max((min_y - eye_y).abs(), (max_y - eye_y).abs()))
        };
        let slope = (top - eye_z) / reach;
        let first = ((center + low) * BINS_PER_RADIAN).floor() as i64 - 1;
        let last = ((center + high) * BINS_PER_RADIAN).ceil() as i64 + 1;
        (first..=last).map(slot_of).all(|slot| f64::from(self.far[ring][slot]) > slope || f64::from(self.near[ring][slot]) > slope)
    }
}
