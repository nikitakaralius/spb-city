mod altar_dome;
mod bell_tower;
mod kit;
mod nave;
mod west_front;

use self::altar_dome::add_altar_dome;
use self::bell_tower::{add_spire, add_tower_body, add_tower_tiers};
use self::kit::{BASE_YAW, TOWER_X};
use self::nave::{add_nave_body, add_nave_windows};
use self::west_front::add_west_front;
use shared::geometry::MeshBuilder;

/// Петропавловский собор: неф, колокольня со шпилем и ангелом.
pub fn build_peter_and_paul_cathedral(builder: &mut MeshBuilder) {
    builder.at(37.1, 1240.9, BASE_YAW);
    add_nave_body(builder);
    let tower_origin = builder.to_scene(TOWER_X, 0.0);
    let nave_origin = builder.to_scene(2.0, 0.0);
    add_nave_windows(builder, nave_origin);
    add_tower_body(builder);
    builder.at(tower_origin[0], -tower_origin[1], BASE_YAW - 90.0);
    add_west_front(builder);
    add_tower_tiers(builder, tower_origin);
    add_spire(builder);
    add_altar_dome(builder);
    builder.solid(2.0, 0.0, 62.0, 30.0).solid(TOWER_X, 0.0, 17.0, 27.0);
}
