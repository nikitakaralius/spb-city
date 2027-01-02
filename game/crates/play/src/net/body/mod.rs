//! Тело игрока, которого ведёт другая игра: ноги, руки с оружием, падение.

mod arms;
mod death;
mod legs;
mod motion;
mod pose;

pub use arms::{Hands, Held, hold_weapon, swing_arms, towards};
pub use death::death_pose;
pub use legs::{Foot, Hips, Lowness, bend_leg, plan_legs, settle};
pub use motion::{Body, Seen, cadence_of, course_of, duty_of};
pub use pose::{Stand, body_pose};
