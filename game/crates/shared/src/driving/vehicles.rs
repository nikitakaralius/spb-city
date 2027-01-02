//! Паспорта машин в метрах. Начало координат на дороге, x вправо от водителя, z к носу.

use std::sync::LazyLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Drivetrain {
    Front,
    Rear,
}

/// Во сколько раз слабее или сильнее помощь водителю, единица: как в расчёте.
#[derive(Clone, Copy, Debug)]
pub struct DriverHelp {
    /// Добавка сцепления в долгом повороте.
    pub bite: f64,
    /// Выравнивание после отпущенной клавиши.
    pub settle: f64,
    /// Скорость руля.
    pub hands: f64,
    /// Добавка сцепления в заносе.
    pub drift: f64,
    /// Инерция кузова при развороте.
    pub heft: f64,
    /// Сцепление самих шин.
    pub tyres: f64,
    /// То же только у задней оси.
    pub rear: f64,
    /// Крен кузова.
    pub sway: f64,
}

pub const FULL_HELP: DriverHelp =
    DriverHelp { bite: 1.0, settle: 1.0, hands: 1.0, drift: 1.0, heft: 1.0, tyres: 1.0, rear: 1.0, sway: 1.0 };

/// Круг столкновений: вдоль, вбок, радиус.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HullCircle {
    pub along: f64,
    pub side: f64,
    pub radius: f64,
}

#[derive(Clone, Debug)]
pub struct VehicleProfile {
    pub id: &'static str,
    pub model: &'static str,
    pub drivetrain: Drivetrain,
    /// Машина из самого города, а не отдельная модель.
    pub is_stock: bool,
    pub power: f64,
    /// Метры в секунду.
    pub speed_limit: Option<f64>,
    pub steering_scale: f64,
    pub width: f64,
    pub height: f64,
    /// Сколько метров от начала координат до носа и до хвоста.
    pub nose: f64,
    pub tail: f64,
    /// Где оси.
    pub front: f64,
    pub rear: f64,
    pub front_track: f64,
    pub rear_track: f64,
    pub wheel_radius: f64,
    pub tyre_width: f64,
    /// Проскальзывание ведущих колёс на полном газу.
    pub pull: f64,
    pub help: DriverHelp,
}

impl VehicleProfile {
    pub fn wheelbase(&self) -> f64 {
        self.front - self.rear
    }

    pub fn length(&self) -> f64 {
        self.nose + self.tail
    }

    /// Колёса: вбок и вдоль. Передние правое и левое, задние правое и левое.
    pub fn wheels(&self) -> [[f64; 2]; 4] {
        [
            [self.front_track / 2.0, self.front],
            [-self.front_track / 2.0, self.front],
            [self.rear_track / 2.0, self.rear],
            [-self.rear_track / 2.0, self.rear],
        ]
    }

    /// Семь перекрывающихся кругов вдоль кузова и четыре по углам.
    pub fn hull(&self) -> [HullCircle; 11] {
        const CORNER: f64 = 0.29;
        let radius = self.width / 2.0;
        let corner = |along: f64, side: f64| HullCircle { along, side: side * (radius - CORNER), radius: CORNER };
        let (front, back) = (self.nose - CORNER, CORNER - self.tail);
        std::array::from_fn(|i| match i {
            0..7 => HullCircle { along: self.nose - radius - (self.nose + self.tail - self.width) * i as f64 / 6.0, side: 0.0, radius },
            7 => corner(front, -1.0),
            8 => corner(front, 1.0),
            9 => corner(back, -1.0),
            _ => corner(back, 1.0),
        })
    }
}

/// Все машины гаража, первая городская «Классика».
pub fn vehicles() -> &'static [VehicleProfile] {
    CATALOG.as_slice()
}

static CATALOG: LazyLock<[VehicleProfile; 5]> = LazyLock::new(|| {
    let classic = VehicleProfile {
        id: "classic",
        model: "Классика",
        drivetrain: Drivetrain::Rear,
        is_stock: true,
        power: 1.0,
        speed_limit: None,
        steering_scale: 1.0,
        width: 1.65,
        height: 1.4445,
        nose: 2.09,
        tail: 2.09,
        front: 1.22,
        rear: -1.2,
        front_track: 1.41,
        rear_track: 1.41,
        wheel_radius: 0.298,
        tyre_width: 0.17,
        pull: 0.095,
        help: DriverHelp { bite: 0.26, settle: 0.42, hands: 1.08, heft: 1.46, tyres: 0.76, rear: 1.15, sway: 1.2, ..FULL_HELP },
    };
    let tagaz = VehicleProfile {
        id: "tagaz",
        model: "Hyundai Accent ТагАЗ",
        drivetrain: Drivetrain::Front,
        is_stock: false,
        power: 0.68,
        speed_limit: Some(43.0),
        steering_scale: 1.0,
        width: 1.67,
        height: 1.395,
        nose: 2.033,
        tail: 2.202,
        front: 1.22,
        rear: -1.22,
        front_track: 1.435,
        rear_track: 1.42,
        wheel_radius: 0.292,
        tyre_width: 0.175,
        pull: 0.11,
        help: DriverHelp { bite: 0.2, settle: 0.45, heft: 1.45, tyres: 0.75, rear: 1.12, sway: 1.2, ..FULL_HELP },
    };
    // размеры кузова и осей у BMW Group
    let bmw = VehicleProfile {
        id: "bmw330i",
        model: "BMW 330i G20",
        drivetrain: Drivetrain::Rear,
        power: 1.0,
        speed_limit: None,
        steering_scale: 0.94,
        width: 1.827,
        height: 1.442,
        nose: 2.23,
        tail: 2.479,
        front: 1.4255,
        rear: -1.4255,
        front_track: 1.589,
        rear_track: 1.604,
        wheel_radius: 0.329,
        tyre_width: 0.225,
        pull: 0.1,
        help: DriverHelp { bite: 0.24, settle: 0.5, heft: 1.6, tyres: 0.84, rear: 1.08, ..FULL_HELP },
        ..tagaz.clone()
    };
    let fiesta = VehicleProfile {
        id: "fiesta",
        model: "Ford Fiesta Mk5",
        power: 0.6,
        speed_limit: Some(41.0),
        width: 1.683,
        height: 1.432,
        nose: 2.028,
        tail: 1.888,
        front: 1.243,
        rear: -1.243,
        front_track: 1.474,
        rear_track: 1.444,
        help: DriverHelp { bite: 0.22, settle: 0.5, heft: 1.35, tyres: 0.79, rear: 1.08, sway: 1.1, ..FULL_HELP },
        ..tagaz.clone()
    };
    let accent = VehicleProfile {
        id: "accent",
        model: "Hyundai Accent LC 5 дв.",
        power: 0.66,
        speed_limit: Some(42.0),
        nose: 2.062,
        tail: 2.158,
        help: DriverHelp { bite: 0.2, settle: 0.45, heft: 1.4, tyres: 0.76, rear: 1.1, sway: 1.15, ..FULL_HELP },
        ..tagaz.clone()
    };
    [classic, tagaz, bmw, fiesta, accent]
});
