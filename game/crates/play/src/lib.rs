//! Игра поверх города: оружие, машина игрока, люди под огнём, бой и сеть.

pub mod kill;
pub mod net;
pub mod shots;
pub mod weapon;

// Протокол общий с сервером и ищет разбор байтов в корне своего ящика.
pub(crate) use net::wire;
