use shared::js::{hypot, round};
use shared::math::clamp;
use world::physics::driving::CarState;

const HOT: f64 = 5400.0;
const REDLINE: f64 = 6800.0;

/// Приборы машины игрока. Рисует `app`.
#[derive(Clone, Debug, PartialEq)]
pub struct Dash {
    /// Передача или R.
    pub gear: String,
    /// Километры в час.
    pub speed: u32,
    /// Доля оборотов от 0 до 1.
    pub revs: f64,
    /// Обороты у красной черты.
    pub is_hot: bool,
    /// Из салона скорость и обороты видны на самой панели, на экране остаётся только передача.
    pub is_inside: bool,
}

impl Dash {
    pub fn new(car: &CarState, is_inside: bool) -> Self {
        Self {
            gear: if car.gear < 0 { "R".to_owned() } else { car.gear.to_string() },
            speed: round(hypot(&[car.speed, car.side_speed]) * 3.6) as u32,
            revs: clamp(car.rpm / REDLINE, 0.0, 1.0),
            is_hot: car.rpm > HOT,
            is_inside,
        }
    }
}
