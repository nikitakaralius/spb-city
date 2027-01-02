//! Сверка сети со старой игрой: байты протокола, отпечатки из `game/tools/net-reference.ts` и поведение из `client/tests/net`.

mod city;
mod connection;
mod fight;
mod motion;
mod officers;
mod protocol;
mod seats;
mod seen;
mod session;
mod support;
#[allow(dead_code)]
#[path = "../battle/town.rs"]
mod town;
