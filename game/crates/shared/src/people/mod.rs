//! Люди: поза и её расчёт по шагу, прицелу и самокату.

mod gait;
mod pose;

pub use gait::{Aim, Gait, Legs, STILL, aim_pose, legs, ride_pose, walk_pose};
pub use pose::{Grip, GripRoot, Pose, mix_pose};

/// Предмет списка по доле от 0 до 1. Единица снова даёт первый.
pub fn pick_at<Item>(list: &[Item], t: f64) -> &Item {
    &list[(t * list.len() as f64).floor() as usize % list.len()]
}
