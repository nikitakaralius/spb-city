//! Суда на воде: появляются вокруг игрока, сами выбирают курс и обходят берега, мосты и друг друга.

use shared::js::{atan2, clamp, cos, max, min, sin};
use shared::math::length2;
use shared::random::Random;

use super::models::VehicleKind;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ShipKind {
    Excursion,
    Cruise,
    Hydrofoil,
    Tugboat,
    Barge,
    Sailboat,
    Rowboat,
}

/// Размеры и ход судна.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShipSpec {
    pub hull_length: f64,
    pub half_width: f64,
    pub cruise_speed: f64,
    pub turn_rate: f64,
    /// На сколько метров смотрит вперёд.
    pub look: f64,
}

impl ShipKind {
    pub const ALL: [Self; 7] = [Self::Excursion, Self::Cruise, Self::Hydrofoil, Self::Tugboat, Self::Barge, Self::Sailboat, Self::Rowboat];

    pub const fn spec(self) -> ShipSpec {
        let [hull_length, half_width, cruise_speed, turn_rate, look] = match self {
            Self::Excursion => [16.0, 2.0, 4.4, 0.42, 30.0],
            Self::Cruise => [36.0, 3.3, 5.0, 0.13, 90.0],
            Self::Hydrofoil => [34.0, 3.4, 14.5, 0.2, 210.0],
            Self::Tugboat => [19.0, 3.0, 4.6, 0.28, 50.0],
            Self::Barge => [66.0, 4.7, 2.6, 0.06, 130.0],
            Self::Sailboat => [10.6, 1.6, 3.2, 0.2, 70.0],
            Self::Rowboat => [5.9, 0.9, 1.5, 0.35, 26.0],
        };
        ShipSpec { hull_length, half_width, cruise_speed, turn_rate, look }
    }

    /// Модель судна.
    pub const fn model(self) -> VehicleKind {
        match self {
            Self::Excursion => VehicleKind::ExcursionBoat,
            Self::Cruise => VehicleKind::CruiseShip,
            Self::Hydrofoil => VehicleKind::Hydrofoil,
            Self::Tugboat => VehicleKind::Tugboat,
            Self::Barge => VehicleKind::SandBarge,
            Self::Sailboat => VehicleKind::Sailboat,
            Self::Rowboat => VehicleKind::Rowboat,
        }
    }

    /// Сколько таких бывает на воде сразу.
    const fn limit(self) -> usize {
        match self {
            Self::Excursion => 7,
            Self::Cruise => 3,
            Self::Hydrofoil | Self::Tugboat => 2,
            Self::Barge => 1,
            Self::Sailboat | Self::Rowboat => 6,
        }
    }

    /// С мачтой или вёслами под мост не ходят.
    const fn avoids_bridges(self) -> bool {
        matches!(self, Self::Sailboat | Self::Rowboat)
    }
}

/// Судно на воде или у причала: у стоящего нет хода и цели.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ship {
    pub x: f64,
    pub y: f64,
    pub heading: f64,
    pub kind: ShipKind,
    pub speed: f64,
    pub color_seed: f64,
    pub roll: f64,
    pub oar_phase: f64,
    target_heading: f64,
    target_speed: f64,
    course_timer: f64,
    /// Сколько секунд стоит, уткнувшись в берег.
    aground: f64,
    pond: Option<usize>,
}

/// Где можно прокатиться на лодке: центр, радиус, сколько лодок.
struct Pond {
    at: [f64; 2],
    radius: f64,
    boats: usize,
}

const PONDS: [Pond; 3] = [
    Pond { at: [-370.0, 565.0], radius: 140.0, boats: 2 },
    Pond { at: [-3990.0, 4400.0], radius: 130.0, boats: 3 },
    Pond { at: [-2370.0, 4400.0], radius: 90.0, boats: 2 },
];

/// Сюда суда не заводим: x, y, радиус.
const EXCLUSION_ZONES: [[f64; 3]; 3] = [[620.0, -7880.0, 560.0], [3310.0, 810.0, 210.0], [360.0, -1730.0, 190.0]];

/// Причалы города: к ним суда ставят при запуске.
pub const BERTHS: [([f64; 2], ShipKind); 14] = [
    ([-40.0, 190.0], ShipKind::Hydrofoil),
    ([-120.0, 185.0], ShipKind::Cruise),
    ([210.0, 250.0], ShipKind::Cruise),
    ([-420.0, 120.0], ShipKind::Cruise),
    ([-560.0, 60.0], ShipKind::Hydrofoil),
    ([420.0, 320.0], ShipKind::Excursion),
    ([-700.0, 250.0], ShipKind::Tugboat),
    ([-1400.0, -250.0], ShipKind::Cruise),
    ([-4500.0, 2950.0], ShipKind::Sailboat),
    ([-4530.0, 2990.0], ShipKind::Sailboat),
    ([-4560.0, 2960.0], ShipKind::Sailboat),
    ([-4590.0, 2930.0], ShipKind::Sailboat),
    ([-4480.0, 3020.0], ShipKind::Sailboat),
    ([-4620.0, 2900.0], ShipKind::Sailboat),
];

/// Вода и мосты, какими их видит капитан.
#[derive(Clone, Copy)]
pub struct Waters<'a> {
    pub is_water: &'a dyn Fn(f64, f64) -> bool,
    pub is_bridge: &'a dyn Fn(f64, f64) -> bool,
}

impl Waters<'_> {
    fn is_water(&self, x: f64, y: f64) -> bool {
        (self.is_water)(x, y)
    }

    /// Сколько метров по курсу судно пройдёт, не задев берег.
    fn clear_distance(&self, x: f64, y: f64, heading: f64, kind: ShipKind) -> f64 {
        let spec = kind.spec();
        let (step, start) = if kind == ShipKind::Excursion { (5.0, 4.0) } else { (9.0, spec.hull_length * 0.4) };
        let margin = spec.half_width + 0.8;
        let mut distance = start;
        while distance < spec.look {
            let (px, py) = (x + sin(heading) * distance, y + cos(heading) * distance);
            let (side_x, side_y) = (cos(heading) * margin, sin(heading) * margin);
            let is_free = self.is_water(px + side_x, py - side_y) && self.is_water(px - side_x, py + side_y);
            if !is_free || (kind.avoids_bridges() && (self.is_bridge)(px, py)) {
                break;
            }
            distance += step;
        }
        distance
    }

    /// Можно ли уйти отсюда по воде дальше 180 метров: в луже судно ни к чему.
    fn leads_far_away(&self, x: f64, y: f64, heading: f64) -> bool {
        [0.0, 3.1416].into_iter().any(|turn| {
            let (mut px, mut py, mut course) = (x, y, heading + turn);
            for _ in 0..12 {
                let (mut best, mut best_course) = (0.0, course);
                for offset in [0.0f64, 0.35, -0.35, 0.8, -0.8, 1.3, -1.3] {
                    let score = self.clear_distance(px, py, course + offset, ShipKind::Excursion) - offset.abs() * 2.0;
                    if score > best {
                        (best, best_course) = (score, course + offset);
                    }
                }
                if best < 9.0 {
                    return false;
                }
                course = best_course;
                px += sin(course) * min(best - 4.0, 20.0);
                py += cos(course) * min(best - 4.0, 20.0);
                if length2(px - x, py - y) > 180.0 {
                    return true;
                }
            }
            false
        })
    }

    fn water_distance(&self, x: f64, y: f64, heading: f64, limit: f64) -> f64 {
        let mut distance = 0.0;
        while distance < limit && self.is_water(x + sin(heading) * distance, y + cos(heading) * distance) {
            distance += 10.0;
        }
        distance
    }

    fn has_bridge_nearby(&self, x: f64, y: f64) -> bool {
        (0..8).any(|i| {
            let angle = f64::from(i) * 0.785;
            (3..=21).any(|step| {
                let distance = f64::from(step) * 20.0;
                (self.is_bridge)(x + sin(angle) * distance, y + cos(angle) * distance)
            })
        })
    }

    /// Какому судну тут место: в канале прогулочному, на большой воде без мостов парусу.
    fn choose_kind(&self, [x, y]: [f64; 2], heading: f64, is_icy: bool, random: &mut dyn Random) -> Option<ShipKind> {
        let left = self.water_distance(x, y, heading + 1.571, 130.0);
        let right = self.water_distance(x, y, heading - 1.571, 130.0);
        let width = left + right;
        if is_icy {
            return (width > 60.0).then_some(ShipKind::Tugboat);
        }
        if width < 60.0 || min(left, right) < 18.0 {
            return Some(ShipKind::Excursion);
        }
        let is_open = !self.has_bridge_nearby(x, y) && width > 200.0;
        let roll = random.unit();
        let chances: &[(f64, ShipKind)] = if is_open {
            &[(0.6, ShipKind::Sailboat), (0.75, ShipKind::Hydrofoil), (0.88, ShipKind::Barge), (1.0, ShipKind::Cruise)]
        } else if width > 110.0 {
            &[
                (0.2, ShipKind::Excursion),
                (0.5, ShipKind::Cruise),
                (0.72, ShipKind::Hydrofoil),
                (0.84, ShipKind::Tugboat),
                (1.0, ShipKind::Barge),
            ]
        } else {
            &[(0.6, ShipKind::Excursion), (1.0, ShipKind::Cruise)]
        };
        chances.iter().find(|(chance, _)| roll < *chance).map(|(_, kind)| *kind)
    }

    /// Куда от точки у берега уходит вода, единичный вектор.
    fn open_side(&self, x: f64, y: f64) -> Option<[f64; 2]> {
        let (mut sum_x, mut sum_y) = (0.0, 0.0);
        for i in 0..24 {
            let angle = f64::from(i) * 0.2618;
            if self.is_water(x + sin(angle) * 14.0, y + cos(angle) * 14.0) {
                sum_x += sin(angle);
                sum_y += cos(angle);
            }
        }
        let length = length2(sum_x, sum_y);
        (length >= 2.0).then_some([sum_x / length, sum_y / length])
    }

    /// Место у берега, где судно помещается бортом к причалу.
    fn find_berth(&self, [x, y]: [f64; 2], kind: ShipKind) -> Option<([f64; 2], f64)> {
        let spec = kind.spec();
        for ring in 0..23 {
            let radius = f64::from(ring) * 4.0;
            for i in 0..16 {
                let angle = f64::from(i) * 0.3927;
                let (px, py) = (x + sin(angle) * radius, y + cos(angle) * radius);
                if !self.is_water(px, py) {
                    continue;
                }
                let Some([out_x, out_y]) = self.open_side(px, py) else { continue };
                let away = atan2(out_x, out_y);
                if kind != ShipKind::Excursion && self.water_distance(px, py, away, 70.0) < 50.0 {
                    continue;
                }
                let heading = away + 1.5708;
                let margin = spec.half_width + 0.5;
                let fits = |mx: f64, my: f64| {
                    (-4..=4).all(|quarter| {
                        let along = f64::from(quarter) * 0.25;
                        self.is_water(
                            mx + ((sin(heading) * spec.hull_length) / 2.0) * along - out_x * margin,
                            my + ((cos(heading) * spec.hull_length) / 2.0) * along - out_y * margin,
                        )
                    })
                };
                let mut places = (0..52).map(|step| f64::from(step) * 0.5).map(|offset| [px + out_x * offset, py + out_y * offset]);
                if let Some(place) = places.find(|[mx, my]| fits(*mx, *my)) {
                    return Some((place, heading));
                }
            }
        }
        None
    }
}

/// Суда на ходу и у причалов.
#[derive(Clone, Debug, Default)]
pub struct ShipTraffic {
    pub ships: Vec<Ship>,
    pub moored: Vec<Ship>,
    /// На воде лёд: ходят только буксиры и баржи.
    pub is_icy: bool,
    /// Круг, где судов не заводить: x, y, радиус.
    pub kept_clear: Option<[f64; 3]>,
    is_warm: bool,
    elapsed: f64,
}

impl ShipTraffic {
    /// Ставит судно к ближайшему берегу.
    pub fn berth(&mut self, at: [f64; 2], kind: ShipKind, waters: Waters<'_>, random: &mut dyn Random) -> bool {
        let Some(([x, y], heading)) = waters.find_berth(at, kind) else { return false };
        self.moored.push(Ship { speed: 0.0, ..new_ship([x, y], heading, kind, random.unit()) });
        true
    }

    /// Расставляет суда по причалам города.
    pub fn berth_all(&mut self, waters: Waters<'_>, random: &mut dyn Random) {
        for (at, kind) in BERTHS {
            self.berth(at, kind, waters, random);
        }
    }

    fn is_kept_clear(&self, [x, y]: [f64; 2], margin: f64) -> bool {
        self.kept_clear.is_some_and(|[center_x, center_y, radius]| length2(x - center_x, y - center_y) < radius + margin)
    }

    fn rowboats(&self) -> usize {
        self.ships.iter().filter(|ship| ship.kind == ShipKind::Rowboat).count()
    }

    fn spawn_rowboats(&mut self, player: [f64; 2], waters: Waters<'_>, random: &mut dyn Random) {
        if self.is_icy {
            return;
        }
        for (index, pond) in PONDS.iter().enumerate() {
            if length2(pond.at[0] - player[0], pond.at[1] - player[1]) > 620.0 + pond.radius
                || self.is_kept_clear(pond.at, pond.radius)
                || self.ships.iter().filter(|ship| ship.pond == Some(index)).count() >= pond.boats
            {
                continue;
            }
            let angle = random.unit() * 6.283;
            let radius = random.unit() * pond.radius;
            let (x, y) = (pond.at[0] + sin(angle) * radius, pond.at[1] + cos(angle) * radius);
            let is_taken = |ship: &Ship| length2(ship.x - x, ship.y - y) < 20.0 + ship.kind.spec().hull_length;
            if (self.is_warm && length2(x - player[0], y - player[1]) < 90.0) || (waters.is_bridge)(x, y) || self.ships.iter().any(is_taken)
            {
                continue;
            }
            let is_open = (0..8).map(|i| f64::from(i) * 0.785).all(|angle| waters.is_water(x + sin(angle) * 13.0, y + cos(angle) * 13.0));
            if is_open {
                let heading = random.unit() * 6.283;
                let color_seed = random.unit();
                let oar_phase = random.unit() * 9.0;
                let ship = new_ship([x, y], heading, ShipKind::Rowboat, color_seed);
                self.ships.push(Ship { speed: 1.0, oar_phase, pond: Some(index), ..ship });
            }
        }
    }

    fn try_spawn(&mut self, player: [f64; 2], waters: Waters<'_>, random: &mut dyn Random) {
        let angle = random.unit() * 6.283;
        let distance = if self.is_warm { 200.0 } else { 40.0 } + random.unit() * 500.0;
        let (x, y) = (player[0] + sin(angle) * distance, player[1] + cos(angle) * distance);
        if (0..6).map(|i| f64::from(i) * 1.05).any(|angle| !waters.is_water(x + cos(angle) * 7.0, y + sin(angle) * 7.0)) {
            return;
        }
        let (mut longest, mut heading) = (0.0, 0.0);
        for course in (0..12).map(|i| f64::from(i) * 0.5236) {
            let free = waters.water_distance(x, y, course, 90.0);
            if free > longest {
                (longest, heading) = (free, course);
            }
        }
        if longest < 18.0
            || length2(x, y - 800.0) > 9000.0
            || EXCLUSION_ZONES.iter().any(|zone| length2(x - zone[0], y - zone[1]) < zone[2])
            || !waters.leads_far_away(x, y, heading)
            || self.is_kept_clear([x, y], 0.0)
        {
            return;
        }
        let Some(kind) = waters.choose_kind([x, y], heading, self.is_icy, random) else { return };
        let spec = kind.spec();
        let is_crowded = |ship: &Ship| length2(ship.x - x, ship.y - y) < 24.0 + (ship.kind.spec().hull_length + spec.hull_length) * 0.6;
        let is_near_berth = |ship: &Ship| length2(ship.x - x, ship.y - y) < 30.0 + spec.hull_length * 0.5;
        if (kind != ShipKind::Excursion && waters.clear_distance(x, y, heading, kind) < spec.look * 0.6)
            || self.ships.iter().any(is_crowded)
            || self.ships.iter().filter(|ship| ship.kind == kind).count() >= kind.limit()
            || self.moored.iter().any(is_near_berth)
        {
            return;
        }
        self.ships.push(Ship { speed: spec.cruise_speed * 0.7, ..new_ship([x, y], heading, kind, random.unit()) });
    }

    pub fn step(&mut self, dt: f64, player: [f64; 2], waters: Waters<'_>, random: &mut dyn Random) {
        if self.is_icy {
            self.ships.retain(|ship| matches!(ship.kind, ShipKind::Tugboat | ShipKind::Barge));
        }
        self.spawn_rowboats(player, waters, random);
        let rowboats = self.rowboats();
        for _ in 0..4 {
            if self.ships.len() - rowboats >= if self.is_icy { 3 } else { 11 } {
                break;
            }
            self.try_spawn(player, waters, random);
        }
        self.elapsed += dt;
        if self.elapsed > 2.0 {
            self.is_warm = true;
        }
        for index in (0..self.ships.len()).rev() {
            self.ships[index].course_timer -= dt;
            if self.ships[index].course_timer < 0.0 {
                self.choose_course(index, waters);
            }
            let ship = &mut self.ships[index];
            ship.sail(dt, waters);
            let reach = if ship.kind == ShipKind::Excursion { 760.0 } else { 1100.0 };
            if length2(ship.x - player[0], ship.y - player[1]) > reach || ship.aground > 25.0 {
                self.ships.remove(index);
            }
        }
    }

    fn choose_course(&mut self, index: usize, waters: Waters<'_>) {
        let ship = self.ships[index];
        let spec = ship.kind.spec();
        let (mut best_score, mut best_course) = (-1.0, ship.heading);
        for turn in [0.0f64, 0.22, -0.22, 0.5, -0.5, 0.9, -0.9, 1.5, -1.5, 2.3, -2.3] {
            let course = ship.heading + turn;
            let mut score = waters.clear_distance(ship.x, ship.y, course, ship.kind) - turn.abs() * spec.look * 0.17;
            if let Some(pond) = ship.pond {
                score = self.score_in_pond(index, &PONDS[pond], course, score);
            }
            if score > best_score {
                (best_score, best_course) = (score, course);
            }
        }
        let freedom = best_score / spec.look;
        let mut target_speed = if freedom > 0.73 {
            spec.cruise_speed
        } else if freedom > 0.35 {
            spec.cruise_speed * 0.55
        } else {
            max(0.8, spec.cruise_speed * 0.12)
        };
        let others = self.ships.iter().enumerate().filter(|(other, _)| *other != index).map(|(_, other)| other);
        for other in others.chain(&self.moored) {
            let (dx, dy) = (other.x - ship.x, other.y - ship.y);
            let ahead = dx * sin(ship.heading) + dy * cos(ship.heading);
            let side = (dx * cos(ship.heading) - dy * sin(ship.heading)).abs();
            let there = other.kind.spec();
            let length = (there.hull_length + spec.hull_length) / 2.0;
            if ahead > 0.0
                && ahead < length + 10.0 + spec.cruise_speed * 3.0
                && side < length * 0.35 + there.half_width + spec.half_width + 2.0
            {
                target_speed = min(target_speed, if ahead < length { 0.2 } else { spec.cruise_speed * 0.3 });
            }
        }
        let ship = &mut self.ships[index];
        ship.course_timer = if ship.kind == ShipKind::Excursion { 0.45 } else { 0.7 };
        (ship.target_heading, ship.target_speed) = (best_course, target_speed);
    }

    /// Лодка держится своего пруда и сторонится других судов.
    fn score_in_pond(&self, index: usize, pond: &Pond, course: f64, mut score: f64) -> f64 {
        let ship = &self.ships[index];
        let (course_x, course_y) = (sin(course), cos(course));
        let (x, y) = (ship.x - pond.at[0], ship.y - pond.at[1]);
        let from_center = length2(x, y);
        if from_center > pond.radius {
            score -= 8.0 + (8.0 * (course_x * x + course_y * y)) / from_center;
        }
        for (_, other) in self.ships.iter().enumerate().filter(|(other, _)| *other != index) {
            let (dx, dy) = (other.x - ship.x, other.y - ship.y);
            let distance = length2(dx, dy);
            if distance < other.kind.spec().hull_length + 30.0 {
                score -= 14.0 * max(0.0, (course_x * dx + course_y * dy) / distance + 0.3);
            }
        }
        score
    }
}

fn new_ship([x, y]: [f64; 2], heading: f64, kind: ShipKind, color_seed: f64) -> Ship {
    Ship {
        x,
        y,
        heading,
        kind,
        speed: 0.0,
        color_seed,
        roll: 0.0,
        oar_phase: 0.0,
        target_heading: heading,
        target_speed: 3.0,
        course_timer: 0.0,
        aground: 0.0,
        pond: None,
    }
}

impl Ship {
    fn sail(&mut self, dt: f64, waters: Waters<'_>) {
        let spec = self.kind.spec();
        let turn = clamp(self.target_heading - self.heading, -spec.turn_rate * dt, spec.turn_rate * dt);
        self.heading += turn;
        let lean = match self.kind {
            ShipKind::Sailboat => 0.16 * if self.color_seed > 0.5 { 1.0 } else { -1.0 },
            _ if dt <= 0.0 => 0.0,
            kind => (turn / dt) * self.speed * if kind == ShipKind::Hydrofoil { 0.05 } else { 0.03 },
        };
        self.roll += (lean - self.roll) * min(1.0, dt * 1.5);
        self.speed += clamp(self.target_speed - self.speed, -1.5 * dt, 0.7 * dt);
        let x = self.x + sin(self.heading) * self.speed * dt;
        let y = self.y + cos(self.heading) * self.speed * dt;
        let half_length = spec.hull_length / 2.0 - 1.0;
        if waters.is_water(x + sin(self.heading) * half_length, y + cos(self.heading) * half_length) {
            (self.x, self.y, self.aground) = (x, y, 0.0);
        } else {
            self.speed = 0.0;
            self.heading += dt * spec.turn_rate;
            self.aground += dt;
        }
    }
}
