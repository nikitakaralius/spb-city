use std::f64::consts::PI;

use shared::geometry::PropMesh;
use shared::js::{atan2, cos, max, min, or, sin};
use shared::math::length2;
use shared::random::Random;

use super::crowd::person::{People, Person, PersonId};
use crate::traffic::models::{TRAM_DOOR_WIDTH, TRAM_DOOR_Z};

/// Сиденья вагона: вбок и вдоль.
const SEATS: [[f64; 2]; 6] = [[0.34, -4.7], [-0.32, -2.2], [0.32, -1.1], [-0.32, 0.5], [0.34, 3.1], [-0.3, -5.3]];

/// Высота пола вагона над рельсами.
const FLOOR: f64 = 0.31;

/// Створка двери трамвая.
pub fn tram_door_leaf() -> PropMesh {
    const RED: [f64; 4] = [0.25, 0.018, 0.016, 0.451];
    const CREAM: [f64; 4] = [0.58, 0.52, 0.39, 0.451];
    const DARK: [f64; 4] = [0.05, 0.05, 0.055, 0.5];
    let width = TRAM_DOOR_WIDTH / 2.0 - 0.01;
    let mut m = PropMesh::default();
    m.block([0.0, 0.36, 0.0], [0.05, 0.92, width], RED);
    m.block([0.0, 2.3, 0.0], [0.05, 0.2, width], CREAM);
    for side in [-1.0, 1.0] {
        m.block([0.0, 1.28, side * (width / 2.0 - 0.045)], [0.05, 1.02, 0.09], CREAM);
    }
    m.block([0.0, 1.28, 0.0], [0.06, 0.04, width], DARK);
    m.block([-0.04, 1.05, 0.2], [0.03, 0.5, 0.03], DARK);
    m
}

/// Трамвай, каким его видят пассажиры.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PassengerTram {
    /// Свой номер, пока трамвай на линии.
    pub number: u64,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub speed: f64,
    /// Сколько ещё стоять на остановке, с.
    pub wait: f64,
    /// До игрока, м.
    pub distance: f64,
    /// Середины вагонов: x, y, курс. Нет, пока трамвай далеко.
    pub sections: Option<[[f64; 3]; 2]>,
    pub path_distance: f64,
    pub stop_distance: f64,
    pub stop_side_distance: f64,
    /// На этой остановке не сажает.
    pub skips_boarding: bool,
    pub color_seed: f64,
    pub is_chizhik: bool,
    pub door_openness: f64,
    pub hold_time: f64,
    /// Остановки, где люди уже расставлены ждать и выходить.
    pub boarding_stop: Option<f64>,
    pub alighting_stop: Option<f64>,
}

impl PassengerTram {
    /// Точка вагона: вдоль него и вбок от середины.
    fn car_point(&self, car: usize, along: f64, side: f64) -> Option<[f64; 3]> {
        let [x, y, yaw] = self.sections?[car];
        let (yaw_sin, yaw_cos) = (sin(yaw), cos(yaw));
        Some([x + yaw_sin * along + yaw_cos * side, y + yaw_cos * along - yaw_sin * side, yaw])
    }
}

/// Створка двери: место, курс, краска.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DoorLeaf {
    pub place: [f64; 3],
    pub yaw: f64,
    pub color_seed: f64,
}

/// Что пассажиру делать дальше.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trip {
    /// Ждёт на остановке.
    Waits,
    /// Идёт к двери.
    Boards,
    Rides,
    /// Внутри, собирается выйти.
    Exits,
    /// Сходит на остановку.
    StepsOff,
    WalksAway,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Passenger {
    pub id: PersonId,
    /// Номер трамвая.
    pub tram: u64,
    pub trip: Trip,
    /// Сколько секунд идёт поездка; меньше нуля: ещё пережидает остальных.
    elapsed: f64,
    car: usize,
    door_z: f64,
    check_timer: f64,
    exit_offset: f64,
    exit_point: [f64; 2],
    door_yaw: Option<f64>,
    seat: Option<usize>,
    /// Пауза перед посадкой, с.
    pause: Option<f64>,
    is_at_door: bool,
    walk_time: f64,
    direction: Option<f64>,
    ground: f64,
    turns: u32,
}

impl Passenger {
    pub fn elapsed(&self) -> f64 {
        self.elapsed
    }
}

/// Что пассажирам нужно знать о кадре.
pub struct TramMoment<'a> {
    pub dt: f64,
    pub player: [f64; 2],
    pub player_yaw: f64,
    /// Трамвай, в котором едет игрок.
    pub ridden: Option<u64>,
    /// Точка пути трамвая: его место в списке и сколько пройдено.
    pub path_point: &'a dyn Fn(usize, f64) -> [f64; 2],
    pub is_inside_building: &'a dyn Fn(f64, f64) -> bool,
    /// Высота земли под точкой, не выше заданной.
    pub ground: &'a dyn Fn(f64, f64, f64) -> Option<f64>,
}

/// Пассажиры трамваев: ждут, садятся, едут, выходят.
#[derive(Clone, Debug, Default)]
pub struct TramPassengers {
    list: Vec<Passenger>,
}

enum Move {
    Stays,
    Leaves,
    Heads([f64; 2]),
    /// В этом кадре больше ничего.
    Done,
}

impl TramPassengers {
    pub fn list(&self) -> &[Passenger] {
        &self.list
    }

    pub fn clear(&mut self, people: &mut People) {
        for passenger in self.list.drain(..) {
            people.remove(passenger.id);
        }
    }

    fn add(&mut self, people: &mut People, tram: u64, trip: Trip, place: [f64; 2], random: &mut dyn Random) -> &mut Passenger {
        let height_scale = 0.92 + random.unit() * 0.14;
        let person = Person { is_passenger: true, ..Person::new(random.unit(), height_scale) }.at(place[0], place[1], 0.0, 0.0);
        let car = (random.unit() * 2.0) as usize;
        let door_z = TRAM_DOOR_Z[(random.unit() * 2.0) as usize];
        let passenger = Passenger {
            id: people.add(person),
            tram,
            trip,
            elapsed: 0.0,
            car,
            door_z,
            check_timer: 0.0,
            exit_offset: 0.0,
            exit_point: [0.0; 2],
            door_yaw: None,
            seat: None,
            pause: None,
            is_at_door: false,
            walk_time: 0.0,
            direction: None,
            ground: 0.0,
            turns: 0,
        };
        self.list.push_mut(passenger)
    }

    /// Расставляет ждущих на остановке впереди.
    fn add_waiting(&mut self, people: &mut People, index: usize, tram: &PassengerTram, moment: &TramMoment<'_>, random: &mut dyn Random) {
        let count = (2.0 + random.unit() * 4.0) as i32;
        for _ in 0..count {
            let along = tram.stop_distance - 6.5 + (random.unit() - 0.6) * 9.0;
            let point = (moment.path_point)(index, along);
            let ahead = (moment.path_point)(index, along + 1.0);
            let span = or(length2(ahead[0] - point[0], ahead[1] - point[1]), 1.0);
            let normal = [(ahead[1] - point[1]) / span, -(ahead[0] - point[0]) / span];
            let mut offset = max(3.2, min(6.5, or(tram.stop_side_distance, 4.0))) + random.unit() * 1.1;
            let spot = loop {
                if offset <= 2.6 {
                    break None;
                }
                let [x, y] = [point[0] + normal[0] * offset, point[1] + normal[1] * offset];
                if !(moment.is_inside_building)(x, y) && (moment.ground)(x, y, tram.z + 2.0).is_some() {
                    break Some([x, y]);
                }
                offset -= 0.8;
            };
            let Some(spot) = spot else { continue };
            let yaw = atan2(-normal[0], -normal[1]) + (random.unit() - 0.5) * 1.4;
            let passenger = self.add(people, tram.number, Trip::Waits, spot, random);
            passenger.exit_offset = offset;
            if let Some(person) = people.get_mut(passenger.id) {
                person.yaw = Some(yaw);
            }
        }
    }

    /// Собирает тех, кто выйдет на этой остановке.
    fn add_alighting(&mut self, people: &mut People, tram: &PassengerTram, is_ridden: bool, random: &mut dyn Random) {
        if !is_ridden {
            for i in 0..(1.0 + random.unit() * 4.0) as i32 {
                let offset = max(3.4, min(7.0, or(tram.stop_side_distance, 4.5))) + random.unit() * 1.5;
                let passenger = self.add(people, tram.number, Trip::Exits, [0.0; 2], random);
                passenger.elapsed = f64::from(-i) * 0.8;
                passenger.exit_offset = offset;
            }
            return;
        }
        for rider in &mut self.list {
            if rider.trip == Trip::Rides && random.unit() < 0.5 {
                rider.trip = Trip::Exits;
                rider.elapsed = -random.unit() * 1.5;
                rider.exit_offset = 4.0 + random.unit() * 2.0;
            }
        }
    }

    /// Трамвай держит двери, пока кто-то входит или выходит.
    fn has_boarding(&self, people: &People, tram: &PassengerTram) -> bool {
        self.list.iter().filter(|passenger| passenger.tram == tram.number).any(|passenger| match passenger.trip {
            Trip::Boards => people.get(passenger.id).is_some_and(|person| length2(person.x - tram.x, person.y - tram.y) < 16.0),
            Trip::Exits => passenger.elapsed >= 0.0,
            _ => false,
        })
    }

    fn step_tram(&mut self, people: &mut People, index: usize, tram: &mut PassengerTram, moment: &TramMoment<'_>, random: &mut dyn Random) {
        if tram.sections.is_none() {
            return;
        }
        let dt = moment.dt;
        let is_stopped = tram.wait > 1.5 && tram.speed < 0.06;
        tram.door_openness = max(0.0, min(1.0, tram.door_openness + if is_stopped { dt / 0.9 } else { -dt / 0.9 }));
        if tram.distance >= 150.0 || self.list.len() > 34 {
            return;
        }
        let to_stop = tram.stop_distance - tram.path_distance;
        if !tram.skips_boarding && to_stop < 95.0 && to_stop > 8.0 && tram.boarding_stop != Some(tram.stop_distance) {
            tram.boarding_stop = Some(tram.stop_distance);
            self.add_waiting(people, index, tram, moment, random);
        }
        if is_stopped && tram.alighting_stop != Some(tram.stop_distance) {
            tram.alighting_stop = Some(tram.stop_distance);
            tram.hold_time = 0.0;
            self.add_alighting(people, tram, moment.ridden == Some(tram.number), random);
        }
        if tram.wait > 0.0 && tram.wait < 1.7 && tram.hold_time < 9.0 && self.has_boarding(people, tram) {
            tram.wait = 1.7;
            tram.hold_time += dt;
        }
    }

    fn free_seat(&self) -> Option<usize> {
        (0..SEATS.len()).find(|&seat| !self.list.iter().any(|other| other.trip == Trip::Rides && other.seat == Some(seat)))
    }

    /// Ждёт открытых дверей, потом идёт к ним.
    fn wait(
        passenger: &mut Passenger,
        person: &mut Person,
        tram: Option<&PassengerTram>,
        moment: &TramMoment<'_>,
        random: &mut dyn Random,
    ) {
        person.speed = 0.0;
        let Some(tram) = tram else {
            passenger.trip = Trip::WalksAway;
            return;
        };
        if tram.door_openness > 0.9 && tram.boarding_stop.is_some() && tram.wait > 0.0 {
            let pause = passenger.pause.unwrap_or_else(|| 0.9 + random.unit() * 1.6) - moment.dt;
            passenger.pause = Some(pause);
            if pause < 0.0 {
                passenger.trip = Trip::Boards;
                if moment.ridden == Some(tram.number) {
                    passenger.car = 0;
                }
            }
        } else if passenger.elapsed > 60.0 {
            passenger.trip = Trip::WalksAway;
        }
    }

    fn board(&self, passenger: &mut Passenger, person: &Person, tram: Option<&PassengerTram>, moment: &TramMoment<'_>) -> Move {
        let point = |side: f64| tram.and_then(|tram| tram.car_point(passenger.car, passenger.door_z, side));
        let is_shut = tram.is_none_or(|tram| tram.door_openness < 0.3 && tram.wait <= 0.0);
        let (Some(outside), Some(step), Some(inside), false) = (point(1.9), point(0.7), point(0.0), is_shut) else {
            passenger.trip = Trip::WalksAway;
            return Move::Done;
        };
        let (yaw_sin, yaw_cos) = (sin(inside[2]), cos(inside[2]));
        let (dx, dy) = (person.x - inside[0], person.y - inside[1]);
        if (dx * yaw_sin + dy * yaw_cos).abs() > 0.3 && !passenger.is_at_door {
            return Move::Heads([outside[0], outside[1]]);
        }
        passenger.is_at_door = true;
        if dx * yaw_cos - dy * yaw_sin >= 0.95 {
            return Move::Heads([step[0], step[1]]);
        }
        // в чужом трамвае пассажира больше не видно
        match self.free_seat().filter(|_| moment.ridden == Some(passenger.tram)) {
            Some(seat) => {
                passenger.trip = Trip::Rides;
                passenger.seat = Some(seat);
                Move::Done
            }
            None => Move::Leaves,
        }
    }

    fn ride(passenger: &Passenger, person: &mut Person, tram: Option<&PassengerTram>, moment: &TramMoment<'_>) -> Move {
        let tram = tram.filter(|tram| moment.ridden == Some(tram.number));
        let seat = passenger.seat.map(|seat| SEATS[seat]);
        let point = tram.zip(seat).and_then(|(tram, [side, along])| Some((tram, tram.car_point(0, along, side)?)));
        let Some((tram, [x, y, yaw])) = point else { return Move::Leaves };
        (person.x, person.y) = (x, y);
        person.yaw = Some(yaw + (person.seed - 0.5) * 2.4);
        person.z = tram.z + FLOOR;
        person.speed = 0.0;
        person.is_hidden = length2(x - moment.player[0], y - moment.player[1]) < 0.5;
        Move::Done
    }

    fn exit(passenger: &mut Passenger, person: &mut Person, tram: Option<&PassengerTram>, moment: &TramMoment<'_>) -> Move {
        let Some(tram) = tram else { return Move::Leaves };
        if moment.ridden == Some(tram.number) {
            passenger.car = 0;
        }
        let point = |side: f64| tram.car_point(passenger.car, passenger.door_z, side);
        let (Some([x, y, yaw]), Some([exit_x, exit_y, _])) = (point(0.7), point(passenger.exit_offset)) else { return Move::Leaves };
        if passenger.elapsed < 0.0 || tram.door_openness < 0.8 {
            person.is_hidden = passenger.seat.is_none();
            if tram.wait <= 0.0 {
                return Move::Leaves;
            }
            if let Some([x, y, _]) = passenger.seat.and_then(|seat| tram.car_point(0, SEATS[seat][1], SEATS[seat][0])) {
                (person.x, person.y) = (x, y);
            }
            return Move::Done;
        }
        person.is_hidden = false;
        (person.x, person.y, person.z) = (x, y, tram.z + FLOOR);
        person.yaw = Some(yaw + PI / 2.0);
        passenger.trip = Trip::StepsOff;
        passenger.seat = None;
        passenger.exit_point = [exit_x, exit_y];
        passenger.door_yaw = Some(yaw);
        Move::Done
    }

    fn walk_away(passenger: &mut Passenger, person: &Person, moment: &TramMoment<'_>, random: &mut dyn Random) -> Move {
        let direction = *passenger.direction.get_or_insert_with(|| {
            let along = passenger.door_yaw.unwrap_or(person.heading() + PI / 2.0);
            along + if random.unit() < 0.5 { PI } else { 0.0 }
        });
        passenger.walk_time += moment.dt;
        let (dx, dy) = (person.x - moment.player[0], person.y - moment.player[1]);
        let is_in_front = dx * sin(moment.player_yaw) + dy * cos(moment.player_yaw) > 0.0;
        if length2(dx, dy) > 90.0 || (passenger.walk_time > 12.0 && !is_in_front) || passenger.walk_time > 70.0 {
            return Move::Leaves;
        }
        Move::Heads([person.x + sin(direction) * 3.0, person.y + cos(direction) * 3.0])
    }

    /// Проверяет землю под ногами, у стены поворачивает. Отдаёт, есть ли ещё куда идти.
    fn check_ground(passenger: &mut Passenger, person: &Person, moment: &TramMoment<'_>) -> bool {
        passenger.check_timer -= moment.dt;
        if passenger.check_timer >= 0.0 {
            return true;
        }
        passenger.check_timer = 0.25;
        let ground = (moment.ground)(person.x, person.y, person.z + 1.6);
        passenger.ground = ground.unwrap_or(0.15) - 0.17;
        let direction = passenger.direction.unwrap_or(0.0);
        let is_wall = || (moment.is_inside_building)(person.x + sin(direction) * 1.2, person.y + cos(direction) * 1.2);
        if passenger.trip == Trip::WalksAway && (ground.is_none() || is_wall()) {
            passenger.turns += 1;
            if passenger.turns > 3 {
                return false;
            }
            let turn = PI * if passenger.turns % 2 == 1 { 1.0 } else { 0.5 };
            passenger.direction = passenger.direction.map(|direction| direction + turn);
        }
        true
    }

    /// Шаг одного пассажира. Отдаёт, остаётся ли он.
    fn step_passenger(
        &self,
        people: &mut People,
        passenger: &mut Passenger,
        trams: &[PassengerTram],
        moment: &TramMoment<'_>,
        random: &mut dyn Random,
    ) -> bool {
        let dt = moment.dt;
        let Some(person) = people.get_mut(passenger.id) else { return false };
        let tram = trams.iter().find(|tram| tram.number == passenger.tram && tram.sections.is_some());
        passenger.elapsed += dt;
        let next = match passenger.trip {
            Trip::Waits => {
                Self::wait(passenger, person, tram, moment, random);
                Move::Stays
            }
            Trip::Boards => self.board(passenger, person, tram, moment),
            Trip::Rides => Self::ride(passenger, person, tram, moment),
            Trip::Exits => Self::exit(passenger, person, tram, moment),
            Trip::StepsOff => {
                let [x, y] = passenger.exit_point;
                if length2(x - person.x, y - person.y) < 0.4 {
                    passenger.trip = Trip::WalksAway;
                }
                Move::Heads([x, y])
            }
            Trip::WalksAway => Self::walk_away(passenger, person, moment, random),
        };
        match next {
            Move::Leaves => return false,
            Move::Done => return true,
            Move::Stays => {}
            Move::Heads([x, y]) => {
                let (dx, dy) = (x - person.x, y - person.y);
                let distance = or(length2(dx, dy), 1.0);
                person.speed += (1.15 + person.seed * 0.35 - person.speed) * min(1.0, dt * 5.0);
                let step = min(distance, person.speed * dt);
                let heading = atan2(dx, dy);
                person.x += (dx / distance) * step;
                person.y += (dy / distance) * step;
                let yaw = person.heading();
                person.yaw = Some(yaw + atan2(sin(heading - yaw), cos(heading - yaw)) * min(1.0, dt * 7.0));
            }
        }
        if !Self::check_ground(passenger, person, moment) {
            return false;
        }
        let mut ground = passenger.ground;
        if matches!(passenger.trip, Trip::Boards | Trip::StepsOff)
            && let Some((tram, [x, y, yaw])) = tram.and_then(|tram| Some((tram, tram.car_point(passenger.car, passenger.door_z, 0.0)?)))
        {
            let sideways = (person.x - x) * cos(yaw) - (person.y - y) * sin(yaw);
            ground += (tram.z + FLOOR - ground) * max(0.0, min(1.0, (1.75 - sideways) / 0.6));
        }
        person.z += (ground - person.z) * min(1.0, dt * 10.0);
        true
    }

    /// Шаг всех пассажиров; трамваям ставит двери и время стоянки.
    pub fn step(&mut self, people: &mut People, trams: &mut [PassengerTram], moment: &TramMoment<'_>, random: &mut dyn Random) {
        for (index, tram) in trams.iter_mut().enumerate() {
            self.step_tram(people, index, tram, moment, random);
        }
        for i in (0..self.list.len()).rev() {
            let mut passenger = self.list[i];
            if self.step_passenger(people, &mut passenger, trams, moment, random) {
                self.list[i] = passenger;
            } else {
                people.remove(passenger.id);
                self.list.remove(i);
            }
        }
    }
}

/// Створки дверей ближних трамваев.
pub fn tram_door_leaves(trams: &[PassengerTram]) -> Vec<DoorLeaf> {
    let mut leaves = Vec::new();
    for tram in trams {
        if tram.distance > 260.0 || (tram.is_chizhik && tram.door_openness == 0.0) {
            continue;
        }
        let openness = tram.door_openness;
        let slide = openness * openness * (3.0 - 2.0 * openness) * (TRAM_DOOR_WIDTH / 2.0 - 0.04);
        for car in 0..2 {
            for door_z in TRAM_DOOR_Z {
                for side in [-1.0, 1.0] {
                    let along = door_z + side * (TRAM_DOOR_WIDTH / 4.0 + slide);
                    let Some([x, y, yaw]) = tram.car_point(car, along, 1.295 + if slide > 0.01 { 0.02 } else { 0.0 }) else { continue };
                    leaves.push(DoorLeaf { place: [x, y, tram.z + 0.06], yaw, color_seed: tram.color_seed });
                }
            }
        }
    }
    leaves
}
