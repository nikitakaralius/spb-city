use shared::js;

const DIRECTION: [f64; 2] = [0.86, 0.51];

/// Ветер над городом: сила зависит от погоды, порывы ходят волнами.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wind {
    base: f64,
    gusts: f64,
}

/// Ветер в одной точке.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Gust {
    /// скорость на восток
    pub x: f64,
    /// скорость на север
    pub y: f64,
    /// порыв от 0 до 1
    pub gust: f64,
    pub speed: f64,
}

impl Default for Wind {
    fn default() -> Self {
        Self { base: 3.1, gusts: 3.4 }
    }
}

impl Wind {
    /// wetness: насколько мокрая земля, от 0 до 1.
    pub fn new(wetness: f64, is_flood: bool, is_storm: bool) -> Self {
        let (flood, storm) = (f64::from(u8::from(is_flood)), f64::from(u8::from(is_storm)));
        Self { base: 3.1 + wetness * 2.4 + flood * 4.0 + storm * 1.8, gusts: 3.4 + wetness * 4.4 + flood * 6.0 + storm * 4.0 }
    }

    pub fn sample(&self, x: f64, y: f64, time: f64) -> Gust {
        let [east, north] = DIRECTION;
        let along = x * east + y * north;
        let across = -x * north + y * east;
        let long = js::sin(along * 0.052 - time * 0.46 + js::sin(across * 0.021 + time * 0.11) * 1.7);
        let slow = js::sin(along * 0.021 - time * 0.173 + across * 0.013 + 1.3);
        let ripple = js::sin(along * 0.31 - time * 2.3 + across * 0.17);
        let gust = js::clamp(long * 0.62 + slow * 0.55 + 0.05, 0.0, 1.0);
        let speed = self.base * (0.55 + 0.25 * slow) + self.gusts * gust * gust * 1.5 + ripple * 0.35 * (1.0 + gust);
        let swing = js::sin(across * 0.034 + time * 0.23) * 0.42 + ripple * 0.07 * (1.0 + gust);
        let (sin, cos) = (js::sin(swing), js::cos(swing));
        Gust { x: (east * cos - north * sin) * speed, y: (north * cos + east * sin) * speed, gust, speed }
    }
}
