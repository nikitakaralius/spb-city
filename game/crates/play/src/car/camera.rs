use shared::js::{cos, hypot, max, min, sin};
use shared::math::{Vec3, clamp};
use shared::motion::approach;
use world::physics::driving::CarState;

/// Откуда смотрит водитель.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CameraMode {
    #[default]
    Inside,
    Behind,
    FarBehind,
}

impl CameraMode {
    const fn next(self) -> Self {
        match self {
            Self::Inside => Self::Behind,
            Self::Behind => Self::FarBehind,
            Self::FarBehind => Self::Inside,
        }
    }

    /// Расстояние до машины и высота над ней.
    const fn place(self) -> [f64; 2] {
        match self {
            Self::Inside | Self::Behind => [5.6, 1.2],
            Self::FarBehind => [8.4, 1.5],
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct CarCamera {
    pub mode: CameraMode,
    distance: f64,
    height: f64,
}

impl Default for CarCamera {
    fn default() -> Self {
        let mode = CameraMode::default();
        let [distance, height] = mode.place();
        Self { mode, distance, height }
    }
}

impl CarCamera {
    pub fn is_inside(&self) -> bool {
        self.mode == CameraMode::Inside
    }

    pub fn chase(&mut self) {
        self.mode = CameraMode::Behind;
    }

    pub fn next_view(&mut self) {
        self.mode = self.mode.next();
    }

    /// Насколько быстро взгляд догоняет машину.
    pub fn follow(&self) -> f64 {
        if self.is_inside() { 1.0 } else { 0.5 }
    }

    /// Обычный наклон взгляда.
    pub fn pitch(&self) -> f64 {
        if self.is_inside() { -0.09 } else { -0.13 }
    }

    /// Куда повернуть взгляд в заносе.
    pub fn heading(&self, car: &CarState, drift: f64) -> f64 {
        clamp(drift * if self.is_inside() { 0.45 } else { 0.72 }, -0.6, 0.6) * if car.speed.abs() > 3.0 { 1.0 } else { 0.0 }
    }

    fn reach_before_wall(&self, car: &CarState, [s, c]: [f64; 2], level: f64, is_inside_building: impl Fn(f64, f64) -> bool) -> f64 {
        let mut step = 1.0;
        while step < self.distance + 0.5 {
            if is_inside_building(car.x - s * step * level, car.y - c * step * level) {
                return max(1.2, step - 0.9);
            }
            step += 0.5;
        }
        self.distance
    }

    /// Место камеры за машиной, когда игрок смотрит в `yaw` и `pitch`.
    pub fn put(&mut self, car: &CarState, yaw: f64, pitch: f64, dt: f64, is_inside_building: impl Fn(f64, f64) -> bool) -> Vec3 {
        let [distance, height] = self.mode.place();
        let tail = car.vehicle.map_or(2.09, |vehicle| vehicle.tail);
        let stretch = 1.0 + min(0.16, hypot(&[car.speed, car.side_speed]) * 0.004);
        self.distance += ((distance + tail - 2.09) * stretch - self.distance) * approach(dt, 6.0);
        self.height += (height - self.height) * approach(dt, 6.0);
        let (s, c, level) = (sin(yaw), cos(yaw), cos(pitch));
        let reach = self.reach_before_wall(car, [s, c], level, is_inside_building);
        Vec3::new(
            car.x - s * reach * level,
            max(car.ground + 0.35, car.ground + self.height + car.heave * 0.4 - sin(pitch) * reach),
            -(car.y - c * reach * level),
        )
    }
}
