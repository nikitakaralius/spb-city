//! Какой дом имели в виду под номером и откуда на него смотреть.

use shared::city::Road;
use shared::js::{atan2, clamp, max, min};
use shared::math::length2;
use world::physics::ground::CityGround;

/// Дома, у которых место подобрано руками: улица, номер, откуда, фасад и наклон взгляда.
const CHOSEN: [(&str, &str, AddressSpot); 2] = [
    ("улица Типанова", "22", AddressSpot { at: [1407.0, -9714.0], facade: [1407.45, -9718.3], distance: 9.0, pitch: Some(-0.17) }),
    ("проспект Маршала Блюхера", "57 к3", AddressSpot { at: [6096.6, 3713.6], facade: [6096.6, 3723.3], distance: 9.0, pitch: Some(0.06) }),
];

/// Откуда смотреть на дом и куда.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AddressSpot {
    pub at: [f64; 2],
    pub facade: [f64; 2],
    pub distance: f64,
    pub pitch: Option<f64>,
}

/// Где встать и куда смотреть.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stand {
    pub at: [f64; 2],
    pub yaw: f64,
    pub pitch: f64,
}

/// Дом с подходящим номером: сам дом, номер как написан и он же без пробелов.
#[derive(Clone, Debug, PartialEq)]
pub struct HouseMatch {
    pub building: usize,
    pub label: String,
    pub normalized: String,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Footprint {
    pub center: [f64; 2],
    pub area: f64,
}

struct Segment {
    from: [f64; 2],
    to: [f64; 2],
    half_width: f64,
}

impl Segment {
    fn closest(&self, [x, y]: [f64; 2]) -> [f64; 2] {
        let along = [self.to[0] - self.from[0], self.to[1] - self.from[1]];
        let length = along[0] * along[0] + along[1] * along[1] + 1e-9;
        let t = max(0.0, min(1.0, ((x - self.from[0]) * along[0] + (y - self.from[1]) * along[1]) / length));
        [self.from[0] + along[0] * t, self.from[1] + along[1] * t]
    }

    fn distance(&self, at: [f64; 2]) -> f64 {
        let foot = self.closest(at);
        length2(foot[0] - at[0], foot[1] - at[1])
    }
}

/// Стена, которая смотрит на улицу.
struct Wall {
    length: f64,
    middle: [f64; 2],
    normal: [f64; 2],
    gap: f64,
}

impl Wall {
    fn point(&self, distance: f64) -> [f64; 2] {
        [self.middle[0] + self.normal[0] * distance, self.middle[1] + self.normal[1] * distance]
    }
}

struct Candidate {
    building: usize,
    number: String,
    rank: u8,
    weight: f64,
}

/// Насколько номер похож на запрос: 0 он и есть, 1 с буквой, 2 другой дом с тем же началом.
fn rank_of(number: &str, query: &str) -> u8 {
    let rest = number.strip_prefix(query).unwrap_or(number);
    if rest.is_empty() || rest.starts_with(['/', '-']) {
        0
    } else if rest.starts_with(|letter: char| letter.is_ascii_digit()) {
        2
    } else {
        1
    }
}

fn is_annexe(number: &str) -> bool {
    let letters: Vec<char> = number.chars().filter(|letter| !letter.is_whitespace()).collect();
    letters.windows(2).any(|pair| pair[0] == 'к' && pair[1].is_ascii_digit())
}

/// Адреса города.
pub struct Addresses<'a> {
    ground: &'a CityGround,
}

impl<'a> Addresses<'a> {
    pub const fn new(ground: &'a CityGround) -> Self {
        Self { ground }
    }

    pub fn footprint(&self, building: usize) -> Footprint {
        let buildings = &self.ground.city.buildings;
        let points = buildings.outline_of(building);
        let count = points.len() as f64;
        let (mut center, mut double_area) = ([0.0, 0.0], 0.0);
        for index in points.clone() {
            let next = if index + 1 < points.end { index + 1 } else { points.start };
            let (from, to) = (buildings.point(index), buildings.point(next));
            center[0] += from[0] / count;
            center[1] += from[1] / count;
            double_area += from[0] * to[1] - to[0] * from[1];
        }
        Footprint { center, area: double_area.abs() / 2.0 }
    }

    fn segments_near(&self, [x, y]: [f64; 2], accepts: impl Fn(&Road) -> bool) -> Vec<Segment> {
        let mut segments = Vec::new();
        for &road in self.ground.roads_near(x, y, 1).iter() {
            let road = &self.ground.city.roads[road];
            if accepts(road) {
                segments.extend((1..road.point_count()).map(|index| Segment {
                    from: road.point(index - 1),
                    to: road.point(index),
                    half_width: road.width / 2.0,
                }));
            }
        }
        segments
    }

    fn own_street(&self, building: usize) -> Vec<Segment> {
        let city = &self.ground.city;
        let street = city.name(city.buildings.street[building].into());
        self.segments_near(self.footprint(building).center, |road| city.name(road.name_index) == street)
    }

    fn is_sight_clear(&self, from: [f64; 2], to: [f64; 2]) -> bool {
        let distance = length2(to[0] - from[0], to[1] - from[1]);
        let mut passed = 0.0;
        while passed < distance {
            let [x, y] = [0, 1].map(|axis| from[axis] + (to[axis] - from[axis]) * passed / distance);
            if self.ground.is_inside_building(x, y) {
                return false;
            }
            passed += 1.5;
        }
        true
    }

    fn walls(&self, building: usize, segments: &[Segment]) -> Vec<Wall> {
        let buildings = &self.ground.city.buildings;
        let points = buildings.outline_of(building);
        let mut walls = Vec::new();
        if segments.is_empty() {
            return walls;
        }
        for index in points.clone() {
            let (from, to) = (buildings.point(index), buildings.point(if index + 1 < points.end { index + 1 } else { points.start }));
            let along = [to[0] - from[0], to[1] - from[1]];
            let length = length2(along[0], along[1]);
            if length < 3.0 {
                continue;
            }
            let middle = [(from[0] + to[0]) / 2.0, (from[1] + to[1]) / 2.0];
            let mut normal = [along[1] / length, -along[0] / length];
            if self.ground.is_inside_building(middle[0] + normal[0] * 0.6, middle[1] + normal[1] * 0.6) {
                normal = normal.map(|side| -side);
            }
            let (mut gap, mut foot) = (1e9, middle);
            for segment in segments {
                let own = segment.distance(middle) - segment.half_width;
                if own < gap {
                    (gap, foot) = (own, segment.closest(middle));
                }
            }
            let toward = [foot[0] - middle[0], foot[1] - middle[1]];
            let reach = match length2(toward[0], toward[1]) {
                0.0 => 1.0,
                reach => reach,
            };
            let wall = Wall { length, middle, normal, gap };
            if gap < 60.0
                && (toward[0] * normal[0] + toward[1] * normal[1]) / reach > 0.75
                && self.is_sight_clear(wall.point(0.8), wall.point(max(1.0, gap)))
            {
                walls.push(wall);
            }
        }
        walls
    }

    /// Насколько дом заметен: у большого дома с фасадом на улицу больше.
    fn prominence(&self, building: usize) -> f64 {
        let walls = self.walls(building, &self.own_street(building));
        let frontage = walls.iter().fold(0.0, |sum, wall| sum + wall.length * if wall.gap < 30.0 { 1.0 } else { 0.5 });
        let area = self.footprint(building).area;
        let height = f64::from(self.ground.city.buildings.height_quarters[building]);
        let by_frontage = if frontage > 6.0 { min(6.0, 1.0 + frontage / 12.0) } else { 0.25 };
        let is_main = frontage > 6.0 && area > 80.0 && height > 20.0;
        area * min(8.0, 2.0 + height / 20.0) * by_frontage * if is_main { 1000.0 } else { 1.0 }
    }

    /// До трёх домов, которые скорее всего имели в виду: дом и номер, как его показать.
    pub fn pick(&self, matches: &[HouseMatch], query: &str) -> Vec<(usize, String)> {
        let weigh = |house: &HouseMatch| {
            let rank = rank_of(&house.normalized, query);
            let weight = if rank < 2 { self.prominence(house.building) * if is_annexe(&house.label) { 0.5 } else { 1.0 } } else { 0.0 };
            Candidate { building: house.building, number: house.label.clone(), rank, weight }
        };
        let mut candidates: Vec<Candidate> = matches.iter().map(weigh).collect();
        candidates.sort_by(|a, b| {
            let by_look = if a.rank < 2 { b.weight.total_cmp(&a.weight) } else { a.number.chars().count().cmp(&b.number.chars().count()) };
            a.rank.cmp(&b.rank).then(by_look)
        });
        let is_plain = !query.is_empty() && query.bytes().all(|byte| byte.is_ascii_digit());
        if let Some(first) = candidates.first_mut().filter(|first| first.rank == 1 && is_plain) {
            query.clone_into(&mut first.number);
        }
        let mut picked: Vec<(usize, String)> = Vec::new();
        for Candidate { building, number, .. } in candidates {
            if picked.len() < 3 && !picked.iter().any(|(_, seen)| *seen == number) {
                picked.push((building, number));
            }
        }
        picked
    }

    fn can_stand(&self, [x, y]: [f64; 2], streets: &[Segment]) -> bool {
        let ground = self.ground;
        let is_free = [[0.0, 0.0], [1.0, 0.0], [-1.0, 0.0], [0.0, 1.0], [0.0, -1.0]].iter().all(|[dx, dy]| {
            !ground.is_inside_building(x + dx, y + dy)
                && !ground.landmark_walls.contains(x + dx, y + dy)
                && !ground.is_water(x + dx * 2.0, y + dy * 2.0)
        });
        is_free && streets.iter().all(|segment| segment.distance([x, y]) >= segment.half_width + 0.5) && ground.height(x, y, 30.0).is_some()
    }

    /// Насколько отойти от стены: через дорогу, а не вышло, то перед ней.
    fn step_back(&self, wall: &Wall, streets: &[Segment]) -> Option<f64> {
        let mut near = 0.0;
        let mut distance = max(2.0, min(wall.gap, 26.0) - 0.6);
        while distance >= 2.0 && near == 0.0 {
            if self.can_stand(wall.point(distance), streets) {
                near = distance;
            }
            distance -= 0.6;
        }
        let mut far = 0.0;
        if near < 11.0 {
            let mut distance = max(11.0, wall.gap + 4.0);
            while distance < 46.0 && far == 0.0 {
                let [x, y] = wall.point(distance);
                if self.ground.is_inside_building(x, y) {
                    break;
                }
                if self.can_stand([x, y], streets) {
                    far = distance;
                }
                distance += 0.35;
            }
        }
        [far, near].into_iter().find(|&chosen| chosen > 0.0)
    }

    /// Точка перед фасадом. `None`: подойти к дому негде.
    pub fn spot(&self, building: usize) -> Option<AddressSpot> {
        let city = &self.ground.city;
        let street = city.name(city.buildings.street[building].into());
        let number = city.buildings.house_number[building].map_or("", |number| city.house_numbers[number as usize].as_str());
        if let Some((_, _, spot)) = CHOSEN.iter().find(|(name, house, _)| *name == street && *house == number) {
            return Some(*spot);
        }
        let streets = self.segments_near(self.footprint(building).center, |road| road.class > 0 && road.class < 5);
        for segments in [&self.own_street(building), &streets] {
            let mut walls = self.walls(building, segments);
            if walls.is_empty() {
                continue;
            }
            let (mut sum, mut middle) = (0.0, [0.0, 0.0]);
            for wall in &walls {
                let weight = wall.length / (1.0 + wall.gap / 20.0);
                sum += weight;
                middle[0] += wall.middle[0] * weight;
                middle[1] += wall.middle[1] * weight;
            }
            middle = middle.map(|side| side / sum);
            let distance = |wall: &Wall| length2(wall.middle[0] - middle[0], wall.middle[1] - middle[1]);
            walls.sort_by(|a, b| {
                let difference = distance(a) - a.length * 0.4 - distance(b) + b.length * 0.4;
                difference.partial_cmp(&0.0).unwrap_or(std::cmp::Ordering::Equal)
            });
            let mut fallback = None;
            for wall in walls.iter().take(6) {
                let Some(chosen) = self.step_back(wall, &streets) else { continue };
                let spot = AddressSpot { at: wall.point(chosen), facade: wall.middle, distance: chosen, pitch: None };
                if chosen >= 7.0 {
                    return Some(spot);
                }
                fallback = fallback.or(Some(spot));
            }
            if fallback.is_some() {
                return fallback;
            }
        }
        None
    }

    /// Обочина ближайшей улицы, лучше своей.
    fn roadside(&self, building: usize, center: [f64; 2]) -> [f64; 2] {
        let city = &self.ground.city;
        let street = city.name(city.buildings.street[building].into());
        let (mut nearest, mut stand) = (1e9, [center[0] + 20.0, center[1]]);
        for is_own_only in [true, false] {
            let fits = |road: &Road| !matches!(road.class, 0 | 5 | 6) && (!is_own_only || city.name(road.name_index) == street);
            for segment in self.segments_near(center, fits) {
                let along = [segment.to[0] - segment.from[0], segment.to[1] - segment.from[1]];
                let [x, y] = segment.closest(center);
                let distance = length2(x - center[0], y - center[1]);
                if distance < nearest {
                    let length = match length2(along[0], along[1]) {
                        0.0 => 1.0,
                        length => length,
                    };
                    let side = if (center[0] - x) * -along[1] + (center[1] - y) * along[0] > 0.0 { -1.0 } else { 1.0 };
                    let offset = segment.half_width + 1.2;
                    nearest = distance;
                    stand = [x - along[1] / length * offset * side, y + along[0] / length * offset * side];
                }
            }
            if nearest < 160.0 {
                break;
            }
        }
        stand
    }

    /// Виден ли фасад: последний метр до стены не проверяется.
    fn is_facade_clear(&self, from: [f64; 2], wall: &Wall) -> bool {
        let to = wall.point(1.0);
        let distance = length2(to[0] - from[0], to[1] - from[1]);
        let mut passed = 0.0;
        while passed < distance - 1.0 {
            let [x, y] = [0, 1].map(|axis| from[axis] + (to[axis] - from[axis]) * passed / distance);
            if self.ground.is_inside_building(x, y) {
                return false;
            }
            passed += 1.5;
        }
        true
    }

    /// Самые длинные стены дома, нормалью наружу.
    fn facades(&self, building: usize) -> Vec<Wall> {
        let buildings = &self.ground.city.buildings;
        let points = buildings.outline_of(building);
        let mut facades = Vec::new();
        for index in points.clone() {
            let (from, to) = (buildings.point(index), buildings.point(if index + 1 < points.end { index + 1 } else { points.start }));
            let along = [to[0] - from[0], to[1] - from[1]];
            let length = length2(along[0], along[1]);
            if length > 5.0 {
                let middle = [(from[0] + to[0]) / 2.0, (from[1] + to[1]) / 2.0];
                facades.push(Wall { length, middle, normal: [along[1] / length, -along[0] / length], gap: 0.0 });
            }
        }
        facades.sort_by(|a, b| b.length.total_cmp(&a.length));
        facades.truncate(12);
        for facade in &mut facades {
            let [x, y] = facade.point(1.0);
            if self.ground.is_inside_building(x, y) {
                facade.normal = facade.normal.map(|side| -side);
            }
        }
        facades
    }

    /// К дому, к которому не подойти с улицы, встают как получится.
    fn stand_anyhow(&self, building: usize) -> Stand {
        let center = self.footprint(building).center;
        let roadside = self.roadside(building, center);
        let facades = self.facades(building);
        let face = |at: [f64; 2], look: [f64; 2]| Stand { at, yaw: atan2(look[0] - at[0], look[1] - at[1]), pitch: 0.12 };
        let is_seen = |facade: &&Wall| {
            let way = [roadside[0] - facade.middle[0], roadside[1] - facade.middle[1]];
            length2(way[0], way[1]) < 45.0
                && way[0] * facade.normal[0] + way[1] * facade.normal[1] > 3.0
                && self.is_facade_clear(roadside, facade)
        };
        if let Some(facade) = facades.iter().find(is_seen) {
            return face(roadside, facade.middle);
        }
        let (mut best, mut stand) = (-1e9, face(roadside, center));
        for facade in &facades {
            let fits = |distance: &f64| {
                let [x, y] = facade.point(*distance);
                !self.ground.is_inside_building(x, y) && self.ground.height(x, y, 30.0).is_some() && self.is_facade_clear([x, y], facade)
            };
            let Some(distance) = [18.0, 14.0, 10.0, 7.0].into_iter().find(fits) else { continue };
            let at = facade.point(distance);
            let away = length2(at[0] - roadside[0], at[1] - roadside[1]);
            let score = distance * 0.6 + min(facade.length, 40.0) * 0.4 - away * 0.12;
            if score > best {
                (best, stand) = (score, face(at, facade.middle));
            }
        }
        stand
    }

    /// Где встать, чтобы увидеть дом. Чем дальше фасад, тем ниже взгляд.
    pub fn stand(&self, building: usize) -> Stand {
        let Some(AddressSpot { at, facade, pitch, .. }) = self.spot(building) else { return self.stand_anyhow(building) };
        let [x, y] = [facade[0] - at[0], facade[1] - at[1]];
        let pitch = pitch.unwrap_or_else(|| clamp(0.3 - length2(x, y) * 0.008, 0.06, 0.2));
        Stand { at, yaw: atan2(x, y), pitch }
    }
}
