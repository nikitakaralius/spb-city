//! Граф звука по правилам Web Audio: одни и те же узлы в программе и в браузере.
//!
//! В программе его считает свой движок (`native`), в браузере настоящий Web Audio (`web`). Имена и поведение общие.

use std::ops::Deref;

#[cfg(not(target_arch = "wasm32"))]
pub mod journal;
#[cfg(not(target_arch = "wasm32"))]
mod native;
#[cfg(target_arch = "wasm32")]
mod web;

#[cfg(not(target_arch = "wasm32"))]
pub use native::{Analyser, Buffer, Context, Node, Param, Studio, motor::MotorVoice};
#[cfg(target_arch = "wasm32")]
pub use web::{Analyser, Buffer, Context, Node, Param};

macro_rules! nodes {
    ($($(#[$note:meta])* $name:ident { $($param:ident),* })*) => {$(
        $(#[$note])*
        #[derive(Clone)]
        pub struct $name {
            node: Node,
            $(pub $param: Param,)*
        }

        impl Deref for $name {
            type Target = Node;

            fn deref(&self) -> &Node {
                &self.node
            }
        }
    )*};
}

nodes! {
    Gain { gain }
    Filter { frequency, q, gain }
    Panner { pan }
    Compressor {}
    Oscillator { frequency }
    /// Запись; `rate` это скорость, 1 как записано.
    Source { rate }
    Motor { rpm, load }
}

/// Форма колебания.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wave {
    Sine,
    Triangle,
    Sawtooth,
    Square,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FilterKind {
    Lowpass,
    Highpass,
    Bandpass,
    Highshelf,
}

/// Настройка компрессора: порог и мягкость в децибелах, время в секундах.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Press {
    pub threshold: f64,
    pub knee: f64,
    pub ratio: f64,
    pub attack: f64,
    pub release: f64,
}

impl Default for Press {
    fn default() -> Self {
        Self { threshold: -24.0, knee: 30.0, ratio: 12.0, attack: 0.003, release: 0.25 }
    }
}

/// Отметки циклов мотора в его записи, секунды. У каждого набора несколько проездов.
#[derive(Clone, Debug, Default, PartialEq, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MotorCycles {
    pub exhaust_load: Vec<Vec<f64>>,
    pub exhaust_coast: Vec<Vec<f64>>,
    pub intake_load: Vec<Vec<f64>>,
    pub intake_coast: Vec<Vec<f64>>,
}
