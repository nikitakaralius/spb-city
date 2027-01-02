//! Дальние памятники: вокзалы, порт, библиотека, дома на ножках, ЗСД, фонтаны, Московская площадь.

use shared::geometry::MeshBuilder;

pub mod fountain_basins;
pub mod ice_palace;
pub mod kirovsky_zavod_pavilion;
mod kit;
pub mod ladozhsky_station;
pub mod lavra_towers;
pub mod moscow_square;
pub mod national_library;
pub mod sea_terminal;
pub mod sevkabel_port;
pub mod stilt_houses;
pub mod vasilievsky_colonnade;
pub mod western_diameter;

/// Корпуса дальних памятников.
pub fn add_landmark_shells(mesh: &mut MeshBuilder) {
    ladozhsky_station::add_ladozhsky_station(mesh);
    sea_terminal::add_sea_terminal(mesh);
    national_library::add_national_library(mesh);
    sevkabel_port::add_sevkabel_port(mesh);
    kirovsky_zavod_pavilion::add_kirovsky_zavod_pavilion(mesh);
    vasilievsky_colonnade::add_vasilievsky_colonnade(mesh);
    stilt_houses::add_stilt_houses(mesh);
    ice_palace::add_ice_palace(mesh);
    lavra_towers::add_lavra_towers(mesh);
}

/// То, что лежит на земле: двор порта и чаши фонтанов.
pub fn add_landmark_ground(mesh: &mut MeshBuilder) {
    sevkabel_port::add_sevkabel_yard(mesh);
    fountain_basins::add_fountain_basins(mesh);
}
