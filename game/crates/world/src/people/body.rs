pub mod cloth;
mod collars;
mod hair_and_hat;
pub mod hand;
mod head_and_neck;
mod hood;
mod jacket_details;
pub mod legs;
pub mod outfit;
mod shoe;
mod skirt_and_belt;
pub mod sleeves;
mod torso;
pub mod torso_shape;
mod torso_surface;
mod vest;

use cloth::Wear;
use outfit::{BodyOptions, CoatLength, Outfit};

use super::accessories::add_accessories;
use super::mesh_builder::PersonMesh;

/// Ворот, лацканы, карманы, капюшон: всё, что лежит поверх ткани вблизи.
fn add_clothing_details(mesh: &mut PersonMesh, outfit: &Outfit) {
    let (person, wear) = (outfit.person, outfit.person.wear);
    if outfit.has_round_neck {
        collars::add_round_neck(mesh, outfit);
    }
    collars::add_folded_collars(mesh, outfit);
    if matches!(wear, Wear::Suit | Wear::Coat) && !person.has_vest {
        jacket_details::add_lapels(mesh, outfit);
    }
    if person.has_sash {
        jacket_details::add_sash(mesh, outfit);
    }
    if (outfit.has_coat() && wear != Wear::Puff) || wear == Wear::Suit {
        jacket_details::add_pocket_flaps(mesh, outfit);
    }
    if (wear == Wear::Zip && !person.has_hood) || wear == Wear::Puff {
        collars::add_stand_collar(mesh, outfit);
    }
    if person.has_hood {
        hood::add_hood(mesh, outfit);
    }
    if wear == Wear::Zip && person.has_hood && !person.has_vest {
        hood::add_hoodie_pocket(mesh, outfit);
    }
}

/// Вся сетка человека: голова, одежда, руки, ноги, вещи.
pub fn build_person(person: &BodyOptions, is_detailed: bool) -> PersonMesh {
    let mut mesh = PersonMesh::default();
    let is_low_detail = !is_detailed;
    let outfit = Outfit::new(person, is_low_detail);
    head_and_neck::add_head_and_neck(&mut mesh, &outfit);
    hair_and_hat::add_hair_and_hat(&mut mesh, &outfit);
    torso::add_torso(&mut mesh, &outfit);
    if is_low_detail {
        collars::add_simple_collar(&mut mesh, &outfit);
    } else {
        add_clothing_details(&mut mesh, &outfit);
    }
    if outfit.has_skirt() && person.coat != CoatLength::Long {
        skirt_and_belt::add_skirt(&mut mesh, &outfit);
    }
    if person.is_tucked && outfit.has_skirt() && !is_low_detail {
        skirt_and_belt::add_waistband(&mut mesh, &outfit);
    }
    if person.has_belt && !outfit.has_skirt() {
        skirt_and_belt::add_belt(&mut mesh, &outfit);
    }
    if person.has_vest {
        vest::add_vest(&mut mesh, &outfit);
    }
    for side in [1.0, -1.0] {
        sleeves::add_sleeves(&mut mesh, &outfit, side);
        hand::add_hand(&mut mesh, side, person, is_low_detail);
    }
    for side in [1.0, -1.0] {
        legs::add_legs(&mut mesh, &outfit, side);
        shoe::add_shoe(&mut mesh, side, person, is_low_detail);
    }
    add_accessories(&mut mesh, person, is_low_detail);
    mesh
}
