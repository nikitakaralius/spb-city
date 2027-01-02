pub mod divo_ostrov;
pub mod kamenny_island;
pub mod kamenny_island_church;
pub mod mast_towers;
pub mod metro_pavilions;
pub mod petrograd_houses;
pub mod place_between;
pub mod roller_coaster;
pub mod sytny_market;

use crate::landmarks::petrogradsky_islands::divo_ostrov::add_divo_ostrov;
use crate::landmarks::petrogradsky_islands::kamenny_island::{add_kamenny_island_palace, add_kamenny_island_theatre};
use crate::landmarks::petrogradsky_islands::kamenny_island_church::add_kamenny_island_church;
use crate::landmarks::petrogradsky_islands::mast_towers::add_mast_towers;
use crate::landmarks::petrogradsky_islands::metro_pavilions::{add_chernaya_rechka_pavilion, add_gorkovskaya_pavilion};
use crate::landmarks::petrogradsky_islands::petrograd_houses::{add_green_corner_dome, add_ochre_facade, add_owl_house};
use crate::landmarks::petrogradsky_islands::sytny_market::add_sytny_market;
use shared::geometry::MeshBuilder;

/// Памятники Петроградской стороны, Крестовского и Каменного островов
pub fn add_island_landmarks(mesh: &mut MeshBuilder) {
    add_divo_ostrov(mesh);
    add_gorkovskaya_pavilion(mesh);
    add_kamenny_island_theatre(mesh);
    add_kamenny_island_palace(mesh);
    add_sytny_market(mesh);
    add_kamenny_island_church(mesh);
    add_mast_towers(mesh);
    add_owl_house(mesh);
    add_green_corner_dome(mesh);
    add_ochre_facade(mesh);
    add_chernaya_rechka_pavilion(mesh);
}
