//! Дым из ствола: клубы после выстрела и струйка из горячего ствола.

mod quads;
mod simulation;

pub use quads::{SmokeView, puff_quads, wisp_quads};
pub use simulation::{Drifting, Puff, Smoke, Wisp};
