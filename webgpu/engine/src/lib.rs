//! Рисует то, что просит игра: она присылает список команд, здесь он превращается в вызовы видеокарты.

pub mod commands;
pub mod gpu;
#[cfg(target_arch = "wasm32")]
pub mod page;
pub mod pipelines;
mod questions;
pub mod textures;
mod tools;
