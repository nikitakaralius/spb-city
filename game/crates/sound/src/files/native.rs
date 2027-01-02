use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, OnceLock, PoisonError, Weak};
use std::thread;

use super::{Pending, Shelf};
use crate::decode::decode_at;
use crate::graph::{Buffer, Context};

const WORKERS: usize = 3;

/// Где лежат файлы: папка, упаковка программы, память.
pub trait Store: Send + Sync {
    /// Путь внутри `sounds`, например `city/bell.m4a`.
    fn read(&self, path: &str) -> Result<Vec<u8>, String>;
}

/// Обычная папка `sounds`.
pub struct Folder(pub PathBuf);

impl Store for Folder {
    fn read(&self, path: &str) -> Result<Vec<u8>, String> {
        std::fs::read(self.0.join(path)).map_err(|error| error.to_string())
    }
}

type Job = Box<dyn FnOnce() + Send>;

/// Читает и распаковывает записи в стороне от игры. Одну и ту же запись, пока она кому-то нужна, держит в одном экземпляре.
pub struct Library {
    store: Arc<dyn Store>,
    jobs: Sender<Job>,
    rate: f64,
    clips: RefCell<HashMap<String, Weak<OnceLock<Option<Buffer>>>>>,
}

fn work(jobs: &Mutex<Receiver<Job>>) {
    loop {
        let job = jobs.lock().unwrap_or_else(PoisonError::into_inner).recv();
        let Ok(job) = job else { return };
        job();
    }
}

fn or_complain<Value>(file: &str, result: Result<Value, String>) -> Option<Value> {
    result.inspect_err(|error| eprintln!("Звук {file}: {error}")).ok()
}

impl Library {
    pub fn new(context: &Context, store: impl Store + 'static) -> Self {
        let (jobs, inbox) = channel::<Job>();
        let inbox = Arc::new(Mutex::new(inbox));
        for _ in 0..WORKERS {
            let inbox = Arc::clone(&inbox);
            thread::spawn(move || work(&inbox));
        }
        Self { store: Arc::new(store), jobs, rate: context.rate(), clips: RefCell::default() }
    }

    fn load<Value: Send + Sync + 'static>(&self, pending: &Pending<Value>, file: String, open: impl FnOnce(Vec<u8>) -> Result<Value, String> + Send + 'static) {
        let (store, answer) = (Arc::clone(&self.store), pending.clone());
        let job: Job = Box::new(move || answer.settle(or_complain(&file, store.read(&file).and_then(open))));
        if self.jobs.send(job).is_err() {
            pending.settle(None);
        }
    }
}

impl Shelf for Library {
    fn clip(&self, name: &str) -> Pending<Buffer> {
        if let Some(held) = self.clips.borrow().get(name).and_then(Weak::upgrade) {
            return Pending(held);
        }
        let pending = Pending::default();
        let (title, rate) = (name.to_owned(), self.rate);
        self.load(&pending, format!("{name}.m4a"), move |file| Ok(Buffer::new(&title, decode_at(&file, rate)?, rate)));
        let mut clips = self.clips.borrow_mut();
        clips.retain(|_, clip| clip.strong_count() > 0);
        clips.insert(name.to_owned(), Arc::downgrade(&pending.0));
        pending
    }

    fn text(&self, file: &str) -> Pending<String> {
        let pending = Pending::default();
        self.load(&pending, file.to_owned(), |bytes| String::from_utf8(bytes).map_err(|error| error.to_string()));
        pending
    }
}

impl<Value> Pending<Value> {
    /// Ждёт загрузки. Игре так нельзя, она бы замерла; это для проверок и записи звука в файл.
    pub fn wait(&self) -> Option<&Value> {
        self.0.wait().as_ref()
    }
}
