mod deck;
mod funnels_and_masts;
mod guns;
mod hull;
mod kit;

use crate::landmarks::city_landmarks::aurora_cruiser::deck::{add_anchor, add_boats, add_bridge, add_cabins, add_vents};
use crate::landmarks::city_landmarks::aurora_cruiser::funnels_and_masts::{add_funnels, add_masts, add_rigging};
use crate::landmarks::city_landmarks::aurora_cruiser::guns::{add_deck_guns, add_side_guns};
use crate::landmarks::city_landmarks::aurora_cruiser::hull::{add_hull, add_portholes, add_side_railings};
use crate::landmarks::city_landmarks::colors::LAMP_GOLD;
use shared::geometry::MeshBuilder;

/// Крейсер «Аврора»
pub fn add_aurora_cruiser(mesh: &mut MeshBuilder) {
    mesh.at(1227.3, 1823.5, -66.0);
    add_hull(mesh);
    for side in [1.0, -1.0] {
        add_portholes(mesh, side);
        add_side_railings(mesh, side);
        add_side_guns(mesh, side);
        add_boats(mesh, side);
        add_vents(mesh, side);
        add_anchor(mesh, side);
    }
    add_deck_guns(mesh);
    add_bridge(mesh);
    add_cabins(mesh);
    add_funnels(mesh);
    add_masts(mesh);
    add_rigging(mesh);
    mesh.ball(60.9, 7.4, 0.0, [0.5, 0.9, 0.45], 11.0, LAMP_GOLD, 14).solid(0.0, 0.0, 122.0, 13.0);
}
