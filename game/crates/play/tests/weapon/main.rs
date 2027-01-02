//! Сверка оружия со старой игрой: записанное поведение из `client/tests/golden` и отпечатки из `game/tools/weapon-reference.ts`.

mod air;
mod balance;
mod crates;
mod golden;
mod gun;
mod hands;
#[cfg(not(target_arch = "wasm32"))]
mod layers;
mod loot;
mod models;
mod modules;
mod recoil;
mod reload;
mod rig;
mod screens;
mod shots;
mod spread;
mod support;
