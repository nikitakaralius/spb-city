//! Игра вместе с другими: связь с сервером, где остальные игроки и что они делают.

pub mod address;
pub mod body;
pub mod cabin;
pub mod city;
pub mod clock;
pub mod fight;
pub mod figures;
pub mod gait;
pub mod guest_cars;
pub mod guests;
pub mod guns;
pub mod link;
pub mod movement;
#[cfg(not(target_arch = "wasm32"))]
pub mod native;
pub mod nickname;
pub mod officers;
pub mod peers;
pub mod pilot;
/// Сообщения сервера и игры. Файл общий с сервером.
#[rustfmt::skip]
#[allow(clippy::all)]
#[path = "../../../../../server/src/protocol.rs"]
pub mod protocol;
pub mod rams;
pub mod report;
pub mod ropes;
pub mod roster;
pub mod screen;
pub mod secrecy;
pub mod session;
pub mod slides;
pub mod track;
pub mod troupe;
#[cfg(target_arch = "wasm32")]
pub mod web;
pub mod wire;

pub use movement::Movement;
