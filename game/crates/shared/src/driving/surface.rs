//! Высота дороги под колёсами и наклон машины.

use std::collections::HashMap;

use super::vehicles::VehicleProfile;
use crate::city::{BridgeCeiling, City, Road};
use crate::js;

const CELL: f64 = 32.0;
/// Земля в игре на столько выше нуля дорог.
const GROUND_LIFT: f64 = 0.15;
/// Выше этого машина не заберётся.
const MAX_RISE: f64 = 0.78;

/// Разведённый Дворцовый мост: концы оси, длина и где начинаются и кончаются крылья.
#[derive(Clone, Copy, Debug, wincode::SchemaRead, wincode::SchemaWrite)]
pub struct RaisedBridge {
    pub start_bank: [f64; 2],
    pub end_bank: [f64; 2],
    pub length: f64,
    pub leaf_start: f64,
    pub leaf_end: f64,
}

impl RaisedBridge {
    /// Точка над крыльями.
    pub fn is_over_gap(&self, x: f64, y: f64) -> bool {
        let (a, b) = (self.start_bank, self.end_bank);
        let along = ((x - a[0]) * (b[0] - a[0]) + (y - a[1]) * (b[1] - a[1])) / self.length;
        along > self.leaf_start && along < self.leaf_end
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct SegmentPlace {
    road: usize,
    segment: usize,
}

/// Мосты и приподнятые дороги по клеткам. Ровные улицы сюда не входят: там работает карта суши и воды.
#[derive(Clone, Debug)]
pub struct RoadSurface {
    cells: HashMap<[i32; 2], Vec<SegmentPlace>>,
    palace_bridge: usize,
    ceiling: Option<BridgeCeiling>,
}

fn cell_at(v: f64) -> i32 {
    (v / CELL).floor() as i32
}

/// Полотно вместе с обочиной.
fn reach(road: &Road) -> f64 {
    road.width / 2.0
        + if road.has_own_deck {
            0.5
        } else if road.is_over_water {
            2.1
        } else {
            0.9
        }
}

/// Ближайшая к точке проекция на дорогу.
struct Projection {
    distance2: f64,
    height: f64,
    /// Насколько точка за концом дороги, и за каким.
    overrun: f64,
    end: Option<usize>,
}

fn project(road: &Road, segments: &[SegmentPlace], x: f64, y: f64) -> Option<Projection> {
    let radius = reach(road);
    let mut nearest = None;
    let mut limit = radius * radius;
    for &SegmentPlace { segment, .. } in segments {
        let (start, next) = (road.point(segment), road.point(segment + 1));
        let (u, v) = (next[0] - start[0], next[1] - start[1]);
        let (a, b) = (x - start[0], y - start[1]);
        let length2 = u * u + v * v;
        let along = (a * u + b * v) / length2;
        let t = js::clamp(along, 0.0, 1.0);
        let (dx, dy) = (a - t * u, b - t * v);
        let distance2 = dx * dx + dy * dy;
        if distance2 >= limit {
            continue;
        }
        limit = distance2;
        let end = if segment == 0 && along < 0.0 {
            Some(0)
        } else if segment + 2 == road.point_count() && along > 1.0 {
            Some(segment + 1)
        } else {
            None
        };
        nearest = Some(Projection {
            distance2,
            height: road.height(segment) + t * (road.height(segment + 1) - road.height(segment)),
            overrun: if end.is_some() { (along - t).abs() * length2.sqrt() } else { 0.0 },
            end,
        });
    }
    nearest
}

impl RoadSurface {
    pub fn new(city: &City) -> Self {
        Self::of_roads(&city.roads, city.name_index("Дворцовый мост"), BridgeCeiling::new(&city.roads))
    }

    /// `palace_bridge`: номер названия Дворцового моста, у дорог он в `name_index`.
    pub fn of_roads(roads: &[Road], palace_bridge: usize, ceiling: Option<BridgeCeiling>) -> Self {
        let mut cells: HashMap<[i32; 2], Vec<SegmentPlace>> = HashMap::new();
        for (index, road) in roads.iter().enumerate().filter(|(_, road)| road.is_bridge || road.heights.is_some()) {
            let radius = reach(road);
            for segment in 0..road.point_count().saturating_sub(1) {
                let (a, b) = (road.point(segment), road.point(segment + 1));
                if a == b {
                    continue;
                }
                let range = |axis: usize| cell_at(js::min(a[axis], b[axis]) - radius)..=cell_at(js::max(a[axis], b[axis]) + radius);
                for cell_x in range(0) {
                    for cell_y in range(1) {
                        cells.entry([cell_x, cell_y]).or_default().push(SegmentPlace { road: index, segment });
                    }
                }
            }
        }
        Self { cells, palace_bridge, ceiling }
    }

    /// Высота под колесом, которое сейчас на высоте `level`. `None`: здесь вода. `roads` те же, по которым строилась поверхность.
    pub fn ground(
        &self,
        roads: &[Road],
        [x, y]: [f64; 2],
        level: f64,
        is_water: impl FnOnce(f64, f64) -> bool,
        raised: Option<&RaisedBridge>,
    ) -> Option<f64> {
        let (mut best, mut second) = (f64::INFINITY, f64::INFINITY);
        let (mut surface, mut adjacent) = (None, 0.0);
        let places = self.cells.get(&[cell_at(x), cell_at(y)]).map_or(&[][..], Vec::as_slice);
        for segments in places.chunk_by(|a, b| a.road == b.road) {
            let road = &roads[segments[0].road];
            let Some(place) = project(road, segments, x, y) else { continue };
            let is_past_end = place.overrun > 0.25 && place.height > 0.0;
            if is_past_end && place.end.and_then(|end| road.join_at(end)).is_none() {
                continue;
            }
            let is_palace = self.palace_bridge != 0 && road.name_index == self.palace_bridge;
            if is_palace && raised.is_some_and(|bridge| bridge.is_over_gap(x, y)) {
                continue;
            }
            let mut height = place.height;
            if let Some(ceiling) = &self.ceiling
                && road.is_bridge
                && road.is_over_water
                && road.class != 0
                && !road.is_high_bridge()
            {
                height = ceiling.limit(x, y, height);
            }
            height += GROUND_LIFT;
            let rise = (height - level).abs();
            if rise > MAX_RISE {
                continue;
            }
            // соседний тротуар или съезд не должен поднять колёса с текущей полосы
            let vertical = 0.25 * rise + 3.0 * js::max(0.0, rise - 0.15);
            let footway = if road.class == 6 { 2.0 } else { 0.0 };
            let score = vertical + 0.4 * place.overrun + place.distance2.sqrt() / (road.width / 2.0) + footway;
            if score < best {
                second = best;
                adjacent = surface.unwrap_or(0.0);
                best = score;
                surface = Some(height);
            } else if score < second {
                second = score;
                adjacent = height;
            }
        }
        let Some(surface) = surface else { return (!is_water(x, y)).then_some(GROUND_LIFT) };
        if second - best < 0.4 {
            // почти равные дороги в пределах ступеньки высоты смешиваются, этажи развязки нет
            let delta = adjacent - surface;
            let blend = js::clamp((0.2 - delta.abs()) / 0.05, 0.0, 1.0);
            return Some(surface + delta * blend * (0.5 - (second - best) / 0.8));
        }
        Some(surface)
    }
}

/// Где машина стоит.
#[derive(Clone, Copy, Debug)]
pub struct CarPlace {
    pub x: f64,
    pub y: f64,
    /// Курс.
    pub heading: f64,
    /// Высота земли под ней.
    pub ground: f64,
}

/// Как машина лежит на дороге.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CarRest {
    pub ground: f64,
    pub pitch: f64,
    pub roll: f64,
}

/// Кладёт машину на дорогу четырьмя колёсами. `None`: опоры нет, остаётся прежнее положение.
pub fn follow_road(car: CarPlace, profile: &VehicleProfile, ground: impl Fn(f64, f64, f64) -> Option<f64>) -> Option<CarRest> {
    let (s, c) = (js::sin(car.heading), js::cos(car.heading));
    let center = ground(car.x, car.y, car.ground + 0.35)?;
    if (center - car.ground).abs() > MAX_RISE {
        return None;
    }
    let wheel = |[side, along]: [f64; 2]| {
        let height = ground(car.x + s * along + c * side, car.y + c * along - s * side, center + 0.35)?;
        // у расходящихся съездов колесо может попасть на чужое полотно
        let is_too_steep = (height - center).abs() > 0.15 * js::hypot(&[side, along]);
        Some(if is_too_steep { center } else { height })
    };
    let [front_right, front_left, rear_right, rear_left] = profile.wheels().map(wheel);
    let (front_right, front_left, rear_right, rear_left) = (front_right?, front_left?, rear_right?, rear_left?);
    let (front, rear) = ((front_right + front_left) / 2.0, (rear_right + rear_left) / 2.0);
    let pitch = (front - rear) / profile.wheelbase();
    let bank = ((front_right - front_left) / profile.front_track + (rear_right - rear_left) / profile.rear_track) / 2.0;
    let angle = |slope: f64| js::clamp(js::atan(slope), -0.15, 0.15);
    Some(CarRest { ground: (center + rear - pitch * profile.rear) / 2.0, pitch: angle(pitch), roll: angle(bank) })
}
