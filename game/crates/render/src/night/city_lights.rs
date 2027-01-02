use shared::city::{City, Road, TILE_COUNT, hash01};
use shared::js;
use shared::math::length2;

/// Дома, у которых двор освещён: сталинские и новостройки.
const LIT_STYLES: [u8; 5] = [2, 3, 4, 5, 8];
const ROADS_AT_ONCE: usize = 1024;
const TILES_AT_ONCE: usize = 16;

/// Вид огня: цвет и размер выбирает шейдер.
pub(super) const WARM: f64 = 0.;
pub(super) const ORANGE: f64 = 1.;
pub(super) const PALE: f64 = 2.;
pub(super) const RED: f64 = 3.;
pub(super) const DECK: f64 = 4.;
pub(super) const RIB: f64 = 5.;

/// Все далёкие огни города.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CityLights {
    /// место на карте: x и минус y
    pub lamp_places: Vec<f32>,
    /// высота в четвертях метра, вид, мигание, ноль
    pub lamp_looks: Vec<u8>,
    /// номера фонарей у воды
    pub water_lamps: Vec<usize>,
    /// откуда едет машина и вектор до конца отрезка
    pub car_paths: Vec<f32>,
    /// высота в начале и в конце, место на отрезке, скорость
    pub car_looks: Vec<f32>,
}

impl CityLights {
    pub fn lamp_count(&self) -> usize {
        self.lamp_places.len() / 2
    }

    pub fn car_count(&self) -> usize {
        self.car_paths.len() / 4
    }

    fn add_yard_lamp(&mut self, x: f64, y: f64, height: f64, kind: f64, phase: f64) {
        self.lamp_places.extend([x as f32, -y as f32]);
        self.lamp_looks.extend([js::to_u8(js::min(255., height * 4.)), js::to_u8(kind), js::to_u8(phase), 0]);
    }
}

/// Отрезок дороги.
struct Segment {
    index: usize,
    start: [f64; 2],
    turn: [f64; 2],
    length: f64,
    heights: [f64; 2],
}

impl Segment {
    fn at(&self, t: f64) -> [f64; 2] {
        [self.start[0] + self.turn[0] * t, self.start[1] + self.turn[1] * t]
    }

    fn height_at(&self, t: f64) -> f64 {
        self.heights[0] + (self.heights[1] - self.heights[0]) * t
    }
}

fn segments(road: &Road) -> impl Iterator<Item = Segment> + '_ {
    (0..road.point_count().saturating_sub(1)).map(|index| {
        let (start, end) = (road.point(index), road.point(index + 1));
        let turn = [end[0] - start[0], end[1] - start[1]];
        let heights = [road.height(index), road.height(index + 1)];
        Segment { index, start, turn, length: length2(turn[0], turn[1]), heights }
    })
}

/// Расставляет огни по частям: на весь город сразу ушёл бы целый кадр.
#[derive(Debug, Default)]
pub struct CityLightsBuilder {
    lights: CityLights,
    road: usize,
    tile: usize,
}

impl CityLightsBuilder {
    /// Следующая часть работы. Готовый список отдаёт один раз, когда всё расставлено.
    pub fn step(&mut self, city: &City, is_near_water: &dyn Fn(f64, f64) -> bool) -> Option<CityLights> {
        if self.road < city.roads.len() {
            let end = (self.road + ROADS_AT_ONCE).min(city.roads.len());
            for road in self.road..end {
                self.light_road(city, road, is_near_water);
            }
            self.road = end;
            return None;
        }
        let end = (self.tile + TILES_AT_ONCE).min(TILE_COUNT);
        for tile in self.tile..end {
            for building in city.buildings.tiles[tile].clone() {
                self.light_yard(city, building as usize);
            }
        }
        self.tile = end;
        (end == TILE_COUNT).then(|| std::mem::take(&mut self.lights))
    }

    fn add_lamp(&mut self, [x, y]: [f64; 2], height: f64, kind: f64, phase: f64, is_near_water: &dyn Fn(f64, f64) -> bool) {
        if kind < DECK && is_near_water(x, y) {
            self.lights.water_lamps.push(self.lights.lamp_count());
        }
        self.lights.add_yard_lamp(x, y, height, kind, phase * 255.);
    }

    fn light_road(&mut self, city: &City, index: usize, is_near_water: &dyn Fn(f64, f64) -> bool) {
        let road = &city.roads[index];
        if road.class > 4 {
            return;
        }
        if road.class != 0 || road.heights.is_some() {
            self.hang_lamps(road, is_near_water);
        }
        let name = road.name_index.checked_sub(1).map_or("", |name| city.names[name].as_str());
        let [x, y] = road.first_point();
        let is_bridge = name.contains("мост") || name.contains("Мост");
        if road.heights.is_some() && road.width >= 7. && is_bridge && length2(x, y) < 9000. {
            self.light_bridge(road, name.contains("Дворцовый"), is_near_water);
        }
        if road.class < 4 {
            self.send_cars(road);
        }
    }

    fn hang_lamps(&mut self, road: &Road, is_near_water: &dyn Fn(f64, f64) -> bool) {
        let number = road.index as f64;
        let mut next = hash01(number, 3.) * 20.;
        let mut walked = 0.;
        let mut side = 1.;
        let is_both_sides = road.width > 13. && !road.is_one_way;
        let offset = road.width / 2. + if road.is_bridge { 1.7 } else { 0.9 } - 1.2;
        for segment in segments(road) {
            let Segment { turn: [dx, dy], length, .. } = segment;
            while next < walked + length {
                let t = (next - walked) / length;
                let [x, y] = segment.at(t);
                let one = [side];
                let sides: &[f64] = if is_both_sides { &[1., -1.] } else { &one };
                for lamp_side in sides {
                    let place = [x - dy / length * offset * lamp_side, y + dx / length * offset * lamp_side];
                    let is_central = length2(place[0], place[1]) < 5200.;
                    let kind = match road.class {
                        _ if is_central => WARM,
                        3.. if hash01(road.name_index as f64, 5.) < 0.45 => PALE,
                        _ => ORANGE,
                    };
                    let height = segment.height_at(t) + if is_central { 5.2 } else { 8.2 };
                    self.add_lamp(place, height, kind, hash01(number, segment.index as f64 + 7.), is_near_water);
                }
                side = -side;
                next += if is_both_sides { 34. } else { 27. };
            }
            walked += length;
        }
    }

    /// Подсветка вдоль пролётов моста.
    fn light_bridge(&mut self, road: &Road, is_palace: bool, is_near_water: &dyn Fn(f64, f64) -> bool) {
        for segment in segments(road) {
            let Segment { turn: [dx, dy], length, .. } = segment;
            if length < 3. {
                continue;
            }
            let count = js::max(1., js::round(length / 5.5)) as u32;
            for k in 0..count {
                let t = (f64::from(k) + 0.5) / f64::from(count);
                let [x, y] = segment.at(t);
                if !is_near_water(x, y) || (is_palace && length2(x + 430., y - 238.5) < 33.) {
                    continue;
                }
                let sides: &[f64] = if road.is_one_way { &[1.] } else { &[1., -1.] };
                for side in sides {
                    let offset = (road.width / 2. + 3.7) * side;
                    let place = [x + dy / length * offset, y - dx / length * offset];
                    self.add_lamp(place, js::max(1., segment.height_at(t) - 0.5), DECK, 0.5, is_near_water);
                }
            }
        }
    }

    /// Фары далёкого потока.
    fn send_cars(&mut self, road: &Road) {
        let class = usize::from(road.class);
        let number = road.index as f64;
        let speed = [24., 17., 14., 10.][class];
        let spacing = if road.is_one_way { [46., 58., 80., 150.] } else { [46., 46., 60., 120.] }[class];
        for segment in segments(road) {
            let Segment { index, start, turn: [dx, dy], length, heights } = segment;
            if length < 6. {
                continue;
            }
            let index = index as f64;
            let directions: &[f64] = if road.is_one_way { &[1.] } else { &[1., -1.] };
            for &direction in directions {
                let count = (length / spacing + hash01(number * 7. + index, direction + 3.)).floor() as u32;
                let lane = if road.is_one_way { 0. } else { -road.width * 0.22 * direction };
                let (x, y) = (start[0], start[1]);
                let (side_x, side_y) = (-dy / length * lane, dx / length * lane);
                for k in (0..count).map(f64::from) {
                    let t = (k + hash01(number + index * 13., k + direction * 5.) * 0.8) / f64::from(count);
                    let pace = speed * (0.85 + 0.3 * hash01(number, k)) / length;
                    let (path, [from, to]) = if direction > 0. {
                        ([x + side_x, -(y + side_y), dx, -dy], heights)
                    } else {
                        ([x + dx + side_x, -(y + dy + side_y), -dx, dy], [heights[1], heights[0]])
                    };
                    self.lights.car_paths.extend(path.map(|number| number as f32));
                    self.lights.car_looks.extend([from, to, t, pace].map(|number| number as f32));
                }
            }
        }
    }

    /// Свет во дворе высокого дома на окраине.
    fn light_yard(&mut self, city: &City, building: usize) {
        let buildings = &city.buildings;
        if !LIT_STYLES.contains(&buildings.style[building]) || buildings.height_quarters[building] < 60 {
            return;
        }
        let ring: Vec<[f64; 2]> = buildings.outline_of(building).map(|point| buildings.point(point)).collect();
        if ring.len() < 4 || length2(ring[0][0], ring[0][1]) < 2600. {
            return;
        }
        let first = buildings.outline_of(building).start;
        let count = ring.len() as f64;
        let center = ring.iter().fold([0., 0.], |[x, y], point| [x + point[0] / count, y + point[1] / count]);
        let number = building as f64;
        for (at, start) in ring.iter().enumerate() {
            let end = ring[(at + 1) % ring.len()];
            let (dx, dy) = (end[0] - start[0], end[1] - start[1]);
            let length = length2(dx, dy);
            if length < 16. {
                continue;
            }
            let mut normal = [dy / length, -dx / length];
            if (start[0] + dx / 2. - center[0]) * normal[0] + (start[1] + dy / 2. - center[1]) * normal[1] < 0. {
                normal = normal.map(|part| -part);
            }
            let lamps = ((length / 45.) as u32).max(1);
            for k in 0..lamps {
                if hash01(number, ((first + at) * 5) as f64 + f64::from(k)) < 0.45 {
                    continue;
                }
                let t = (f64::from(k) + 0.5) / f64::from(lamps);
                let (x, y) = (start[0] + dx * t + normal[0] * 7., start[1] + dy * t + normal[1] * 7.);
                let kind = if hash01(number, 3.) < 0.55 { PALE } else { ORANGE };
                self.lights.add_yard_lamp(x, y, 5., kind, hash01(number, f64::from(k)) * 160.);
            }
        }
    }
}
