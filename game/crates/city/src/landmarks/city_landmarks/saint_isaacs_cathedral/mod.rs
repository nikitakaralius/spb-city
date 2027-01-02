mod bell_towers;
mod body;
mod colors;
mod dome;
mod porticoes;

use self::bell_towers::add_bell_towers;
use self::body::{add_body, add_facade_sides};
use self::dome::add_dome;
use self::porticoes::{add_main_portico, add_side_portico};
use shared::geometry::MeshBuilder;

/// Исаакиевский собор
pub fn add_saint_isaacs_cathedral(mesh: &mut MeshBuilder) {
    mesh.at(-538.5, -552.3, 36.6);
    add_body(mesh);
    for turn in [0.0, 180.0] {
        mesh.at(-538.5, -552.3, 36.6 + turn);
        add_facade_sides(mesh);
        add_main_portico(mesh);
        mesh.at(-538.5, -552.3, 36.6 + turn + 90.0);
        add_side_portico(mesh);
        add_bell_towers(mesh, turn);
    }
    mesh.at(-538.5, -552.3, 36.6);
    add_dome(mesh);
    mesh.solid(0.0, 0.0, 82.0, 54.0).solid(0.0, 0.0, 48.0, 80.0);
}
