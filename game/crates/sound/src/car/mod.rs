//! Звук машины игрока и аварий.

mod crash;
mod mix;
mod noise;
mod sound;
mod voice;

pub use self::crash::{CrashSound, Earshot};
pub use self::mix::{CABIN, RoadMix, Rolling, STREET, Seat, TyreMix, ignition_rpm, mix_road, mix_tyres};
pub use self::noise::{CrashNoise, Listener, SlidingBody};
pub use self::sound::{CarSound, HeardDrive};
pub use self::voice::{CarVoice, Driving};
