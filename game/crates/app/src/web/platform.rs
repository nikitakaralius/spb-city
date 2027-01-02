use super::window;
use crate::platform::{Clock, FileAnswer, Files, Home, Speakers, Storage};
use js_sys::{ArrayBuffer, Date, Promise, Uint8Array};
use sound::files::{Files as Records, Library};
use sound::graph::Context;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Weak};
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_sys::Response;

/// Часы страницы. Отсчёт с её открытия.
#[derive(Clone, Copy, Debug)]
pub struct PageClock;

impl Clock for PageClock {
    fn now(&self) -> f64 {
        window().performance().map_or(0., |clock| clock.now())
    }

    fn date(&self) -> f64 {
        Date::now()
    }

    fn time_of_day(&self) -> (u32, u32) {
        let now = Date::new_0();
        (now.get_hours(), now.get_minutes())
    }
}

/// Звук страницы; записи она качает сама.
#[derive(Clone, Copy, Debug)]
pub struct PageSpeakers;

impl Speakers for PageSpeakers {
    fn open(&self) -> Result<(Context, Records), String> {
        let context = Context::speakers()?;
        let records = Library::new(&context, "sounds/");
        Ok((context, Rc::new(records)))
    }
}

enum Loading {
    Going,
    /// Приехал, но его ещё не спрашивали.
    Arrived(Arc<[u8]>),
    /// Отдан. Пока он нужен игре, второй раз не качаем.
    Given(Weak<[u8]>),
    Failed(String),
}

/// Файлы рядом со страницей.
#[derive(Default)]
pub struct SiteFiles(Rc<RefCell<HashMap<String, Loading>>>);

/// Сеть моргнула: просит ещё раз, а не оставляет игрока без оружия до конца игры.
const TRIES: u32 = 4;

async fn fetch_stubbornly(path: &str) -> Result<Arc<[u8]>, JsValue> {
    let mut attempt = 1;
    loop {
        match fetch(path).await {
            Err(_) if attempt < TRIES => pause(1000 * attempt as i32).await,
            answer => return answer,
        }
        attempt += 1;
    }
}

pub async fn pause(time: i32) {
    let _ = JsFuture::from(Promise::new(&mut |done, _| {
        let _ = window().set_timeout_with_callback_and_timeout_and_arguments_0(&done, time);
    }))
    .await;
}

async fn fetch(path: &str) -> Result<Arc<[u8]>, JsValue> {
    let response: Response = JsFuture::from(window().fetch_with_str(path)).await?.dyn_into()?;
    if !response.ok() {
        return Err(format!("ответ {}", response.status()).into());
    }
    let buffer: ArrayBuffer = JsFuture::from(response.array_buffer()?).await?.dyn_into()?;
    Ok(Uint8Array::new(&buffer).to_vec().into())
}

impl Files for SiteFiles {
    fn read(&self, path: &str) -> FileAnswer {
        let mut files = self.0.borrow_mut();
        match files.get(path) {
            Some(Loading::Going) => return FileAnswer::Waiting,
            Some(Loading::Failed(reason)) => return FileAnswer::Failed(reason.clone()),
            Some(Loading::Arrived(bytes)) => {
                let bytes = Arc::clone(bytes);
                files.insert(path.to_owned(), Loading::Given(Arc::downgrade(&bytes)));
                return FileAnswer::Ready(bytes);
            }
            Some(Loading::Given(held)) => {
                if let Some(bytes) = held.upgrade() {
                    return FileAnswer::Ready(bytes);
                }
            }
            None => {}
        }
        files.insert(path.to_owned(), Loading::Going);
        let (files, path) = (Rc::clone(&self.0), path.to_owned());
        spawn_local(async move {
            let answer = match fetch_stubbornly(&path).await {
                Ok(bytes) => Loading::Arrived(bytes),
                Err(error) => Loading::Failed(error.as_string().unwrap_or_else(|| format!("{error:?}"))),
            };
            files.borrow_mut().insert(path, answer);
        });
        FileAnswer::Waiting
    }
}

/// `localStorage`. Если браузер его не даёт, игра просто ничего не помнит.
#[derive(Clone, Copy, Debug)]
pub struct BrowserStorage;

fn shelf() -> Option<web_sys::Storage> {
    window().local_storage().ok().flatten()
}

impl Storage for BrowserStorage {
    fn get(&self, key: &str) -> Option<String> {
        shelf()?.get_item(key).ok().flatten()
    }

    fn set(&self, key: &str, value: &str) {
        if let Some(shelf) = shelf() {
            let _ = shelf.set_item(key, value);
        }
    }

    fn remove(&self, key: &str) {
        if let Some(shelf) = shelf() {
            let _ = shelf.remove_item(key);
        }
    }
}

#[wasm_bindgen(inline_js = r#"
export const watchBattery = (tell) => {
  navigator.getBattery?.().then((battery) => {
    const say = () => tell(!battery.charging);
    battery.addEventListener('chargingchange', say);
    say();
  }, () => {});
};
export const deviceMemory = () => navigator.deviceMemory ?? 8;
"#)]
extern "C" {
    #[wasm_bindgen(js_name = watchBattery)]
    fn tell_battery(tell: &Closure<dyn FnMut(bool)>);
    #[wasm_bindgen(js_name = deviceMemory)]
    fn device_memory() -> f64;
}

/// Следит, от батареи ли работает устройство. Кто не говорит, тот считается включённым в сеть.
pub fn watch_battery() -> Arc<AtomicBool> {
    let is_on_battery = Arc::new(AtomicBool::new(false));
    let noted = Arc::clone(&is_on_battery);
    let tell = Closure::new(move |is_draining| noted.store(is_draining, Ordering::Relaxed));
    tell_battery(&tell);
    tell.forget();
    is_on_battery
}

/// Памяти больше 4 ГБ. Кто не говорит, у того, считаем, много.
pub fn has_much_memory() -> bool {
    device_memory() > 4.
}

/// Управляют пальцем.
pub fn is_mobile() -> bool {
    window().match_media("(pointer:coarse)").ok().flatten().is_some_and(|query| query.matches())
}

/// Страница, на которой открыта игра.
#[derive(Debug, Default)]
pub struct PageHome {
    copied: Rc<Cell<Option<bool>>>,
    /// Игра сама уходит со страницы.
    pub(super) is_reloading: Rc<Cell<bool>>,
}

impl Home for PageHome {
    fn host(&self) -> String {
        window().location().hostname().unwrap_or_default()
    }

    fn address(&self) -> String {
        window().location().href().unwrap_or_default()
    }

    fn set_address(&self, address: &str) {
        if let Ok(history) = window().history() {
            let _ = history.replace_state_with_url(&JsValue::NULL, "", Some(address));
        }
    }

    fn copy(&self, text: &str) {
        let (written, copied) = (window().navigator().clipboard().write_text(text), Rc::clone(&self.copied));
        spawn_local(async move { copied.set(Some(JsFuture::from(written).await.is_ok())) });
    }

    fn copied(&self) -> Option<bool> {
        self.copied.take()
    }

    fn reload(&self) -> bool {
        self.is_reloading.set(true);
        window().location().reload().is_ok()
    }
}
