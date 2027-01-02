use shared::js::{cos, max, sin};

use super::{RIGHT_HAND_BONES, TORSO_BONES, chest_z};
use crate::people::body::outfit::{Bag, BodyOptions};
use crate::people::body::torso_shape::torso_ellipse;
use crate::people::mesh_builder::{Ends, Material, PersonMesh, Slot, at, paint, ring, squared_ring};

/// Портфель в руке.
fn add_briefcase(mesh: &mut PersonMesh, is_low_detail: bool) {
    let leather = paint(Slot::Accessory, Material::Leather);
    let sides = if is_low_detail { 6 } else { 10 };
    let rings = [(0.49, 0.03, 0.17), (0.5, 0.04, 0.185), (0.75, 0.04, 0.185), (0.765, 0.03, 0.17)]
        .map(|(y, radius_x, radius_z)| squared_ring(y, -0.21, 0.018, radius_x, radius_z, sides, 5.0));
    mesh.skin(&rings, leather, RIGHT_HAND_BONES, Ends::CapBoth);
    let handle = [
        [-0.207, 0.76, -0.052, 0.007],
        [-0.206, 0.808, -0.042, 0.008],
        [-0.206, 0.815, -0.02, 0.0085],
        [-0.206, 0.815, 0.056, 0.0085],
        [-0.206, 0.808, 0.078, 0.008],
        [-0.207, 0.76, 0.088, 0.007],
    ];
    mesh.tube(&handle, leather, RIGHT_HAND_BONES, if is_low_detail { 4 } else { 6 });
}

/// Ремень через грудь.
fn add_cross_body_strap(mesh: &mut PersonMesh, person: &BodyOptions, bag_x: f64) {
    let thickness = person.wear.thickness();
    let chest = 0.135 + thickness;
    let node = |x: f64, y: f64, least: f64| {
        let [half_width, half_depth, center] = torso_ellipse(person, y);
        let ratio = x / half_width;
        let z = center + half_depth * max(0.0, 1.0 - ratio * ratio).sqrt() + thickness + 0.012;
        [x, y, max(least, z), 0.007]
    };
    let path = [
        [bag_x + 0.02, 1.02, 0.07, 0.007],
        node(-0.13, 1.12, chest),
        node(-0.06, 1.21, chest),
        node(0.0, 1.28, chest + 0.012),
        node(0.055, 1.36, chest - 0.015),
        node(0.1, 1.43, chest - 0.045),
        [0.115, 1.485 + thickness * 0.4, -0.01, 0.007],
        [0.09, 1.42, -0.125 - thickness * 0.7, 0.007],
        [-0.04, 1.22, -0.128 - thickness, 0.007],
        [bag_x + 0.03, 1.02, -0.07, 0.007],
    ];
    mesh.tube(&path, paint(Slot::Accessory, Material::Leather), TORSO_BONES, 4);
}

/// Ремень на плече.
fn add_shoulder_strap(mesh: &mut PersonMesh, person: &BodyOptions, bag_x: f64) {
    let path = [
        [bag_x - 0.01, 0.95, -0.08, 0.009],
        [-0.2, 1.2, -0.09, 0.009],
        [-0.135, 1.42, -0.1, 0.01],
        [-0.13, 1.492 + person.wear.thickness() * 0.4, -0.015, 0.01],
        [-0.135, 1.4, chest_z(person, -0.135, 1.4, 0.006), 0.01],
        [-0.15, 1.3, chest_z(person, -0.15, 1.3, 0.006), 0.01],
        [-0.18, 1.14, chest_z(person, -0.18, 1.14, 0.002), 0.009],
        [bag_x - 0.01, 0.95, 0.09, 0.009],
    ];
    mesh.tube(&path, paint(Slot::Accessory, Material::Tee), TORSO_BONES, 4);
}

/// Сумка через плечо, большая на плече или портфель.
pub fn add_bag(mesh: &mut PersonMesh, person: &BodyOptions, is_low_detail: bool) {
    if person.bag == Bag::Briefcase {
        add_briefcase(mesh, is_low_detail);
        return;
    }
    let is_big = person.bag == Bag::Shoulder;
    let x = -0.235 - person.wear.thickness();
    let (z, bottom, depth) = if is_big { (0.02, 0.72, 0.17) } else { (0.0, 0.8, 0.13) };
    let rings = [
        (bottom, 0.03, depth * 0.8),
        (bottom + 0.015, 0.05, depth),
        (bottom + 0.17, 0.045, depth * 0.95),
        (bottom + 0.24, 0.02, depth * 0.7),
    ]
    .map(|(y, radius_x, radius_z)| squared_ring(y, x - 0.02, z, radius_x, radius_z, if is_low_detail { 6 } else { 12 }, 3.5));
    let material = if is_big { Material::Tee } else { Material::Leather };
    mesh.skin(&rings, paint(Slot::Accessory, material), [0.0, 1.0, 0.0], Ends::CapBoth);
    if is_big {
        add_shoulder_strap(mesh, person, x);
    } else {
        add_cross_body_strap(mesh, person, x);
    }
}

/// Фотоаппарат на шее.
pub fn add_camera(mesh: &mut PersonMesh, person: &BodyOptions, is_low_detail: bool) {
    const Y: f64 = 1.12;
    let z = chest_z(person, 0.0, 1.16, 0.026);
    let gloss = paint(Slot::Dark, Material::Gloss);
    mesh.block([0.0, Y, z], [0.13, 0.08, 0.05], gloss, TORSO_BONES);
    mesh.block([0.0, Y + 0.08, z], [0.05, 0.022, 0.045], gloss, TORSO_BONES);
    if is_low_detail {
        return;
    }
    let rings = [(0.02, 0.03), (0.035, 0.033), (0.075, 0.033), (0.08, 0.026)]
        .map(|(depth, radius)| ring(10, |angle| at(cos(angle) * radius, Y + 0.04 + sin(angle) * radius, z + depth)));
    mesh.skin(&rings, paint(Slot::Dark, Material::Lens), TORSO_BONES, Ends::CapEnd);
    for side in [-1.0, 1.0] {
        let node = |x: f64, y: f64| [side * x, y, chest_z(person, x, y, 0.006), 0.006];
        let strap = [
            [side * 0.062, Y + 0.06, z, 0.005],
            node(0.092, 1.24),
            node(0.094, 1.36),
            node(0.085, 1.455),
            [side * 0.06, 1.5, -0.03, 0.006],
        ];
        mesh.tube(&strap, paint(Slot::Dark, Material::Tee), TORSO_BONES, 4);
    }
}
