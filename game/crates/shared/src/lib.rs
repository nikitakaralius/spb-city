//! Общее для всей игры: числа как в JavaScript, векторы, сборщик сеток.

// в игре оборот часто записан как 6.2832, точная постоянная дала бы другие числа
#![allow(clippy::approx_constant)]

pub mod art;
pub mod city;
pub mod digest;
pub mod driving;
pub mod geometry;
pub mod js;
pub mod landmarks;
pub mod math;
pub mod motion;
pub mod parcel;
pub mod people;
pub mod places;
pub mod random;
pub mod shader_text;
pub mod traffic;
pub mod view;

/// Сторона карты света фонарей.
pub const LAMP_MAP_SIZE: u32 = 12288;
