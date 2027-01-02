use shared::js;

/// Дальше этой скорости плитки впереди важнее боковых, м/с.
const FAST: f64 = 25.0;
const SAMPLE_STEP: f64 = 0.25;
/// После такой паузы скорость считают заново, с.
const PAUSE: f64 = 2.0;

/// Скорость и направление игрока: от них зависит, какие плитки строить первыми.
#[derive(Clone, Copy, Debug, Default)]
pub struct Motion {
    last: [f64; 2],
    last_altitude: f64,
    last_sample: f64,
    place: [f64; 2],
    direction: [f64; 2],
    speed: f64,
    climb: f64,
}

impl Motion {
    /// now: часы в миллисекундах.
    pub fn step(&mut self, place: [f64; 2], eye_height: f64, now: f64) {
        self.place = place;
        let elapsed = (now - self.last_sample) / 1000.0;
        if elapsed < SAMPLE_STEP {
            return;
        }
        self.climb = if elapsed > PAUSE { 0.0 } else { self.climb * 0.5 + ((eye_height - self.last_altitude) / elapsed) * 0.5 };
        self.last_altitude = eye_height;
        let (dx, dy) = (place[0] - self.last[0], place[1] - self.last[1]);
        let moved = (dx * dx + dy * dy).sqrt();
        self.last = place;
        self.last_sample = now;
        if elapsed > PAUSE || moved > 400.0 * js::max(elapsed, 1.0) {
            self.speed = 0.0;
            return;
        }
        self.speed += (moved / elapsed - self.speed) * 0.5;
        if moved > 1.0 {
            self.direction = [dx / moved, dy / moved];
        }
    }

    pub fn speed(&self) -> f64 {
        self.speed
    }

    pub fn is_fast(&self) -> bool {
        self.speed > FAST || self.climb > 12.0
    }

    /// На сколько метров точка впереди игрока; меньше нуля: позади.
    fn ahead(&self, x: f64, y: f64) -> f64 {
        (x - self.place[0]) * self.direction[0] + (y - self.place[1]) * self.direction[1]
    }

    /// Место в очереди: то, что впереди, ближе.
    pub(super) fn key(&self, x: f64, y: f64, distance: f64) -> f64 {
        if self.speed < FAST { distance } else { distance - self.ahead(x, y) * js::min(0.6, self.speed * 0.008) }
    }

    /// Плитку игрок уже пролетел.
    pub(super) fn is_past(&self, x: f64, y: f64, distance: f64) -> bool {
        self.speed > FAST && distance > 1200.0 && self.ahead(x, y) < -0.5 * distance
    }

    /// Запас, с которым плитку ещё держат.
    pub(super) fn keep(&self, x: f64, y: f64, limit: f64) -> f64 {
        if self.speed > FAST && self.ahead(x, y) < 0.0 { js::min(limit, 500.0) } else { limit }
    }
}
