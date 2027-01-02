//! Машина игрока и аварии: записанное поведение из `client/tests/golden/car` и правила из `client/tests/car`.

mod boarding;
mod cockpit;
mod crash;
mod delivery;
mod driving;
mod finder;
#[path = "../../../world/tests/physics/golden.rs"]
mod golden;
#[path = "../../../city/tests/plan_kit/mod.rs"]
mod plan_kit;
mod rides;
mod street;
