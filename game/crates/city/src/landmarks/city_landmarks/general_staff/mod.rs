mod arch;
mod facades;
mod victory_chariot;

use self::arch::{add_rear_arch, add_triumphal_arch};
use self::facades::add_facades;
use self::victory_chariot::{add_chariot_horses, add_chariot_riders};
use shared::geometry::MeshBuilder;

/// Главный штаб с аркой и колесницей
pub fn add_general_staff(mesh: &mut MeshBuilder) {
    add_facades(mesh);
    add_triumphal_arch(mesh);
    add_chariot_horses(mesh);
    add_rear_arch(mesh);
    add_chariot_riders(mesh);
    mesh.at(81.0, -109.0, 36.2);
}
