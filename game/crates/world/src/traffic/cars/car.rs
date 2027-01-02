//! Машина потока: что о ней знают остальные и что нужно её водителю.

use std::sync::Arc;

use shared::js::{atan2, clamp, max, min};
use shared::random::Random;

use super::bodies::Body;
use super::junctions::{Grant, Junction};
use crate::traffic::models::VehicleKind;
use crate::traffic::streets::{ArcId, PathId, PathPoint, Streets};

/// Обычная скорость по классу дороги, метры в секунду.
pub const CRUISE_SPEED: [f64; 5] = [16.0, 13.0, 10.5, 7.5, 9.0];

/// Перестроение: смещение на новой полосе убывает с расстоянием.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LaneChange {
    pub start: f64,
    pub length: f64,
    pub offset: f64,
}

impl LaneChange {
    pub fn shift_at(&self, distance: f64) -> f64 {
        let u = min(1.0, max(0.0, (distance - self.start) / self.length));
        self.offset * (1.0 - u * u * (3.0 - 2.0 * u))
    }
}

/// Уступает кортежу.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SirenYield {
    pub elapsed: f64,
    /// Ехать вперёд, а не прижиматься.
    pub drives_on: bool,
}

/// Остановка у тротуара: путь и отметка на нём.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StopKey {
    pub path: PathId,
    pub at: f64,
}

/// Остановка, к которой подъезжает машина.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlannedStop {
    /// Отметка маршрута, где встать.
    pub distance: f64,
    pub side_shift: f64,
    pub key: StopKey,
}

impl PlannedStop {
    /// Смещение к тротуару на подъезде к остановке и обратно.
    pub fn shift_at(&self, distance: f64) -> f64 {
        let past = distance - self.distance;
        let t = clamp(if past < 0.0 { 1.0 + (past + 6.0) / 15.0 } else { 1.0 - (past - 7.0) / 15.0 }, 0.0, 1.0);
        self.side_shift * (t * t * (3.0 - 2.0 * t))
    }
}

/// Почему машина не въезжает на перекрёсток.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Waiting {
    #[default]
    No,
    /// На перекрёстке машина с этим номером.
    Busy(u32),
    /// За перекрёстком нет места.
    Full,
    /// Уступает тому, кто старше.
    Yield(u32),
    /// Поперёк стоит машина.
    Body(u32),
    Tram(u32),
    Red,
    /// Передняя машина сама встала перед перекрёстком.
    BehindLeader,
}

impl Waiting {
    pub fn is_waiting(self) -> bool {
        self != Self::No
    }
}

/// Размеры кузова против обычных: рост, длина, ширина.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BodyScale {
    pub height: f64,
    pub length: f64,
    pub width: f64,
}

/// Место машины в кортеже.
#[derive(Clone, Debug)]
pub struct ConvoyRole {
    /// Номер с головы, с нуля.
    pub place: u32,
    pub scale: BodyScale,
    pub speed: f64,
    /// Сколько секунд машина стоит.
    pub stuck_time: f64,
}

/// Куда ехать с направления дальше: угол поворота влево.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NextArc {
    pub arc: ArcId,
    pub turn: f64,
}

/// Как машина выбирает дорогу.
#[derive(Clone, Debug, Default)]
pub enum Navigation {
    /// Сворачивает случайно, охотнее прямо и по своей улице.
    #[default]
    Wander,
    /// Едет по заданным поворотам, где их нет, путь кончается.
    Fixed(Arc<[(ArcId, NextArc)]>),
    /// Следует общему маршруту кортежа.
    Convoy,
}

/// Какой машине быть. Чего нет, выпадет случайно.
#[derive(Clone, Copy, Debug, Default)]
pub struct CarOptions {
    pub kind: Option<VehicleKind>,
    pub color_seed: Option<f64>,
    pub is_bus: bool,
}

#[derive(Clone, Debug)]
pub struct TrafficCar {
    /// Номер не меняется и не повторяется, у новых он больше.
    pub id: u32,
    /// Модель, у автобусов не важна.
    pub kind: VehicleKind,
    pub color_seed: f64,
    pub is_bus: bool,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub yaw: f64,
    pub pitch: f64,
    pub speed: f64,
    pub half_length: f64,
    pub half_width: f64,
    pub convoy: Option<ConvoyRole>,
    pub navigation: Navigation,
    pub route: Vec<PathId>,
    /// Расстояние от начала `route[0]`.
    pub route_distance: f64,
    /// Путь, на котором машина сейчас, и место на нём.
    pub path: PathId,
    pub at: f64,
    /// Номер дороги.
    pub road: usize,
    /// Направление, нет до первого шага.
    pub arc: Option<ArcId>,
    pub(in crate::traffic) grants: Vec<Grant>,
    pub(in crate::traffic) next_junction: Option<Junction>,
    pub waiting: Waiting,
    pub junction_wait_time: f64,
    pub stopped_time: f64,
    pub acceleration: f64,
    /// Решение водителя, нет: пора решать заново.
    pub(super) decided_acceleration: Option<f64>,
    pub speed_factor: f64,
    /// Каким был `speed_factor` до того, как машину замедлили ради кортежа.
    pub(in crate::traffic) saved_speed_factor: Option<f64>,
    /// Боковое смещение от полосы вправо.
    pub side_shift: f64,
    pub target_shift: f64,
    pub shift_speed: f64,
    pub lane_change: Option<LaneChange>,
    /// Раньше этого времени не перестраивается.
    pub(super) change_allowed_at: f64,
    /// Тело, каким его видят остальные в этот шаг.
    pub body: Option<Body>,
    /// Кто мешает впереди.
    pub blocker: Option<Body>,
    pub(super) detour: Option<Body>,
    pub(super) detour_time: f64,
    pub is_walker_ahead: bool,
    /// Когда последний раз уступила ждущему пешеходу.
    pub yielded_walker_at: f64,
    pub is_waiting_light: bool,
    /// Шаг, в котором машину последний раз посчитали: у новой его ещё не было.
    pub(super) counted_at: f64,
    pub bus_stop: Option<PlannedStop>,
    /// Стоянка на остановке: сколько осталось, меньше нуля: уже отъезжает.
    pub dwell_time: f64,
    pub(super) depart_delays: u32,
    pub(super) last_stop: Option<StopKey>,
    pub siren_yield: Option<SirenYield>,
    pub(in crate::traffic) is_jammed: bool,
    /// Маршрут некуда продолжить.
    pub is_route_final: bool,
    /// Доехала до конца маршрута.
    pub has_arrived: bool,
}

/// Половина длины кузова по модели.
fn half_length_of(kind: VehicleKind) -> f64 {
    use VehicleKind as Kind;
    match kind {
        Kind::Hatchback | Kind::Classic | Kind::CarSharing => 2.05,
        Kind::Van | Kind::Minibus | Kind::Ambulance => 2.8,
        Kind::PoliceVan | Kind::BoxyCrossover => 2.2,
        Kind::Wagon => 2.33,
        Kind::UtilityTruck | Kind::BoxTruck => 3.3,
        Kind::LargeSedan => 2.45,
        Kind::OldLargeSedan => 2.37,
        Kind::OldOffroader => 1.88,
        _ => 2.25,
    }
}

fn half_width_of(kind: VehicleKind) -> f64 {
    use VehicleKind as Kind;
    match kind {
        Kind::Van | Kind::Minibus | Kind::PoliceVan | Kind::Ambulance => 1.02,
        Kind::UtilityTruck | Kind::BoxTruck => 1.12,
        _ => 0.95,
    }
}

/// Точка маршрута на расстоянии `distance` от начала его первого пути.
pub fn route_point(streets: &Streets, route: &[PathId], mut distance: f64) -> PathPoint {
    let mut i = 0;
    while i + 1 < route.len() && distance > streets.path(route[i]).length {
        distance -= streets.path(route[i]).length;
        i += 1;
    }
    streets.path(route[i]).at(distance)
}

impl TrafficCar {
    pub(super) fn new(
        streets: &mut Streets,
        random: &mut dyn Random,
        choose_model: fn(f64) -> VehicleKind,
        path: PathId,
        at: f64,
        options: CarOptions,
    ) -> Self {
        let color_seed = options.color_seed.unwrap_or_else(|| random.unit());
        let kind = options.kind.unwrap_or_else(|| choose_model(color_seed));
        let mut car = Self {
            id: streets.graph.take_id(),
            kind,
            color_seed,
            is_bus: options.is_bus,
            x: 0.0,
            y: 0.0,
            z: 0.0,
            yaw: 0.0,
            pitch: 0.0,
            speed: 0.0,
            half_length: if options.is_bus { 5.8 } else { half_length_of(kind) },
            half_width: if options.is_bus { 1.27 } else { half_width_of(kind) },
            convoy: None,
            navigation: Navigation::Wander,
            route: vec![path],
            route_distance: at,
            path,
            at,
            road: streets.path(path).road,
            arc: None,
            grants: vec![],
            next_junction: None,
            waiting: Waiting::No,
            junction_wait_time: 0.0,
            stopped_time: 0.0,
            acceleration: 0.0,
            decided_acceleration: None,
            speed_factor: 0.86 + color_seed * 0.28,
            saved_speed_factor: None,
            side_shift: 0.0,
            target_shift: 0.0,
            shift_speed: 0.0,
            lane_change: None,
            change_allowed_at: f64::NEG_INFINITY,
            body: None,
            blocker: None,
            detour: None,
            detour_time: 0.0,
            is_walker_ahead: false,
            yielded_walker_at: 0.0,
            is_waiting_light: false,
            counted_at: 0.0,
            bus_stop: None,
            dwell_time: 0.0,
            depart_delays: 0,
            last_stop: None,
            siren_yield: None,
            is_jammed: false,
            is_route_final: false,
            has_arrived: false,
        };
        car.place(streets);
        car
    }

    pub fn is_in_motorcade(&self) -> bool {
        self.convoy.is_some()
    }

    /// Прибавка к размерам и весу в потоке, у обычных машин ноль.
    pub(super) fn bus_bonus(&self) -> f64 {
        if self.is_bus { 3.5 } else { 0.0 }
    }

    /// Номер полосы от правого края, меньше нуля: середина проезжей части.
    pub fn lane(&self, streets: &Streets) -> i32 {
        streets.path(self.path).lane
    }

    /// Какой по счёту путь маршрута машина проезжает.
    pub(super) fn route_index(&self) -> Option<usize> {
        self.index_of(self.path)
    }

    pub(super) fn index_of(&self, path: PathId) -> Option<usize> {
        self.route.iter().position(|&other| other == path)
    }

    /// Путь маршрута сразу после того, на котором машина сейчас.
    pub(super) fn following_path(&self) -> Option<PathId> {
        self.route.get(self.route_index().map_or(0, |index| index + 1)).copied()
    }

    /// Точка маршрута в `reach` метрах от машины.
    pub fn point_ahead(&self, streets: &Streets, reach: f64) -> PathPoint {
        route_point(streets, &self.route, self.route_distance + reach)
    }

    /// Ставит кузов на маршрут: передняя и задняя оси едут каждая по своей точке.
    pub(in crate::traffic) fn place(&mut self, streets: &Streets) {
        let half_base = if self.is_bus { 2.9 } else { 1.35 };
        let (front_at, rear_at) = (self.route_distance + half_base, self.route_distance - half_base);
        let front = route_point(streets, &self.route, front_at);
        let rear = route_point(streets, &self.route, rear_at);
        let (mut front_shift, mut rear_shift) = (self.side_shift, self.side_shift);
        if let Some(stop) = &self.bus_stop {
            front_shift += stop.shift_at(front_at);
            rear_shift += stop.shift_at(rear_at);
        }
        if self.shift_speed != 0.0 {
            let skew = clamp(self.shift_speed / max(self.speed, 1.2), -0.35, 0.35) * half_base;
            front_shift += skew;
            rear_shift -= skew;
        }
        let (front_x, front_y) = (front.x + front.dy * front_shift, front.y - front.dx * front_shift);
        let (rear_x, rear_y) = (rear.x + rear.dy * rear_shift, rear.y - rear.dx * rear_shift);
        self.x = (front_x + rear_x) / 2.0;
        self.y = (front_y + rear_y) / 2.0;
        self.yaw = atan2(front_x - rear_x, front_y - rear_y);
        self.z = (front.height + rear.height) / 2.0;
        self.pitch = atan2(front.height - rear.height, 2.0 * half_base);
    }

    /// Смещение по ходу перестроения, `false`: машина не перестраивается.
    fn follow_lane_change(&mut self, dt: f64) -> bool {
        let Some(change) = self.lane_change else { return false };
        if self.siren_yield.is_some() {
            self.lane_change = None;
            return false;
        }
        let offset = change.shift_at(self.route_distance);
        self.shift_speed = (offset - self.side_shift) / dt;
        self.side_shift = offset;
        if offset == 0.0 {
            self.lane_change = None;
        }
        true
    }

    /// Плавно сдвигает машину вбок к нужному смещению.
    fn shift_sideways(&mut self, dt: f64) {
        let max_step = max(self.speed * 0.2, if self.siren_yield.is_some() { 0.25 } else { 0.12 }) * dt;
        let step = clamp(self.target_shift - self.side_shift, -max_step, max_step);
        self.side_shift += step;
        self.shift_speed += (step / dt - self.shift_speed) * min(1.0, dt * 2.5);
        if step == 0.0 && self.shift_speed.abs() < 0.01 {
            self.shift_speed = 0.0;
        }
    }

    /// Убирает из маршрута пройденные пути.
    fn drop_passed_paths(&mut self, streets: &Streets) {
        while self.route.len() > 1 {
            let length = streets.path(self.route[0]).length;
            if self.route_distance - self.half_length - 5.0 <= length {
                break;
            }
            self.route_distance -= length;
            if let Some(stop) = &mut self.bus_stop {
                stop.distance -= length;
            }
            self.route.remove(0);
        }
    }

    /// Находит, на каком пути маршрута машина сейчас, и останавливает её в конце последнего.
    fn locate(&mut self, streets: &Streets) {
        let (mut along, mut i) = (self.route_distance, 0);
        while i + 1 < self.route.len() && along > streets.path(self.route[i]).length {
            along -= streets.path(self.route[i]).length;
            i += 1;
        }
        let path = streets.path(self.route[i]);
        (self.path, self.at) = (self.route[i], along);
        (self.road, self.arc) = (path.road, Some(path.arc));
        let end = path.length - self.half_length - 1.0;
        if self.is_route_final && i + 1 == self.route.len() && along > end {
            self.route_distance -= along - end;
            self.speed = 0.0;
            self.has_arrived = true;
        }
    }

    /// Продвигает машину по маршруту за шаг.
    pub(super) fn advance(&mut self, streets: &Streets, dt: f64) {
        self.route_distance += self.speed * dt;
        if !self.follow_lane_change(dt) && (self.side_shift != self.target_shift || self.shift_speed != 0.0) {
            self.shift_sideways(dt);
        }
        self.drop_passed_paths(streets);
        self.locate(streets);
        self.place(streets);
        if self.speed < 0.3 {
            self.stopped_time += dt;
            if self.next_junction.is_some() {
                self.junction_wait_time += dt;
            }
        } else if self.speed > 2.0 {
            self.stopped_time = 0.0;
            self.junction_wait_time = 0.0;
        }
    }
}
