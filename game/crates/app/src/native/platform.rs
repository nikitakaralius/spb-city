use crate::platform::{Clock, FileAnswer, Files, Home, Speakers, Storage, Threads};
use chrono::Timelike;
use sound::files::{Files as Records, Folder, Library};
use sound::graph::Context;
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::fs;
use std::io::Write as _;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use world::office::{Abandoned, Answers, Errand, Office};
use world::town::{BuilderThreads, TileBuilder};

/// Часы компьютера.
#[derive(Debug)]
pub struct SystemClock(Instant);

impl Default for SystemClock {
    fn default() -> Self {
        Self(Instant::now())
    }
}

impl Clock for SystemClock {
    fn now(&self) -> f64 {
        self.0.elapsed().as_secs_f64() * 1000.
    }

    #[cfg(unix)]
    fn worked(&self) -> Option<f64> {
        let time = rustix::time::clock_gettime(rustix::time::ClockId::ThreadCPUTime);
        Some(time.tv_sec as f64 * 1000. + time.tv_nsec as f64 / 1e6)
    }

    fn date(&self) -> f64 {
        SystemTime::now().duration_since(UNIX_EPOCH).map_or(0., |since| since.as_secs_f64() * 1000.)
    }

    fn time_of_day(&self) -> (u32, u32) {
        let now = chrono::Local::now();
        (now.hour(), now.minute())
    }
}

/// Колонки компьютера и папка с записями.
#[derive(Debug)]
pub struct SystemSpeakers(pub PathBuf);

impl Speakers for SystemSpeakers {
    fn open(&self) -> Result<(Context, Records), String> {
        let context = Context::speakers()?;
        let records = Library::new(&context, Folder(self.0.clone()));
        Ok((context, Rc::new(records)))
    }
}

/// Файлы игры в папке на диске.
#[derive(Debug)]
pub struct FolderFiles(PathBuf);

impl FolderFiles {
    /// Названная папка, иначе рядом с программой, иначе `client` в исходниках.
    pub fn find(asked: Option<&str>) -> Result<Self, String> {
        let beside = std::env::current_exe().ok().and_then(|program| Some(program.parent()?.to_owned()));
        let places = match asked {
            Some(folder) => vec![PathBuf::from(folder)],
            None => beside
                .into_iter()
                .flat_map(|folder| [folder.join("../Resources"), folder.join("files")])
                .chain([Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../client")])
                .collect(),
        };
        let found = places.iter().find(|folder| folder.join("data/city.bin").is_file());
        found.cloned().map(Self).ok_or_else(|| format!("Нет файла data/city.bin. Искал здесь: {places:?}"))
    }

    pub fn folder(&self) -> &Path {
        &self.0
    }
}

impl Files for FolderFiles {
    fn read(&self, path: &str) -> FileAnswer {
        match fs::read(self.0.join(path)) {
            Ok(bytes) => FileAnswer::Ready(bytes.into()),
            Err(error) => FileAnswer::Failed(error.to_string()),
        }
    }
}

/// Память игрока: один файл JSON в его папке программ.
#[derive(Debug)]
pub struct DiskStorage {
    path: Option<PathBuf>,
    values: RefCell<BTreeMap<String, String>>,
}

fn settings_folder() -> Option<PathBuf> {
    let from = |name: &str| std::env::var_os(name).filter(|value| !value.is_empty()).map(PathBuf::from);
    if cfg!(target_os = "macos") {
        Some(from("HOME")?.join("Library/Application Support"))
    } else if cfg!(windows) {
        from("APPDATA")
    } else {
        from("XDG_DATA_HOME").or_else(|| Some(from("HOME")?.join(".local/share")))
    }
}

impl DiskStorage {
    pub fn open() -> Self {
        Self::at(settings_folder().map(|folder| folder.join("spb-city/player.json")))
    }

    fn at(path: Option<PathBuf>) -> Self {
        let text = path.as_ref().and_then(|path| fs::read_to_string(path).ok());
        let values = text.and_then(|text| serde_json::from_str(&text).ok()).unwrap_or_default();
        Self { path, values: RefCell::new(values) }
    }

    /// Пишет рядом и подменяет: оборванная запись не портит прежнюю.
    fn save(&self) {
        let Some(path) = &self.path else { return };
        let write = || {
            fs::create_dir_all(path.parent().unwrap_or(Path::new(".")))?;
            let fresh = path.with_extension("new");
            fs::write(&fresh, serde_json::to_string_pretty(&*self.values.borrow())?)?;
            fs::rename(fresh, path)
        };
        if let Err(error) = write() {
            eprintln!("Настройки не записались: {error}");
        }
    }
}

impl Storage for DiskStorage {
    fn get(&self, key: &str) -> Option<String> {
        self.values.borrow().get(key).cloned()
    }

    fn set(&self, key: &str, value: &str) {
        let was = self.values.borrow_mut().insert(key.to_owned(), value.to_owned());
        if was.as_deref() != Some(value) {
            self.save();
        }
    }

    fn remove(&self, key: &str) {
        if self.values.borrow_mut().remove(key).is_some() {
            self.save();
        }
    }
}

/// Как часто спрашивать о батарее.
const BATTERY_PAUSE: Duration = Duration::from_secs(30);

/// Следит, от батареи ли работает компьютер. Умеет только macOS, остальные считаются включёнными в сеть.
pub fn watch_battery() -> Arc<AtomicBool> {
    let is_on_battery = Arc::new(AtomicBool::new(false));
    if cfg!(target_os = "macos") {
        let watched = Arc::downgrade(&is_on_battery);
        let watch = move || {
            while let Some(is_on_battery) = watched.upgrade() {
                let Ok(answer) = Command::new("/usr/bin/pmset").args(["-g", "ps"]).output() else { return };
                is_on_battery.store(String::from_utf8_lossy(&answer.stdout).contains("'Battery Power'"), Ordering::Relaxed);
                drop(is_on_battery);
                thread::sleep(BATTERY_PAUSE);
            }
        };
        // без этого потока игра работает так же, только не бережёт батарею
        let _ = thread::Builder::new().name("батарея".into()).spawn(watch);
    }
    is_on_battery
}

type Job = Box<dyn FnOnce() + Send>;

/// Потоки для памятников и рисунков. Сами выходят, когда игра закрыта.
#[derive(Debug)]
pub struct ThreadPool {
    jobs: Sender<Job>,
    count: usize,
}

fn work(jobs: &Mutex<Receiver<Job>>) {
    loop {
        let job = jobs.lock().unwrap_or_else(PoisonError::into_inner).recv();
        let Ok(job) = job else { return };
        // сломанная работа не должна уносить с собой поток: ответа от неё просто не будет
        let _ = catch_unwind(AssertUnwindSafe(job));
    }
}

impl ThreadPool {
    #[expect(clippy::new_without_default, reason = "запускает потоки: пусть это будет видно")]
    pub fn new() -> Self {
        let cores = thread::available_parallelism().map_or(4, usize::from);
        // поток кадра и поток видеокарты остаются свободными
        let count = cores.saturating_sub(2).clamp(1, 6);
        let (jobs, queue) = channel();
        let queue = Arc::new(Mutex::new(queue));
        for number in 0..count {
            let queue = Arc::clone(&queue);
            thread::Builder::new().name(format!("город {number}")).spawn(move || work(&queue)).expect("потоки у системы есть");
        }
        Self { jobs, count }
    }

    fn start(&self, job: Job) {
        let _ = self.jobs.send(job);
    }
}

impl Threads for ThreadPool {
    fn count(&self) -> usize {
        self.count
    }

    fn run(&self, office: &Arc<Office>, errand: Errand, answers: Answers) {
        let office = Arc::clone(office);
        self.start(Box::new(move || {
            let mut hand_over = |done| answers.send(Some(done)).map_err(|_| Abandoned);
            let carried = catch_unwind(AssertUnwindSafe(|| office.carry_out(errand, &mut hand_over)));
            if carried.is_err() {
                let _ = answers.send(None);
            }
        }));
    }

    fn tile_builder(&self, office: &Arc<Office>, builders: usize) -> Box<dyn TileBuilder> {
        let office = Arc::clone(office);
        Box::new(BuilderThreads::open(move || office.generator(), builders))
    }
}

/// Игра открыта программой: своего адреса у неё нет, друзей зовут на сайт.
#[derive(Debug)]
pub struct NativeHome {
    has_clipboard: bool,
    copied: Cell<Option<bool>>,
}

impl NativeHome {
    /// `has_clipboard`: съёмка и проверки чужой буфер обмена не трогают.
    pub const fn new(has_clipboard: bool) -> Self {
        Self { has_clipboard, copied: Cell::new(None) }
    }
}

const SITE: &str = "https://nikitakaralius.github.io/spb-city/?battle";

fn copy(text: &str) -> std::io::Result<bool> {
    let mut copier = Command::new("pbcopy").stdin(Stdio::piped()).spawn()?;
    if let Some(mut inlet) = copier.stdin.take() {
        inlet.write_all(text.as_bytes())?;
    }
    Ok(copier.wait()?.success())
}

impl Home for NativeHome {
    fn host(&self) -> String {
        String::new()
    }

    fn address(&self) -> String {
        SITE.to_owned()
    }

    fn set_address(&self, _: &str) {}

    fn copy(&self, text: &str) {
        self.copied.set(Some(self.has_clipboard && copy(text).unwrap_or(false)));
    }

    fn copied(&self) -> Option<bool> {
        self.copied.take()
    }

    fn reload(&self) -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn storage_reopened_remembers_choice() {
        // Arrange
        let path = std::env::temp_dir().join(format!("spb-city-{}/player.json", std::process::id()));
        let storage = DiskStorage::at(Some(path.clone()));

        // Act
        storage.set("spbgr", "2");
        storage.set("spbgs", "{}");
        storage.remove("spbgs");

        // Assert
        let reopened = DiskStorage::at(Some(path.clone()));
        fs::remove_dir_all(path.parent().expect("папка своя")).expect("папка только что создана");
        assert_eq!((reopened.get("spbgr").as_deref(), reopened.get("spbgs")), (Some("2"), None));
    }

    #[test]
    fn run_broken_job_keeps_pool_working() {
        // Arrange
        let pool = ThreadPool::new();
        let (answers, received) = channel();

        // Act
        for _ in 0..pool.count() * 2 {
            pool.start(Box::new(|| std::panic::resume_unwind(Box::new("так задумано"))));
        }
        pool.start(Box::new(move || answers.send(7).expect("ответа ждут")));

        // Assert
        assert_eq!(received.recv(), Ok(7));
    }
}
