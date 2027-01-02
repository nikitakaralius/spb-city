//! Памятники: дворцы, соборы, мосты, корабли. Каждый строится своей функцией в общий сборщик.

pub mod bronze_horseman;
pub mod carved_door;
pub mod cathedrals;
pub mod cells;
pub mod central_buildings;
pub mod central_sights;
pub mod city_landmarks;
pub mod construction;
pub mod core_scene;
pub mod economics_university;
pub mod elagin_palace;
pub mod facade_kit;
pub mod famous_buildings;
pub mod historic_buildings;
pub mod ioannovsky_convent;
mod kit;
pub mod konstantinovsky_palace;
pub mod lakhta_center;
pub mod nakhimov_school;
pub mod nevsky_bridge;
pub mod outer_landmarks;
pub mod petrograd_monument;
pub mod petrogradsky_islands;
pub mod ships;
pub mod statue_models;
pub mod stock_exchange;
pub mod summer_garden;
pub mod tall_masts;
pub mod triumphal_gates;

pub use kit::{add_clock_face, add_flat_roof, add_guard, align_to_edge, align_to_edge_with_offset, octagon};
