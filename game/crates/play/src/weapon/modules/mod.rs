//! Сменные модули: какие бывают, куда встают, что меняют и какие игрок нашёл.

mod build;
mod catalog;
mod mounts;
mod options;
mod rounds;
mod sights;
mod stash;
mod workshop;

pub use build::{Assembled, Fitted, Modules, build_title, standard_magazine, standard_parts};
pub use catalog::{Factors, Icon, ModuleOption, ModulePart, Moved, Rack, Row, Side, Swap, ViewChange, WeaponChange, rack};
pub use mounts::{Mount, Stretch, mount};
pub use rounds::voice_of;
pub use sights::{SightKind, sight};
pub use stash::{Stash, find_options, find_title};
