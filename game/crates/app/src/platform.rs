use sound::files::Files as Records;
use sound::graph::Context;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use world::office::{Answers, Errand, Office};
use world::town::TileBuilder;

/// Время. Отсчёт с запуска, миллисекунды.
pub trait Clock {
    fn now(&self) -> f64;

    /// Миллисекунды с 1970 года: по ним помнят, давно ли была прошлая игра.
    fn date(&self) -> f64;

    /// Часы и минуты на стене у игрока: по ним бьют куранты.
    fn time_of_day(&self) -> (u32, u32);
}

/// Ответ на просьбу о файле.
#[derive(Clone, Debug)]
pub enum FileAnswer {
    /// ещё едет, спросить в другом кадре
    Waiting,
    Ready(Arc<[u8]>),
    Failed(String),
}

/// Файлы игры: `data/city.bin`, `models/...`, `sounds/...`. Первый вопрос о файле начинает загрузку.
pub trait Files {
    fn read(&self, path: &str) -> FileAnswer;
}

/// Колонки. Открываются один раз, когда игрок что-нибудь нажал: раньше браузер звук не даёт.
pub trait Speakers {
    fn open(&self) -> Result<(Context, Records), String>;
}

/// Память игрока между запусками. Имена те же, что в `localStorage` старой игры.
pub trait Storage {
    fn get(&self, key: &str) -> Option<String>;
    fn set(&self, key: &str, value: &str);
    fn remove(&self, key: &str);
}

/// Работа не в потоке кадра.
pub trait Threads {
    /// сколько работ идут сразу
    fn count(&self) -> usize;

    /// Выполняет поручение в фоне и шлёт ответы, куда сказано.
    fn run(&self, office: &Arc<Office>, errand: Errand, answers: Answers);

    /// Строители плиток, у каждого свой генератор.
    fn tile_builder(&self, office: &Arc<Office>, builders: usize) -> Box<dyn TileBuilder>;

    /// Памяти больше 4 ГБ: телефон может держать больше плиток.
    fn has_much_memory(&self) -> bool {
        true
    }
}

/// Компьютер или телефон под игрой.
#[derive(Clone)]
pub struct Platform {
    pub clock: Rc<dyn Clock>,
    pub files: Rc<dyn Files>,
    pub storage: Rc<dyn Storage>,
    pub threads: Rc<dyn Threads>,
    /// нет у съёмки, замера и проверок: они молчат
    pub speakers: Option<Rc<dyn Speakers>>,
    /// управляют пальцем
    pub is_mobile: bool,
    /// питание от батареи; вход обновляет сам
    pub is_on_battery: Arc<AtomicBool>,
    /// частота экрана, если вход её знает; иначе игра узнает её сама
    pub screen_rate: Option<f64>,
}

/// Память до конца запуска: для снимков и замеров, чтобы их не меняли настройки игрока.
#[derive(Debug, Default)]
pub struct ShortMemory(RefCell<HashMap<String, String>>);

impl Storage for ShortMemory {
    fn get(&self, key: &str) -> Option<String> {
        self.0.borrow().get(key).cloned()
    }

    fn set(&self, key: &str, value: &str) {
        self.0.borrow_mut().insert(key.to_owned(), value.to_owned());
    }

    fn remove(&self, key: &str) {
        self.0.borrow_mut().remove(key);
    }
}
