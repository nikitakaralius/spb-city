//! Сцены звука в настоящем браузере. Собирает и проверяет `node game/tools/sound-reference.ts --rust`.
#![cfg(target_arch = "wasm32")]

#[path = "../tests/support/mod.rs"]
mod support;

use std::rc::Rc;

use sound::files::{Files, Library};
use sound::graph::Context;
use support::town;
use wasm_bindgen::prelude::wasm_bindgen;
use web_sys::BaseAudioContext;

#[wasm_bindgen]
pub struct Stage(town::Stage);

#[wasm_bindgen]
impl Stage {
    #[wasm_bindgen(constructor)]
    pub fn new(context: BaseAudioContext, scene: &str) -> Self {
        let context = Context::over(context);
        let files: Files = Rc::new(Library::new(&context, "sounds/"));
        Self(town::Stage::new(&serde_json::from_str(scene).unwrap(), context, &files))
    }

    pub fn step(&mut self, step: usize) {
        self.0.step(step);
    }
}
