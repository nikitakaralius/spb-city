//! Люди под огнём: проверки из `client/tests/people` и записанное поведение из `client/tests/golden/people`.

mod bodies;
mod dodging;
#[path = "../weapon/golden.rs"]
#[allow(dead_code)]
mod golden;
mod panic;
mod screen;
mod shooting;
mod stage;
mod street;
