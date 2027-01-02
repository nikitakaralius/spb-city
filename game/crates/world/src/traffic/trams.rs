//! Трамваи: выбор пути, остановки, светофоры, торможение перед препятствиями.

use std::collections::{HashMap, HashSet};

use shared::city::City;
use shared::js::{self, atan2, clamp, cos, max, min, sin};
use shared::math::{length2, lerp};
use shared::random::Random;
use shared::traffic::SignalPost;

use super::lights::{Light, light_at};

const TRAM_STOP: u8 = 2;
const TRAM_COUNT: usize = 7;

/// Где трамвай сейчас. Вагонов два, у каждого середина и курс.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TramPlace {
    pub x: f64,
    pub y: f64,
    pub heading: [f64; 2],
    /// До игрока.
    pub distance: f64,
    pub sections: [TramSection; 2],
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TramSection {
    pub x: f64,
    pub y: f64,
    pub yaw: f64,
}

/// Трамвай на линии.
#[derive(Clone, Debug)]
pub struct StreetTram {
    /// Номер не меняется, пока трамвай на линии.
    pub id: u32,
    /// Точки пути: x, y, расстояние от начала.
    path: Vec<[f64; 3]>,
    used: HashSet<usize>,
    last_track: usize,
    pub path_distance: f64,
    /// Место следующей остановки на пути.
    pub stop_distance: f64,
    /// На сколько метров правее пути стоит остановка.
    pub stop_side_distance: Option<f64>,
    /// Впереди остановки нет.
    pub has_no_stop: bool,
    pub speed: f64,
    /// Сколько секунд ещё стоять.
    pub wait: f64,
    pub color_seed: f64,
    /// Высота рельсов, неизвестна до первого шага.
    pub height: Option<f64>,
    /// Нет до первого шага.
    pub place: Option<TramPlace>,
    /// Двери: 0 закрыты, 1 открыты. Ими управляют пассажиры.
    pub door_openness: f64,
    /// Внутри игрок.
    pub has_player: bool,
    pub is_waiting_light: bool,
    /// Сколько метров до помехи на пути.
    pub block_distance: f64,
    prefers_straight: bool,
    block_check_timer: f64,
    signal_check_timer: f64,
    next_signal: Option<usize>,
    bell_pause: f64,
}

impl StreetTram {
    pub(super) fn new(id: u32, color_seed: f64, stop_distance: f64) -> Self {
        Self {
            id,
            path: vec![],
            used: HashSet::new(),
            last_track: 0,
            path_distance: 0.0,
            stop_distance,
            stop_side_distance: None,
            has_no_stop: false,
            speed: 0.0,
            wait: 0.0,
            color_seed,
            height: None,
            place: None,
            door_openness: 0.0,
            has_player: false,
            is_waiting_light: false,
            block_distance: f64::INFINITY,
            prefers_straight: false,
            block_check_timer: 0.0,
            signal_check_timer: 0.0,
            next_signal: None,
            bell_pause: 0.0,
        }
    }

    pub fn path_length(&self) -> f64 {
        self.path[self.path.len() - 1][2]
    }

    /// Точка пути в `distance` метрах от начала.
    pub fn point_at(&self, distance: f64) -> [f64; 2] {
        let (mut low, mut high) = (0, self.path.len() - 1);
        while high - low > 1 {
            let middle = (low + high) >> 1;
            if self.path[middle][2] <= distance {
                low = middle;
            } else {
                high = middle;
            }
        }
        let (before, after) = (self.path[low], self.path[high]);
        let t = clamp((distance - before[2]) / js::or(after[2] - before[2], 1.0), 0.0, 1.0);
        [lerp(before[0], after[0], t), lerp(before[1], after[1], t)]
    }

    fn append(&mut self, track_index: usize, track: &[f32]) {
        let skipped = usize::from(!self.path.is_empty());
        for point in track.as_chunks::<2>().0.iter().skip(skipped) {
            let (x, y) = (f64::from(point[0]), f64::from(point[1]));
            match self.path.last() {
                None => self.path.push([x, y, 0.0]),
                Some(&[last_x, last_y, along]) => {
                    let step = length2(x - last_x, y - last_y);
                    if step >= 0.05 {
                        self.path.push([x, y, along + step]);
                    }
                }
            }
        }
        self.last_track = track_index;
        self.used.insert(track_index);
    }

    /// Отметка пути, которая приходится на точку рельсов.
    fn distance_of(&self, at: [f64; 2]) -> Option<f64> {
        self.path.iter().rev().find(|point| length2(point[0] - at[0], point[1] - at[1]) < 0.3).map(|point| point[2])
    }

    fn compute_place(&self, player: [f64; 2]) -> TramPlace {
        let section = |index: f64| {
            let offset = index * 14.1;
            let front = self.point_at(max(0.0, self.path_distance - offset - 2.4));
            let rear = self.point_at(max(0.0, self.path_distance - offset - 10.6));
            TramSection { x: (front[0] + rear[0]) / 2.0, y: (front[1] + rear[1]) / 2.0, yaw: atan2(front[0] - rear[0], front[1] - rear[1]) }
        };
        let sections = [section(0.0), section(1.0)];
        let heading = [sin(sections[0].yaw), cos(sections[0].yaw)];
        let (x, y) = (sections[0].x + heading[0] * 4.0, sections[0].y + heading[1] * 4.0);
        TramPlace { x, y, heading, distance: length2(x - player[0], y - player[1]), sections }
    }
}

/// Звонок: при отправлении и помехе или о дверях на остановке, когда внутри игрок.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BellKind {
    Warning,
    Doors,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TramBell {
    pub tram: u32,
    pub kind: BellKind,
}

/// Что вокруг трамваев в этот шаг.
pub struct TramSurroundings<'a> {
    pub city: &'a City,
    pub player: [f64; 2],
    /// Игрок пешком и может оказаться на рельсах.
    pub is_player_in_the_way: bool,
    pub signals: &'a [SignalPost],
    /// Время светофоров.
    pub time: f64,
    /// Сколько метров до помехи перед трамваем: `CarTraffic::tram_block_distance`.
    pub block_distance: &'a dyn Fn(&StreetTram) -> f64,
    /// Свободно ли место от машин: `CarTraffic::is_spot_free`.
    pub is_free: &'a dyn Fn(f64, f64) -> bool,
    /// Высота земли в точке не выше заданной.
    pub ground_height: &'a mut dyn FnMut(f64, f64, f64) -> Option<f64>,
    pub random: &'a mut dyn Random,
}

fn track_start([x, y]: [f64; 2]) -> [i64; 2] {
    [x, y].map(|axis| js::round(axis) as i64)
}

fn stop_cell(x: f64, y: f64) -> [i32; 2] {
    [x, y].map(|axis| (axis / 20.0).floor() as i32)
}

fn track_point(track: &[f32], index: usize) -> [f64; 2] {
    [f64::from(track[index * 2]), f64::from(track[index * 2 + 1])]
}

/// Рельсы по началу отрезка и остановки по клеткам.
struct TramLines {
    tracks_by_start: HashMap<[i64; 2], Vec<usize>>,
    stops_by_cell: HashMap<[i32; 2], Vec<[f64; 2]>>,
}

impl TramLines {
    fn new(city: &City) -> Self {
        let mut tracks_by_start: HashMap<_, Vec<_>> = HashMap::new();
        for (index, track) in city.tram.iter().enumerate().filter(|(_, track)| track.len() >= 4) {
            tracks_by_start.entry(track_start(track_point(track, 0))).or_default().push(index);
        }
        let mut stops_by_cell: HashMap<_, Vec<_>> = HashMap::new();
        for stop in city.street_nodes.iter().filter(|node| node.kind == TRAM_STOP) {
            stops_by_cell.entry(stop_cell(stop.x, stop.y)).or_default().push([stop.x, stop.y]);
        }
        Self { tracks_by_start, stops_by_cell }
    }

    /// Следующий отрезок пути: чаще прямо, изредка на другую ветку.
    fn pick_next_track(&self, city: &City, tram: &StreetTram, prefers_straight: bool, random: &mut dyn Random) -> Option<usize> {
        let track = &city.tram[tram.last_track];
        let count = track.len() / 2;
        let (end, previous) = (track_point(track, count - 1), track_point(track, count - 2));
        let (dx, dy) = (end[0] - previous[0], end[1] - previous[1]);
        let length = js::or(length2(dx, dy), 1.0);
        let mut candidates: Vec<(f64, usize)> = vec![];
        for shift_x in [-1.0, 0.0, 1.0] {
            for shift_y in [-1.0, 0.0, 1.0] {
                for &index in self.tracks_by_start.get(&track_start([end[0] + shift_x, end[1] + shift_y])).into_iter().flatten() {
                    let (start, second) = (track_point(&city.tram[index], 0), track_point(&city.tram[index], 1));
                    if tram.used.contains(&index) || length2(start[0] - end[0], start[1] - end[1]) > 1.6 {
                        continue;
                    }
                    let (x, y) = (second[0] - start[0], second[1] - start[1]);
                    let alignment = (x * dx + y * dy) / length / js::or(length2(x, y), 1.0);
                    if alignment > 0.35 {
                        candidates.push((alignment, index));
                    }
                }
            }
        }
        if candidates.is_empty() {
            return None;
        }
        candidates.sort_by(|a, b| b.0.total_cmp(&a.0));
        let choice = if prefers_straight || random.unit() < 0.7 { 0 } else { (random.unit() * candidates.len() as f64) as usize };
        Some(candidates[choice].1)
    }

    fn extend_path(&self, city: &City, tram: &mut StreetTram, track: usize, random: &mut dyn Random) {
        tram.append(track, &city.tram[track]);
        for _ in 0..60 {
            if tram.path_length() >= 900.0 {
                break;
            }
            let Some(next) = self.pick_next_track(city, tram, tram.prefers_straight, random) else { break };
            tram.append(next, &city.tram[next]);
        }
    }

    fn find_next_stop(&self, tram: &mut StreetTram) {
        let search_end = min(tram.path_length() - 20.0, tram.path_distance + 620.0);
        let mut distance = tram.path_distance + 140.0;
        while distance < search_end {
            let (point, ahead) = (tram.point_at(distance), tram.point_at(distance + 2.0));
            let step = js::or(length2(ahead[0] - point[0], ahead[1] - point[1]), 1.0);
            let (dir_x, dir_y) = ((ahead[0] - point[0]) / step, (ahead[1] - point[1]) / step);
            for cell_x in [-20.0, 0.0, 20.0] {
                for cell_y in [-20.0, 0.0, 20.0] {
                    for stop in self.stops_by_cell.get(&stop_cell(point[0] + cell_x, point[1] + cell_y)).into_iter().flatten() {
                        let (dx, dy) = (stop[0] - point[0], stop[1] - point[1]);
                        let along = dx * dir_x + dy * dir_y;
                        let across = dx * dir_y - dy * dir_x;
                        if along.abs() < 2.6 && across > -2.0 && across < 13.0 {
                            tram.has_no_stop = false;
                            tram.stop_side_distance = Some(across);
                            tram.stop_distance = distance + 3.0;
                            return;
                        }
                    }
                }
            }
            distance += 5.0;
        }
        tram.has_no_stop = true;
        tram.stop_distance = max(search_end - 140.0, tram.path_distance + 60.0);
    }
}

/// Все трамваи вокруг игрока.
pub struct StreetTrams {
    pub trams: Vec<StreetTram>,
    lines: TramLines,
    is_warm: bool,
    spawn_timer: f64,
    next_id: u32,
}

impl StreetTrams {
    pub fn new(city: &City) -> Self {
        Self { trams: vec![], lines: TramLines::new(city), is_warm: false, spawn_timer: 0.0, next_id: 1 }
    }

    pub fn get(&self, id: u32) -> Option<&StreetTram> {
        self.trams.iter().find(|tram| tram.id == id)
    }

    pub fn get_mut(&mut self, id: u32) -> Option<&mut StreetTram> {
        self.trams.iter_mut().find(|tram| tram.id == id)
    }

    fn take_id(&mut self) -> u32 {
        self.next_id += 1;
        self.next_id - 1
    }

    fn spawn(&mut self, around: &mut TramSurroundings<'_>) {
        let keeps_away = self.is_warm;
        for _ in 0..6 {
            let track_index = (around.random.unit() * around.city.tram.len() as f64) as usize;
            let Some(track) = around.city.tram.get(track_index) else { continue };
            let point = (around.random.unit() * (track.len() / 2) as f64) as usize;
            let start = track_point(track, point);
            let distance = length2(start[0] - around.player[0], start[1] - around.player[1]);
            if distance > 620.0 || (keeps_away && distance < 260.0) || track.len() < 4 {
                continue;
            }
            let stop_distance = 300.0 + around.random.unit() * 300.0;
            let mut tram = StreetTram { speed: 6.0, ..StreetTram::new(0, around.random.unit(), stop_distance) };
            self.lines.extend_path(around.city, &mut tram, track_index, around.random);
            if tram.path_length() < 90.0 {
                continue;
            }
            tram.path_distance = clamp(tram.distance_of(start).unwrap_or(0.0), 30.0, tram.path_length() - 40.0);
            let position = tram.point_at(tram.path_distance);
            let is_near =
                |other: &StreetTram| other.place.is_some_and(|place| length2(place.x - position[0], place.y - position[1]) < 60.0);
            let is_taken = |offset: f64| {
                let [x, y] = tram.point_at(max(0.0, tram.path_distance + offset));
                !(around.is_free)(x, y)
            };
            if !self.trams.iter().any(is_near) && ![12.0, 0.0, -12.0, -24.0].into_iter().any(is_taken) {
                tram.id = self.take_id();
                self.trams.push(tram);
                return;
            }
        }
    }

    /// Подаёт трамвай к точке и отвечает его номером.
    pub fn call(&mut self, city: &City, [x, y]: [f64; 2], heading: f64, random: &mut dyn Random) -> Option<u32> {
        let mut best_distance = 1e9;
        let mut best = None;
        for (index, track) in city.tram.iter().enumerate() {
            for i in 1..track.len() / 2 {
                let (a, b) = (track_point(track, i - 1), track_point(track, i));
                let distance = length2(a[0] - x, a[1] - y);
                if !(distance > best_distance || cos(atan2(b[0] - a[0], b[1] - a[1]) - heading) < 0.7) {
                    best_distance = distance;
                    best = Some((index, a));
                }
            }
        }
        let (track, start) = best?;
        let id = self.take_id();
        let mut tram = StreetTram { wait: 3.0, prefers_straight: true, ..StreetTram::new(id, random.unit(), 420.0) };
        self.lines.extend_path(city, &mut tram, track, random);
        tram.path_distance = max(30.0, tram.distance_of(start).unwrap_or(30.0));
        self.lines.find_next_stop(&mut tram);
        self.trams.retain(|other| other.place.is_some_and(|place| length2(place.x - x, place.y - y) >= 70.0));
        self.trams.push(tram);
        Some(id)
    }

    /// Шаг всех трамваев, отвечает звонками.
    pub fn step(&mut self, dt: f64, around: &mut TramSurroundings<'_>) -> Vec<TramBell> {
        self.spawn_timer -= if self.is_warm { dt } else { 0.0 };
        if !self.is_warm || self.spawn_timer < 0.0 {
            self.spawn_timer = 0.33;
            let mut attempts = 0;
            while self.trams.len() < TRAM_COUNT {
                attempts += 1;
                if attempts > if self.is_warm { 1 } else { 3 } {
                    break;
                }
                self.spawn(around);
            }
            if self.trams.len() > 4 || attempts > 2 {
                self.is_warm = true;
            }
        }
        let mut bells = vec![];
        for index in (0..self.trams.len()).rev() {
            let mut target_speed = self.pace_by_stops(index, dt, &mut bells);
            target_speed = self.pace_by_obstacles(index, dt, target_speed, around, &mut bells);
            target_speed = self.trams[index].pace_by_signals(dt, target_speed, around);
            if !self.advance(index, dt, target_speed, around) {
                self.trams.remove(index);
            }
        }
        bells
    }

    fn pace_by_stops(&mut self, index: usize, dt: f64, bells: &mut Vec<TramBell>) -> f64 {
        let tram = &mut self.trams[index];
        let mut target_speed: f64 = 9.5;
        if tram.wait > 0.0 {
            tram.wait -= dt;
            target_speed = 0.0;
            if tram.wait <= 0.0 && tram.place.is_some_and(|place| place.distance < 160.0) {
                bells.push(TramBell { tram: tram.id, kind: BellKind::Warning });
            }
        } else if tram.path_distance > tram.stop_distance {
            let has_arrived = !tram.has_no_stop;
            self.lines.find_next_stop(tram);
            if has_arrived {
                tram.wait = if tram.has_player { 6.0 } else { 9.0 };
                if tram.has_player {
                    bells.push(TramBell { tram: tram.id, kind: BellKind::Doors });
                }
            }
        }
        let to_stop = tram.stop_distance - tram.path_distance;
        if !tram.has_no_stop && to_stop < 26.0 {
            target_speed = min(target_speed, 1.5 + to_stop * 0.32);
        }
        target_speed
    }

    fn pace_by_obstacles(
        &mut self,
        index: usize,
        dt: f64,
        mut target_speed: f64,
        around: &TramSurroundings<'_>,
        bells: &mut Vec<TramBell>,
    ) -> f64 {
        let Some(place) = self.trams[index].place else {
            self.trams[index].bell_pause -= dt;
            return target_speed;
        };
        // насколько точка впереди и насколько сбоку
        let relative = |x: f64, y: f64| {
            let (dx, dy) = (x - place.x, y - place.y);
            (dx * place.heading[0] + dy * place.heading[1], (dx * place.heading[1] - dy * place.heading[0]).abs())
        };
        if around.is_player_in_the_way {
            let (ahead, side) = relative(around.player[0], around.player[1]);
            if ahead > 0.0 && ahead < 16.0 && side < 1.9 {
                target_speed = 0.0;
                let tram = &mut self.trams[index];
                if tram.bell_pause <= 0.0 {
                    bells.push(TramBell { tram: tram.id, kind: BellKind::Warning });
                    tram.bell_pause = 2.2;
                }
            }
        }
        self.trams[index].bell_pause -= dt;
        for (other, tram) in self.trams.iter().enumerate() {
            if let Some(there) = tram.place.filter(|_| other != index) {
                let (ahead, side) = relative(there.x, there.y);
                if ahead > 0.0 && ahead < 44.0 && side < 1.6 {
                    target_speed = 0.0;
                }
            }
        }
        let tram = &mut self.trams[index];
        tram.block_check_timer -= dt;
        if tram.block_check_timer < 0.0 {
            tram.block_check_timer = 0.15;
            tram.block_distance = (around.block_distance)(tram);
        } else {
            tram.block_distance -= tram.speed * dt;
        }
        if tram.block_distance < 60.0 {
            target_speed = min(target_speed, (3.4 * max(0.0, tram.block_distance - 3.5)).sqrt());
        }
        target_speed
    }

    /// Двигает трамвай, `false`: его пора убрать.
    fn advance(&mut self, index: usize, dt: f64, target_speed: f64, around: &mut TramSurroundings<'_>) -> bool {
        let tram = &mut self.trams[index];
        let braking = if tram.is_waiting_light || tram.block_distance < 9.0 { -4.6 } else { -3.5 };
        tram.speed = max(0.0, tram.speed + clamp(target_speed - tram.speed, braking * dt, 1.1 * dt));
        tram.path_distance += tram.speed * dt;
        let tram = &self.trams[index];
        if tram.path_distance > tram.path_length() - 60.0 {
            match self.lines.pick_next_track(around.city, tram, tram.prefers_straight, around.random) {
                Some(next) => self.trams[index].append(next, &around.city.tram[next]),
                None if tram.path_distance > tram.path_length() - 2.0 => return false,
                None => {}
            }
        }
        let tram = &mut self.trams[index];
        let place = tram.compute_place(around.player);
        let front = place.sections[0];
        let ground = (around.ground_height)(front.x, front.y, tram.height.unwrap_or(10.0) + 1.5);
        tram.height = Some(match tram.height {
            None => ground.unwrap_or(0.0),
            Some(height) => lerp(height, ground.unwrap_or(height), min(1.0, dt * 3.0)),
        });
        tram.place = Some(place);
        place.distance <= 760.0
    }
}

impl StreetTram {
    fn pace_by_signals(&mut self, dt: f64, target_speed: f64, around: &TramSurroundings<'_>) -> f64 {
        self.is_waiting_light = false;
        let Some(place) = self.place else { return target_speed };
        self.signal_check_timer -= dt;
        if self.signal_check_timer < 0.0 {
            self.signal_check_timer = 0.25;
            self.next_signal = find_signal_ahead(&place, around.signals);
        }
        let Some(signal) = self.next_signal.map(|index| &around.signals[index]) else { return target_speed };
        let to_line = (signal.x - place.x) * signal.direction[0] + (signal.y - place.y) * signal.direction[1] - 1.2;
        let light = light_at(around.time, signal.phase);
        let braking = if light == Light::Yellow { 3.0 } else { 4.6 };
        if to_line <= -1.5 || light == Light::Green || self.speed * self.speed >= 2.0 * braking * max(0.12, to_line) {
            return target_speed;
        }
        self.is_waiting_light = to_line < 20.0;
        min(target_speed, if to_line < 0.5 { 0.0 } else { (4.0 * to_line).sqrt() })
    }
}

fn find_signal_ahead(place: &TramPlace, signals: &[SignalPost]) -> Option<usize> {
    let mut nearest = 52.0;
    let mut found = None;
    for (index, signal) in signals.iter().enumerate() {
        let (dx, dy) = (signal.x - place.x, signal.y - place.y);
        let [x, y] = signal.direction;
        if dx.abs() > 52.0 || dy.abs() > 52.0 || x * place.heading[0] + y * place.heading[1] < 0.86 {
            continue;
        }
        let to_line = dx * x + dy * y;
        if to_line > -0.8 && to_line < nearest && (dx * y - dy * x).abs() < signal.side + 5.0 {
            nearest = to_line;
            found = Some(index);
        }
    }
    found
}

/// Рельсы по клеткам: чтобы быстро узнать, стоит ли точка на путях.
pub struct TramRails {
    cells: HashMap<[i32; 2], Vec<[f64; 4]>>,
}

impl TramRails {
    fn cell(x: f64, y: f64) -> [i32; 2] {
        [x, y].map(|axis| (axis / 12.0).floor() as i32)
    }

    pub fn new(city: &City) -> Self {
        let mut cells: HashMap<_, Vec<_>> = HashMap::new();
        for track in &city.tram {
            for i in 1..track.len() / 2 {
                let (a, b) = (track_point(track, i - 1), track_point(track, i));
                let segment = [a[0], a[1], b[0] - a[0], b[1] - a[1]];
                let steps = js::or((length2(segment[2], segment[3]) / 8.0).ceil(), 1.0);
                let mut last = None;
                for step in 0..=steps as u32 {
                    let step = f64::from(step);
                    let cell = Self::cell(segment[0] + (segment[2] * step) / steps, segment[1] + (segment[3] * step) / steps);
                    if last != Some(cell) {
                        last = Some(cell);
                        cells.entry(cell).or_default().push(segment);
                    }
                }
            }
        }
        Self { cells }
    }

    /// Точка ближе 2,7 метра к рельсам.
    pub fn is_on_rails(&self, x: f64, y: f64) -> bool {
        let [column, row] = Self::cell(x, y);
        let is_near = |[start_x, start_y, dx, dy]: &[f64; 4]| {
            let t = clamp(((x - start_x) * dx + (y - start_y) * dy) / (dx * dx + dy * dy + 1e-9), 0.0, 1.0);
            length2(start_x + dx * t - x, start_y + dy * t - y) < 2.7
        };
        (column - 1..=column + 1)
            .flat_map(|column| (row - 1..=row + 1).map(move |row| [column, row]))
            .filter_map(|cell| self.cells.get(&cell))
            .any(|segments| segments.iter().any(is_near))
    }
}
