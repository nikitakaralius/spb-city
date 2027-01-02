//! Машина игрока и аварии: записанное поведение из `client/tests/golden/car` и правила из `client/tests/car`.

mod crash;
mod driving;
mod finder;
#[path = "../../../world/tests/physics/golden.rs"]
mod golden;
mod street;
