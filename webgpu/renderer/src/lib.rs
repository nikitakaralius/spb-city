//! Кусок Невского на wgpu: та же геометрия и те же шейдеры, что в игре.

pub mod choose;
pub mod city;
pub mod clusters;
pub mod cornices;
pub mod culling;
pub mod geometry;
pub mod lights;
pub mod materials;
pub mod renderer;
pub mod shadows;
pub mod signal;
pub mod textures;
pub mod view;
pub mod weather;

#[cfg(target_arch = "wasm32")]
mod page;
