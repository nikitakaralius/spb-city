//! Общая погода, время, вода, мост и салют.

use render::time_of_day::TimeOfDay;
use shared::js::max;

use super::protocol::{Change, City, Daytime, Scene, Weather};

/// Что из этого меняют в своей игре.
pub trait SharedCity {
    fn scene(&self) -> Scene;
    /// Сколько секунд осталось салюту, 0: его нет.
    fn salute_left(&self) -> f64;
    /// Вода прибывает или уходит постепенно. Может заодно сменить погоду.
    fn set_flood(&mut self, is_flooded: bool);
    /// Вода уже стоит там, где должна.
    fn finish_flood(&mut self);
    fn set_daytime(&mut self, daytime: Daytime);
    fn set_weather(&mut self, weather: Weather);
    fn raise_bridge(&mut self, is_raised: bool);
    /// Столько секунд, 0: остановить.
    fn play_salute(&mut self, seconds: f64);
}

const SETTLE: f64 = 300.0;
const LAST_MOMENT: f64 = 1.0;

fn weather_name(weather: Weather) -> &'static str {
    match weather {
        Weather::Clear => "ясно",
        Weather::Cloud => "облачно",
        Weather::Rain => "дождь",
        Weather::Storm => "гроза",
        Weather::Snow => "снегопад",
        Weather::Aurora => "северное сияние",
    }
}

/// То же время суток в картинке.
pub const fn time_of_day(daytime: Daytime) -> TimeOfDay {
    match daytime {
        Daytime::Dawn => TimeOfDay::Dawn,
        Daytime::Day => TimeOfDay::Day,
        Daytime::Dusk => TimeOfDay::Dusk,
        Daytime::Autumn => TimeOfDay::Autumn,
        Daytime::White => TimeOfDay::White,
        Daytime::Night => TimeOfDay::Night,
        Daytime::Winter => TimeOfDay::Winter,
        Daytime::Frost => TimeOfDay::Frost,
    }
}

fn read(city: &dyn SharedCity) -> Change {
    Change { scene: city.scene(), salute: city.salute_left() > 0.0 }
}

fn seconds_left(salute: f64, time: f64) -> f64 {
    max(0.0, (salute - time) / 1000.0)
}

fn news(before: &Change, City { scene, salute, .. }: &City, time: f64) -> String {
    let old = &before.scene;
    let water = if scene.flooded { "наводнение" } else { "вода уходит" };
    let bridge = if scene.raised { "мост разведён" } else { "мост сведён" };
    let has_salute = !before.salute && seconds_left(*salute, time) > LAST_MOMENT;
    let parts = [
        (old.daytime != scene.daytime).then(|| time_of_day(scene.daytime).title().to_lowercase()),
        (old.weather != scene.weather).then(|| weather_name(scene.weather).to_owned()),
        (old.flooded != scene.flooded).then(|| water.to_owned()),
        (old.raised != scene.raised).then(|| bridge.to_owned()),
        has_salute.then(|| "салют".to_owned()),
    ];
    parts.into_iter().flatten().collect::<Vec<_>>().join(", ")
}

/// Кто сменил погоду.
#[derive(Clone, Copy, Debug)]
pub struct Author<'a> {
    pub is_own: bool,
    /// Пусто, если его уже нет.
    pub name: &'a str,
}

/// Держит город одинаковым у всех. `time` по часам сервера, `now` по своим.
#[derive(Clone, Debug, Default)]
pub struct CitySync {
    /// Когда кончится общий салют.
    shared_salute: f64,
    settled: Option<Change>,
    seen: Option<Change>,
    asked: Option<Change>,
    changed: f64,
    salute_left: f64,
}

impl CitySync {
    fn apply(&mut self, told: &City, is_entering: bool, city: &mut dyn SharedCity, time: f64) {
        let scene = &told.scene;
        if city.scene().flooded != scene.flooded {
            city.set_flood(scene.flooded);
            if is_entering {
                city.finish_flood();
            }
        }
        if city.scene().daytime != scene.daytime {
            city.set_daytime(scene.daytime);
        }
        if city.scene().weather != scene.weather {
            city.set_weather(scene.weather);
        }
        if is_entering || city.scene().raised != scene.raised {
            city.raise_bridge(scene.raised);
        }
        let left = seconds_left(told.salute, time);
        if (left > LAST_MOMENT) != (city.salute_left() > 0.0) {
            city.play_salute(if left > LAST_MOMENT { left } else { 0.0 });
        }
        self.settled = Some(read(city));
        self.seen.clone_from(&self.settled);
        (self.shared_salute, self.asked) = (told.salute, None);
    }

    fn tell(&self, told: &City, author: Author, city: &dyn SharedCity, time: f64) -> Option<String> {
        if author.is_own {
            return None;
        }
        let now = Change { scene: told.scene.clone(), salute: seconds_left(told.salute, time) > 0.0 };
        if self.asked.as_ref().is_some_and(|asked| *asked != now) {
            return Some(match author.name {
                "" => "Погоду только что сменили, подожди немного".to_owned(),
                name => format!("Погоду сейчас меняет {name}, подожди немного"),
            });
        }
        let news = self.settled.as_ref().map_or_else(|| news(&read(city), told, time), |settled| news(settled, told, time));
        (!news.is_empty() && !author.name.is_empty()).then(|| format!("{}: {news}", author.name))
    }

    /// Погоду сменили. Ответ: что сказать игроку.
    pub fn receive(&mut self, told: &City, author: Author, city: &mut dyn SharedCity, time: f64) -> Option<String> {
        let text = self.tell(told, author, city, time);
        self.apply(told, false, city, time);
        text
    }

    /// Первый в пустом городе приносит свою погоду, остальные получают общую.
    pub fn enter(&mut self, told: Option<&City>, city: &mut dyn SharedCity, time: f64) {
        *self = Self { changed: self.changed, salute_left: self.salute_left, ..Self::default() };
        if let Some(told) = told {
            self.apply(told, true, city, time);
        }
    }

    /// Ответ: о какой своей перемене рассказать серверу.
    pub fn step(&mut self, city: &dyn SharedCity, now: f64, time: f64) -> Option<Change> {
        let local = read(city);
        let was_last_moment = self.salute_left > 0.0 && self.salute_left < LAST_MOMENT;
        self.salute_left = city.salute_left();
        if let Some(settled) = self.settled.as_mut().filter(|_| was_last_moment && !local.salute) {
            settled.salute = false;
        }
        if self.seen.as_ref() != Some(&local) {
            (self.seen, self.changed) = (Some(local.clone()), now);
        }
        if now - self.changed < SETTLE || self.settled.as_ref() == Some(&local) {
            return None;
        }
        let has_started = !self.settled.as_ref().is_some_and(|settled| settled.salute);
        self.asked = self.settled.is_some().then(|| local.clone());
        self.settled = Some(local.clone());
        let salute = local.salute && (has_started || seconds_left(self.shared_salute, time) > 0.0);
        Some(Change { salute, ..local })
    }
}
