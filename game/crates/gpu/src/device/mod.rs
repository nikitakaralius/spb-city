//! Видеокарта: буферы, картинки, конвейеры и выполнение накопленных команд.

mod carrier;
mod commands;
mod gpu;
#[cfg(target_arch = "wasm32")]
mod hooks;
mod open;
mod pipelines;
mod questions;
mod resources;
mod tools;

pub use open::OpenError;
pub use questions::Question;

pub(crate) use commands::{Command, Commands, Draw, DrawBuffers, Pass, Rect};
pub(crate) use gpu::{Gpu, Picture};
pub(crate) use open::{Complaints, Opened, Window, open};
pub(crate) use pipelines::{Class, DepthState, PipelineId, Program, ProgramId, Row, State};
pub(crate) use questions::{Answers, Questions};
pub(crate) use resources::{Bindings, GpuBuffer, Image, ImageShape, Trash};
