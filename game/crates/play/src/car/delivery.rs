use shared::js::hypot;
use shared::motion::PlayerMode;

const NEAR: f64 = 60.0;
const LEAP: f64 = 25.0;
const RETRY_PAUSE: f64 = 0.4;
const MAX_ATTEMPTS: u32 = 6;

/// Где игрок и чем занят.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlayerPlace {
    pub mode: PlayerMode,
    pub x: f64,
    pub y: f64,
}

/// Улица вокруг игрока глазами доставки.
pub trait DeliveryStreet {
    /// Где сейчас машина игрока.
    fn parked_car(&self) -> Option<[f64; 2]>;

    /// Построен ли город вокруг игрока: 300 м домов и 150 м улиц.
    fn is_ready(&self) -> bool;

    /// Ставит машину у обочины рядом с игроком. Ответ: нашлось ли место.
    fn park_near(&mut self) -> bool;
}

/// Машина игрока всегда стоит где-то в городе. Ушёл пешком: она ждёт на месте.
/// Перенёсся по карте, вышел из метро, приземлился: она оказывается рядом.
#[derive(Clone, Copy, Debug, Default)]
pub struct CarDelivery {
    last: Option<PlayerPlace>,
    attempts_left: u32,
    pause: f64,
}

impl CarDelivery {
    fn has_arrived(&self, place: PlayerPlace) -> bool {
        self.last.is_none_or(|last| last.mode != place.mode || hypot(&[place.x - last.x, place.y - last.y]) > LEAP)
    }

    /// Ответ: машину только что привезли, пора показать, где она.
    pub fn step(&mut self, dt: f64, place: PlayerPlace, street: &mut dyn DeliveryStreet) -> bool {
        let is_on_foot = place.mode == PlayerMode::Walk;
        if is_on_foot && self.has_arrived(place) {
            let is_far = street.parked_car().is_none_or(|[x, y]| hypot(&[x - place.x, y - place.y]) > NEAR);
            self.attempts_left = if is_far { MAX_ATTEMPTS } else { 0 };
            self.pause = 0.0;
        }
        self.last = Some(place);
        self.pause -= dt;
        if !is_on_foot || self.attempts_left == 0 || self.pause > 0.0 || !street.is_ready() {
            return false;
        }
        self.pause = RETRY_PAUSE;
        self.attempts_left -= 1;
        let is_delivered = street.park_near();
        if is_delivered {
            self.attempts_left = 0;
        }
        is_delivered
    }
}
