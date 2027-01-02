use render::sky::WeatherKind;
use render::time_of_day::{Sky, TimeOfDay};
use render::weather::Weather;

/// Какое сейчас время суток и куда идёт небо.
#[derive(Clone, Debug)]
pub struct DayState {
    time: TimeOfDay,
    goal: Sky,
    sky: Sky,
    is_raining: bool,
    /// часы города в секундах
    pub clock: f64,
}

impl DayState {
    /// Время суток из адреса страницы, из сохранения или обычное.
    pub fn new(address: Option<&str>, saved: Option<&str>, usual: TimeOfDay) -> Self {
        let time = [address, saved].into_iter().flatten().find_map(TimeOfDay::from_key).unwrap_or(usual);
        Self { time, goal: time.sky(), sky: time.sky(), is_raining: false, clock: 0.0 }
    }

    pub fn time(&self) -> TimeOfDay {
        self.time
    }

    /// Небо сейчас, по дороге к целевому.
    pub fn sky(&self) -> &Sky {
        &self.sky
    }

    /// К какому небу всё идёт.
    pub fn goal(&self) -> &Sky {
        &self.goal
    }

    pub fn is_raining(&self) -> bool {
        self.is_raining
    }

    /// Ведёт небо к целевому. Показывает его шейдерам `render::sky::SkyLight`.
    pub fn step(&mut self, dt: f64) {
        self.sky.step(&self.goal, dt);
    }

    /// Ставит небо сразу.
    pub fn snap(&mut self) {
        self.sky = self.goal;
    }

    /// Пересчитывает целевое небо: земля высохла.
    pub fn refresh(&mut self, weather: &mut Weather) {
        self.goal = weather.goal(self.time);
    }

    /// Меняет время суток. Погода не по сезону проходит.
    pub fn set_time(&mut self, time: TimeOfDay, weather: &mut Weather) {
        self.time = time;
        let preset = time.sky();
        let is_out_of_season = match weather.kind() {
            kind if kind.is_rainy() => preset.winter != 0.0,
            WeatherKind::Snow => preset.winter == 0.0,
            WeatherKind::Aurora => preset.winter == 0.0 || preset.night < 0.9,
            _ => false,
        };
        if is_out_of_season {
            weather.set(WeatherKind::Clear);
        }
        self.is_raining = weather.kind().is_rainy();
        self.goal = weather.goal(time);
    }

    /// Меняет погоду, а если надо, то и время года.
    pub fn set_weather(&mut self, kind: WeatherKind, weather: &mut Weather) {
        let preset = self.time.sky();
        let (is_winter, is_night) = (preset.winter != 0.0, preset.night > 0.9);
        let time = match kind {
            WeatherKind::Rain | WeatherKind::Storm if is_winter => [TimeOfDay::Dusk, TimeOfDay::Night][usize::from(is_night)],
            WeatherKind::Snow if !is_winter => [TimeOfDay::Frost, TimeOfDay::Winter][usize::from(is_night)],
            WeatherKind::Aurora => TimeOfDay::Winter,
            _ => self.time,
        };
        weather.set(kind);
        self.set_time(time, weather);
    }

    /// Меняет погоду сразу, без плавного перехода.
    pub fn set_weather_at_once(&mut self, kind: WeatherKind, weather: &mut Weather, now: f64) {
        self.set_weather(kind, weather);
        self.step(9.0);
        weather.hurry(now);
    }

    /// Наводнение по ссылке: кнопка дождя нажата, а небо ещё ясное.
    pub fn expect_rain(&mut self) {
        self.is_raining = true;
    }

    pub fn set_rain(&mut self, is_raining: bool, weather: &mut Weather) {
        if is_raining != self.is_raining {
            self.set_weather(if is_raining { WeatherKind::Rain } else { WeatherKind::Clear }, weather);
        }
    }
}
