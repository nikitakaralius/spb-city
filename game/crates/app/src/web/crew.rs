//! Воркеры вместо потоков. У каждого своя копия города, просьбы и ответы ходят байтами.

use super::platform::has_much_memory;
use super::worker::{Ask, Told};
use super::{Luggage, complain, window};
use crate::platform::Threads;
use js_sys::{Date, Object, Reflect, Uint8Array};
use shared::parcel::{pack, unpack};
use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::{Rc, Weak};
use std::sync::Arc;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{Event, MessageEvent, Worker, WorkerOptions, WorkerType};
use world::office::{Answers, Errand, Office};
use world::town::{BuiltTile, TileBuilder, TileJob};

/// После стольких поломок новых воркеров не поднимаем: чинить нечего.
const MOST_BREAKDOWNS: usize = 8;
/// Мастер без дела столько миллисекунд уходит и уносит свою копию города. Понадобится: придёт новый, это полсекунды.
const LONGEST_REST: f64 = 20_000.;
const REST_CHECK: i32 = 5000;

/// Просьба и куда нести ответ.
enum Task {
    Tile(TileJob),
    Errand(Errand, Answers),
}

/// Чем занят воркер.
enum Busy {
    Opening,
    Tile(TileJob),
    Errand(Answers),
}

struct Hand {
    id: u32,
    worker: Worker,
    busy: Option<Busy>,
    /// когда закончил последнее дело
    free_since: f64,
    _listeners: [Closure<dyn FnMut(Event)>; 2],
}

impl Drop for Hand {
    fn drop(&mut self) {
        self.worker.set_onmessage(None);
        self.worker.set_onerror(None);
        self.worker.terminate();
    }
}

/// Из чего поднять воркер.
struct Kit {
    luggage: Luggage,
    is_mobile: bool,
}

impl Kit {
    fn open(&self) -> Option<Worker> {
        let options = WorkerOptions::new();
        options.set_type(WorkerType::Module);
        let worker = Worker::new_with_options("worker.js", &options).ok()?;
        let Luggage { module, city, routes } = &self.luggage;
        let parcel = Object::new();
        let fields =
            [("module", module.as_ref()), ("city", city.as_ref()), ("routes", routes.as_ref()), ("isMobile", &self.is_mobile.into())];
        for (name, value) in fields {
            Reflect::set(&parcel, &name.into(), value).ok()?;
        }
        worker.post_message(&parcel).ok()?;
        Some(worker)
    }
}

/// Несколько воркеров с общей очередью.
struct Crew {
    kit: Rc<Kit>,
    /// по этой ссылке воркеры находят свою бригаду
    home: Weak<RefCell<Crew>>,
    hands: Vec<Hand>,
    last_id: u32,
    wanted: usize,
    breakdowns: usize,
    queue: VecDeque<Task>,
    built: Vec<BuiltTile>,
}

impl Crew {
    fn gather(kit: Rc<Kit>, size: usize) -> Rc<RefCell<Self>> {
        let crew = Rc::new_cyclic(|home| {
            RefCell::new(Self {
                kit,
                home: home.clone(),
                hands: vec![],
                last_id: 0,
                wanted: 0,
                breakdowns: 0,
                queue: VecDeque::new(),
                built: vec![],
            })
        });
        crew.borrow_mut().set_size(size);
        crew
    }

    fn set_size(&mut self, size: usize) {
        self.wanted = size;
        while self.hands.len() > size {
            let Some(idle) = self.hands.iter().position(|hand| hand.busy.is_none()) else { break };
            self.hands.remove(idle);
        }
        while self.hands.len() < size && self.breakdowns < MOST_BREAKDOWNS {
            self.hire();
        }
    }

    fn hire(&mut self) {
        let Some(worker) = self.kit.open() else {
            self.breakdowns += 1;
            return complain("Браузер не дал воркер");
        };
        self.last_id += 1;
        let id = self.last_id;
        let home = self.home.clone();
        let hear = Closure::<dyn FnMut(Event)>::new(move |event: Event| {
            if let Some(crew) = home.upgrade() {
                let bytes = Uint8Array::new(&event.unchecked_into::<MessageEvent>().data()).to_vec();
                crew.borrow_mut().hear(id, &bytes);
            }
        });
        let home = self.home.clone();
        let mourn = Closure::<dyn FnMut(Event)>::new(move |event: Event| {
            event.prevent_default();
            if let Some(crew) = home.upgrade() {
                crew.borrow_mut().lose(id);
            }
        });
        worker.set_onmessage(Some(hear.as_ref().unchecked_ref()));
        worker.set_onerror(Some(mourn.as_ref().unchecked_ref()));
        self.hands.push(Hand { id, worker, busy: Some(Busy::Opening), free_since: 0., _listeners: [hear, mourn] });
    }

    fn hear(&mut self, id: u32, bytes: &[u8]) {
        let Some(hand) = self.hands.iter_mut().find(|hand| hand.id == id) else { return };
        match (unpack(bytes), &hand.busy) {
            (Ok(Told::Free), _) => {
                (hand.busy, hand.free_since) = (None, Date::now());
                if self.hands.len() > self.wanted {
                    self.hands.retain(|hand| hand.id != id);
                }
                self.share_out();
            }
            (Ok(Told::Tile(tile)), _) => self.built.push(tile),
            (Ok(Told::Done(done)), Some(Busy::Errand(answers))) => {
                // получатель ушёл: достраивать незачем, а остановить воркер можно только так
                if answers.send(Some(done)).is_err() {
                    self.replace(id);
                }
            }
            (Ok(Told::Done(_)), _) => {}
            (Err(error), _) => {
                complain(&error.to_string());
                self.lose(id);
            }
        }
    }

    fn dismiss_rested(&mut self) {
        let now = Date::now();
        self.hands.retain(|hand| hand.busy.is_some() || now - hand.free_since < LONGEST_REST);
    }

    /// Воркер сломался: его дело не удалось, на его место придёт другой.
    fn lose(&mut self, id: u32) {
        self.breakdowns += 1;
        let Some(at) = self.hands.iter().position(|hand| hand.id == id) else { return };
        let task = self.hands.remove(at).busy.take();
        match task {
            Some(Busy::Tile(job)) => self.built.push(BuiltTile::Failed(job)),
            Some(Busy::Errand(answers)) => _ = answers.send(None),
            Some(Busy::Opening) | None => {}
        }
        self.set_size(self.wanted);
        if self.hands.is_empty() {
            self.give_up();
        }
    }

    fn replace(&mut self, id: u32) {
        self.hands.retain(|hand| hand.id != id);
        self.set_size(self.wanted);
    }

    /// Работать некому: все просьбы не удались.
    fn give_up(&mut self) {
        for task in std::mem::take(&mut self.queue) {
            match task {
                Task::Tile(job) => self.built.push(BuiltTile::Failed(job)),
                Task::Errand(_, answers) => _ = answers.send(None),
            }
        }
    }

    fn take_on(&mut self, task: Task) {
        self.queue.push_back(task);
        self.share_out();
        if !self.queue.is_empty() {
            self.set_size(self.wanted);
        }
        if self.hands.is_empty() && self.breakdowns >= MOST_BREAKDOWNS {
            self.give_up();
        }
    }

    fn share_out(&mut self) {
        for hand in self.hands.iter_mut().filter(|hand| hand.busy.is_none()) {
            let Some(task) = self.queue.pop_front() else { return };
            let (ask, busy) = match task {
                Task::Tile(job) => (Ask::Tile(job), Busy::Tile(job)),
                Task::Errand(errand, answers) => (Ask::Errand(errand), Busy::Errand(answers)),
            };
            let bytes = pack(&ask).expect("просьба это простые данные");
            hand.worker.post_message(&Uint8Array::from(bytes.as_slice())).expect("воркеру можно отдать байты");
            hand.busy = Some(busy);
        }
    }

    fn idle(&self) -> usize {
        self.hands.iter().filter(|hand| hand.busy.is_none()).count().saturating_sub(self.queue.len())
    }
}

/// Строители плиток.
struct TileCrew(Rc<RefCell<Crew>>);

impl TileBuilder for TileCrew {
    fn idle(&self) -> usize {
        self.0.borrow().idle()
    }

    fn start(&mut self, job: TileJob) {
        self.0.borrow_mut().take_on(Task::Tile(job));
    }

    fn take_built(&mut self) -> Vec<BuiltTile> {
        std::mem::take(&mut self.0.borrow_mut().built)
    }

    fn set_size(&mut self, builders: usize) {
        self.0.borrow_mut().set_size(builders);
    }

    fn size(&self) -> usize {
        self.0.borrow().wanted
    }
}

/// Потоки страницы: одна бригада для памятников и рисунков, вторая для плиток.
pub struct Workers {
    kit: Rc<Kit>,
    masters: Rc<RefCell<Crew>>,
    count: usize,
}

impl Workers {
    pub fn new(luggage: Luggage, is_mobile: bool) -> Self {
        let kit = Rc::new(Kit { luggage, is_mobile });
        let cores = window().navigator().hardware_concurrency() as usize;
        let count = cores.saturating_sub(2).clamp(1, 6);
        // каждый воркер держит свою копию города, телефону двух лишних много
        let masters = Crew::gather(Rc::clone(&kit), if is_mobile || count < 2 { 1 } else { 2 });
        let crew = Rc::downgrade(&masters);
        let check = Closure::<dyn FnMut()>::new(move || {
            if let Some(crew) = crew.upgrade() {
                crew.borrow_mut().dismiss_rested();
            }
        });
        let timer = window().set_interval_with_callback_and_timeout_and_arguments_0(check.as_ref().unchecked_ref(), REST_CHECK);
        timer.expect("у страницы есть часы");
        check.forget();
        Self { kit, masters, count }
    }
}

impl Threads for Workers {
    fn count(&self) -> usize {
        self.count
    }

    /// Контору страницы воркерам не отдать, у каждого своя такая же.
    fn run(&self, _: &Arc<Office>, errand: Errand, answers: Answers) {
        self.masters.borrow_mut().take_on(Task::Errand(errand, answers));
    }

    fn tile_builder(&self, _: &Arc<Office>, builders: usize) -> Box<dyn TileBuilder> {
        Box::new(TileCrew(Crew::gather(Rc::clone(&self.kit), builders)))
    }

    fn has_much_memory(&self) -> bool {
        has_much_memory()
    }
}
