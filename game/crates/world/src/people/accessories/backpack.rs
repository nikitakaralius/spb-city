use super::{TORSO_BONES, chest_z};
use crate::people::body::outfit::BodyOptions;
use crate::people::mesh_builder::{Ends, Material, Paint, PersonMesh, Slot, paint, squared_ring};

fn add_strap(mesh: &mut PersonMesh, person: &BodyOptions, x: f64, paint: Paint) {
    let thickness = person.wear.thickness();
    let node = |spread: f64, y: f64, radius: f64| [x * spread, y, chest_z(person, x * spread, y, 0.006), radius];
    let path = [
        [x * 0.75, 1.485 + thickness * 0.4, -0.035, 0.012],
        [x * 0.86, 1.482 + thickness * 0.4, 0.012, 0.012],
        node(0.92, 1.44, 0.012),
        node(0.98, 1.36, 0.012),
        node(1.04, 1.28, 0.012),
        node(1.12, 1.2, 0.011),
        [x * 1.3, 1.1, chest_z(person, x * 1.3, 1.1, 0.002) - 0.03, 0.01],
    ];
    mesh.tube(&path, paint, TORSO_BONES, 4);
}

/// Рюкзак.
pub fn add_backpack(mesh: &mut PersonMesh, person: &BodyOptions, is_low_detail: bool) {
    let back = -0.205 - person.wear.thickness();
    let sides = if is_low_detail { 6 } else { 14 };
    let cloth = paint(Slot::Accessory, Material::Tee);
    let rings =
        [(1.0, 0.1, 0.05), (1.015, 0.135, 0.075), (1.1, 0.148, 0.088), (1.28, 0.145, 0.086), (1.38, 0.125, 0.07), (1.425, 0.08, 0.045)]
            .map(|(y, radius_x, radius_z)| squared_ring(y, 0.0, back, radius_x, radius_z, sides, 3.2));
    mesh.skin(&rings, cloth, TORSO_BONES, Ends::CapBoth);
    if is_low_detail {
        return;
    }
    let rings = [(1.04, 0.09, 0.02), (1.055, 0.108, 0.03), (1.17, 0.108, 0.03), (1.185, 0.09, 0.02)]
        .map(|(y, radius_x, radius_z)| squared_ring(y, 0.0, back - 0.085, radius_x, radius_z, sides, 3.2));
    mesh.skin(&rings, paint(Slot::Accessory, Material::Zip), TORSO_BONES, Ends::CapBoth);
    let handle = [[-0.03, 1.42, back, 0.006], [0.0, 1.455, back, 0.006], [0.03, 1.42, back, 0.006]];
    mesh.tube(&handle, paint(Slot::Dark, Material::Tee), TORSO_BONES, 4);
    for side in [-1.0, 1.0] {
        add_strap(mesh, person, side * 0.125, cloth);
    }
}

/// Короб курьера.
pub fn add_delivery_box(mesh: &mut PersonMesh, person: &BodyOptions, is_low_detail: bool) {
    let z = -0.36 - person.wear.thickness();
    let dark = paint(Slot::Dark, Material::Tee);
    mesh.block([0.0, 1.0, z], [0.44, 0.46, 0.4], paint(Slot::Accessory, Material::Gloss), TORSO_BONES);
    mesh.block([0.0, 1.03, z - 0.2], [0.36, 0.05, 0.012], paint(Slot::Light, Material::Reflective), TORSO_BONES);
    mesh.block([0.0, 1.455, z], [0.45, 0.03, 0.41], dark, TORSO_BONES);
    if !is_low_detail {
        for side in [-1.0, 1.0] {
            add_strap(mesh, person, side * 0.13, dark);
        }
    }
}
