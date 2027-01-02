mod colonnade;
mod gate_arch;
mod spire;
mod wings;

use self::colonnade::add_tower_colonnade;
use self::gate_arch::add_gate_arch;
use self::spire::add_spire;
use self::wings::add_wings;
use shared::geometry::MeshBuilder;

/// Адмиралтейство
pub fn add_admiralty(mesh: &mut MeshBuilder) {
    add_wings(mesh);
    add_gate_arch(mesh);
    add_tower_colonnade(mesh);
    add_spire(mesh);
}
