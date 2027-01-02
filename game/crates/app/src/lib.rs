//! Игра, собранная из частей. Окно, веб и съёмка без окна это тонкие входы к [`game::Game`].

pub mod bench;
pub mod cover;
pub mod game;
pub mod input;
pub mod launch;
#[cfg(not(target_arch = "wasm32"))]
pub mod native;
pub mod pacing;
pub mod part;
pub mod parts;
pub mod platform;
pub mod screen;
pub mod spy;
pub mod steps;
pub mod viewpoints;
#[cfg(target_arch = "wasm32")]
pub mod web;
pub mod world;
