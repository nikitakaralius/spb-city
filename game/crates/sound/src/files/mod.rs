//! Записи игры: просишь по имени, играешь, когда загрузилась.

use std::rc::Rc;
use std::sync::{Arc, OnceLock};

use crate::graph::Buffer;

#[cfg(not(target_arch = "wasm32"))]
mod native;
#[cfg(target_arch = "wasm32")]
mod web;

#[cfg(not(target_arch = "wasm32"))]
pub use native::{Folder, Library, Store};
#[cfg(target_arch = "wasm32")]
pub use web::Library;

/// То, что ещё грузится.
pub struct Pending<Value>(Arc<OnceLock<Option<Value>>>);

impl<Value> Clone for Pending<Value> {
    fn clone(&self) -> Self {
        Self(Arc::clone(&self.0))
    }
}

impl<Value> Default for Pending<Value> {
    fn default() -> Self {
        Self(Arc::default())
    }
}

impl<Value> Pending<Value> {
    /// Уже загруженное; `None` значит, что такой записи нет.
    pub fn ready(value: Option<Value>) -> Self {
        Self(Arc::new(OnceLock::from(value)))
    }

    pub fn get(&self) -> Option<&Value> {
        self.0.get()?.as_ref()
    }

    /// Загрузка кончилась, удачно или нет.
    pub fn is_settled(&self) -> bool {
        self.0.get().is_some()
    }

    fn settle(&self, value: Option<Value>) {
        // отвечают один раз, второй ответ взяться неоткуда
        let _ = self.0.set(value);
    }
}

/// Откуда берутся записи. В игре это `Library`, в проверках что угодно.
pub trait Shelf {
    /// Запись по имени без `.m4a`, например `city/bell`.
    fn clip(&self, name: &str) -> Pending<Buffer>;

    /// Текстовый файл по имени с окончанием.
    fn text(&self, file: &str) -> Pending<String>;
}

pub type Files = Rc<dyn Shelf>;
