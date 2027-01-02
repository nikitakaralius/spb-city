use indexmap::IndexMap;
use shared::driving::vehicles::VehicleProfile;
use shared::js;

/// Игрок без сети.
pub const OFFLINE: i32 = -1;

pub const LABELS: [&str; 5] = ["Водитель", "Спереди справа", "Сзади слева", "Сзади по центру", "Сзади справа"];

/// Салон каждой машины гаража: вбок до передних и до задних мест, вперёд до них же и высота подушки.
pub const CABINS: [[f64; 5]; 5] = [
    [0.36, 0.39, 0.19, -0.71, 0.42],
    [0.36, 0.40, 0.17, -0.73, 0.40],
    [0.40, 0.44, 0.16, -0.80, 0.40],
    [0.36, 0.40, 0.23, -0.60, 0.43],
    [0.36, 0.40, 0.19, -0.69, 0.41],
];

/// Голова, грудь и колени сидящего: вперёд от места, вверх, радиус.
pub const VOLUMES: [[f64; 3]; 3] = [[0.0, 0.69, 0.122], [-0.035, 0.407, 0.16], [0.315, 0.12, 0.143]];

/// Кто где сидит. Водитель на месте 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Occupant {
    pub id: i32,
    /// Чья машина.
    pub driver: i32,
    pub seat: usize,
    /// Номер машины в гараже.
    pub model: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CabinPose {
    pub x: f64,
    pub y: f64,
    pub height: f64,
    pub yaw: f64,
}

/// Место в салоне от середины машины.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seat {
    pub right: f64,
    pub forward: f64,
    pub up: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sphere {
    pub x: f64,
    pub y: f64,
    pub height: f64,
    pub radius: f64,
}

/// Человек в машине.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seated {
    pub who: Occupant,
    pub yaw: f64,
    pub head: Sphere,
    pub chest: Sphere,
    pub knees: Sphere,
}

/// `seat` от 0 до 4, `model` номер машины в гараже.
pub fn seat_of(model: usize, seat: usize) -> Seat {
    let [front_side, rear_side, front, back, up] = CABINS[model];
    Seat { right: [-front_side, front_side, -rear_side, 0.0, rear_side][seat], forward: if seat < 2 { front } else { back }, up }
}

pub fn seat_occupant(who: Occupant, car: CabinPose) -> Seated {
    let Seat { right, forward, up } = seat_of(who.model, who.seat);
    let (c, s) = (js::cos(car.yaw), js::sin(car.yaw));
    let [head, chest, knees] = VOLUMES.map(|[along, high, radius]| Sphere {
        x: car.x + right * c + (forward + along) * s,
        y: car.y - right * s + (forward + along) * c,
        height: car.height - 0.10 + up + high,
        radius,
    });
    Seated { who, yaw: car.yaw, head, chest, knees }
}

impl Seated {
    /// Задевает ли его столб радиуса `radius` высотой `height` от `base`.
    pub fn overlaps(&self, [x, y]: [f64; 2], base: f64, height: f64, radius: f64) -> bool {
        [self.head, self.chest, self.knees].iter().any(|part| {
            let gap = js::max(js::max(base - part.height, 0.0), part.height - base - height);
            let (dx, dy, reach) = (part.x - x, part.y - y, radius + part.radius);
            dx * dx + dy * dy + gap * gap < reach * reach
        })
    }
}

/// Кто в каких машинах. Ведёт машину только водитель, остальные едут вместе с её кузовом.
#[derive(Clone, Debug)]
pub struct Crew {
    pub me: i32,
    pub rows: Vec<Occupant>,
    /// Машины по номеру водителя.
    pub cars: IndexMap<i32, CabinPose>,
    pub bodies: Vec<Seated>,
}

impl Default for Crew {
    fn default() -> Self {
        Self { me: OFFLINE, rows: Vec::new(), cars: IndexMap::new(), bodies: Vec::new() }
    }
}

impl Crew {
    pub fn own(&self) -> Option<&Occupant> {
        self.rows.iter().find(|row| row.id == self.me)
    }

    /// Еду пассажиром.
    pub fn is_riding(&self) -> bool {
        self.own().is_some_and(|row| row.seat != 0)
    }

    /// Везу пассажиров.
    pub fn is_together(&self) -> bool {
        self.rows.iter().any(|row| row.driver == self.me && row.id != self.me)
    }

    /// В чьей я машине.
    pub fn current(&self) -> i32 {
        self.own().map_or(self.me, |row| row.driver)
    }

    pub fn seats(&self, driver: i32) -> Vec<Occupant> {
        self.rows.iter().filter(|row| row.driver == driver).copied().collect()
    }

    pub fn clear(&mut self) {
        *self = Self::default();
    }

    /// Рассаживает людей по машинам этого кадра.
    pub fn project(&mut self, cars: impl IntoIterator<Item = (i32, CabinPose)>) {
        self.cars = cars.into_iter().collect();
        self.bodies.clear();
        for (&id, &pose) in &self.cars {
            let mut rows: Vec<Occupant> = self.rows.iter().filter(|row| row.driver == id).copied().collect();
            // движение приходит на шаг раньше, чем список мест
            if rows.is_empty() && id != self.me {
                rows.push(Occupant { id, driver: id, seat: 0, model: 0 });
            }
            self.bodies.extend(rows.into_iter().map(|row| seat_occupant(row, pose)));
        }
    }

    /// Без сети в салоне сидит только сам игрок, `car`: его машина, если он за рулём.
    pub fn ride_alone(&mut self, profile: &VehicleProfile, car: Option<CabinPose>) {
        if self.me != OFFLINE {
            return;
        }
        let model = shared::driving::vehicles::vehicles().iter().position(|vehicle| vehicle.id == profile.id).unwrap_or(0);
        let row = Occupant { id: OFFLINE, driver: OFFLINE, seat: 0, model };
        self.bodies = car.map(|car| seat_occupant(row, car)).into_iter().collect();
    }

    pub fn touching(&self, at: [f64; 2], base: f64, height: f64, radius: f64) -> Vec<&Seated> {
        self.bodies.iter().filter(|body| body.overlaps(at, base, height, radius)).collect()
    }
}
