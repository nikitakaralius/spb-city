//! Рисование: превращает сцену в команды видеокарте и помнит всё, что можно не готовить заново.

mod buffers;
mod chunks;
#[cfg(all(test, not(target_arch = "wasm32")))]
mod drawing_tests;
mod draws;
mod eye_clip;
mod images;
mod items;
mod numbers;
mod overlay;
mod programs;
mod recorder;
mod renderer;
mod slicing;
mod states;

pub use items::{Item, OpaqueSort};
pub use overlay::Overlay;
#[cfg(not(target_arch = "wasm32"))]
pub use renderer::Snapshot;
pub use renderer::{Counters, Renderer, Stats};

pub(crate) use draws::{Known, Use};
pub(crate) use images::StoredTarget;
