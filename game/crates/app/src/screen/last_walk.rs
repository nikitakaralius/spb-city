//! Место прошлой прогулки: с него можно продолжить. Запись та же, что у старой игры.

use crate::platform::Storage;
use render::time_of_day::TimeOfDay;
use serde_json::{Value, json};
use shared::city::tile_index_at;
use shared::js::round;
use shared::math::length2;
use world::player::START;

const KEY: &str = "spbp";
/// Записывает не чаще, миллисекунды.
const PAUSE: f64 = 4000.;
/// Ближе к началу возвращаться незачем.
const NEAR_START: f64 = 150.;

#[derive(Clone, Debug, PartialEq)]
pub struct LastWalk {
    pub at: [f64; 2],
    /// Куда смотрел, градусы.
    pub yaw_degrees: f64,
    pub time: TimeOfDay,
    pub street: String,
}

impl LastWalk {
    /// Пусто, если возвращаться некуда: записи нет, она испорчена или это почти начало.
    pub fn read(storage: &dyn Storage) -> Option<Self> {
        let saved: Value = serde_json::from_str(&storage.get(KEY)?).ok()?;
        let number = |name: &str| saved[name].as_f64();
        let [x, y] = [number("x")?, number("y")?];
        tile_index_at(x, y)?;
        (length2(x - START.x, y - START.y) > NEAR_START).then(|| Self {
            at: [x, y],
            yaw_degrees: number("a").unwrap_or(0.),
            time: saved["t"].as_str().and_then(TimeOfDay::from_key).unwrap_or(TimeOfDay::Day),
            street: saved["n"].as_str().unwrap_or_default().to_owned(),
        })
    }

    fn write(&self, storage: &dyn Storage) {
        let ([x, y], yaw) = (self.at.map(round), round(self.yaw_degrees));
        storage.set(KEY, &json!({ "x": x, "y": y, "a": yaw, "t": self.time.key(), "n": self.street }).to_string());
    }

    /// Надпись на кнопке.
    pub fn label(&self) -> String {
        if self.street.is_empty() {
            "Вернуться на место".to_owned()
        } else {
            format!("Вернуться: {}", self.street)
        }
    }
}

/// Записывает место раз в несколько секунд.
#[derive(Debug, Default)]
pub struct Diary {
    written_at: f64,
}

impl Diary {
    /// true: записал.
    pub fn keep(&mut self, storage: &dyn Storage, now: f64, place: impl FnOnce() -> LastWalk) -> bool {
        let is_time = now - self.written_at >= PAUSE;
        if is_time {
            self.written_at = now;
            place().write(storage);
        }
        is_time
    }
}
