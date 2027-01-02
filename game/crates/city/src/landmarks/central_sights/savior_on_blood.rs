mod apses;
mod bell_tower;
pub(super) mod brick_decor;
mod central_tent;
mod corner_domes;
mod main_body;

use self::apses::add_apses;
use self::bell_tower::add_bell_tower;
use self::brick_decor::place_at;
use self::central_tent::add_central_tent;
use self::corner_domes::add_corner_domes;
use self::main_body::add_main_body;
use shared::geometry::MeshBuilder;

/// Спас на Крови: кокошники, шатёр, купола, колокольня.
pub fn build_savior_on_blood(builder: &mut MeshBuilder) {
    place_at(builder, 0.0, 0.0, 0.0);
    add_main_body(builder);
    add_apses(builder);
    add_central_tent(builder);
    add_corner_domes(builder);
    add_bell_tower(builder);
    builder.solid(1.0, 0.0, 52.0, 33.0).round(-24.0, 0.0, 8.0);
}
