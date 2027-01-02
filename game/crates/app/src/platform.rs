use city::tiles::CityGenerator;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
#[cfg(not(target_arch = "wasm32"))]
use world::town::BuilderThreads;
#[cfg(target_arch = "wasm32")]
use world::town::SlowBuilder;
use world::town::TileBuilder;

/// Время. Отсчёт с запуска, миллисекунды.
pub trait Clock {
    fn now(&self) -> f64;

    /// Миллисекунды с 1970 года: по ним помнят, давно ли была прошлая игра.
    fn date(&self) -> f64;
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

/// Память игрока между запусками. Имена те же, что в `localStorage` старой игры.
pub trait Storage {
    fn get(&self, key: &str) -> Option<String>;
    fn set(&self, key: &str, value: &str);
    fn remove(&self, key: &str);
}

pub type Job = Box<dyn FnOnce() + Send>;

/// Работа не в потоке кадра. Ответ возвращают через канал.
pub trait Threads {
    /// сколько работ идут сразу
    fn count(&self) -> usize;
    fn run(&self, job: Job);

    /// Строители плиток. `open` собирает первый генератор, звать его можно в любом потоке.
    /// Без своих потоков плитки строятся прямо в кадре.
    fn tile_builder(&self, open: Box<dyn FnOnce() -> CityGenerator + Send>, builders: usize) -> Box<dyn TileBuilder> {
        #[cfg(not(target_arch = "wasm32"))]
        return Box::new(BuilderThreads::open(open, builders));
        #[cfg(target_arch = "wasm32")]
        {
            let _ = builders;
            Box::new(SlowBuilder::new(open()))
        }
    }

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
