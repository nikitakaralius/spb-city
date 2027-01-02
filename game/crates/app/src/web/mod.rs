//! Вход для страницы: холст, загрузка по сети и воркеры вместо потоков.

mod crew;
mod listen;
mod page;
mod phone_keyboard;
mod platform;
mod worker;

use js_sys::{Uint8Array, WebAssembly};
use wasm_bindgen::prelude::*;
use web_sys::HtmlCanvasElement;

pub use platform::{BrowserStorage, PageClock, SiteFiles};
use page::Spy;

/// Что страница уже скачала, пока показывала загрузку.
#[wasm_bindgen]
pub struct Luggage {
    pub(crate) module: WebAssembly::Module,
    pub(crate) city: Uint8Array,
    pub(crate) routes: Uint8Array,
}

#[wasm_bindgen]
impl Luggage {
    /// module: эта же игра, собранная браузером; из неё поднимаются воркеры.
    #[wasm_bindgen(constructor)]
    pub fn new(module: WebAssembly::Module, city: Uint8Array, routes: Uint8Array) -> Self {
        Self { module, city, routes }
    }
}

/// Запускает игру на холсте. Ответ приходит, когда нарисован первый кадр.
#[wasm_bindgen]
pub async fn play(canvas: HtmlCanvasElement, luggage: Luggage) -> Result<Spy, JsValue> {
    page::open(canvas, luggage).await.map_err(|reason| JsValue::from_str(&reason))
}

/// Зовёт воркер, когда получил свой город.
#[wasm_bindgen]
pub fn serve(city: Vec<u8>, routes: Vec<u8>, is_mobile: bool) -> Result<(), JsValue> {
    worker::serve(&city, &routes, is_mobile).map_err(|reason| JsValue::from_str(&reason))
}

pub(crate) fn window() -> web_sys::Window {
    web_sys::window().expect("игра идёт на странице")
}

pub(crate) fn complain(words: &str) {
    web_sys::console::error_1(&words.into());
}
