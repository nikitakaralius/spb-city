use shared::math::Vec3;

use super::hands::{self, Hand, OPEN_HAND_GRIP};
use super::mesh::{Mesh, MeshBuilder, MeshParts};
use super::modules::{module_mesh, module_parts};
use super::packed::{GunModel, Packed};
use crate::weapon::catalog::v;
use crate::weapon::modules::{mount, rack};
use crate::weapon::names::{Part, WeaponName};

/// Какая рука держит оружие и насколько она сдвинута.
type Held = (Hand, Vec3);

fn drawn((hand, shift): Held) -> Mesh {
    let mut builder = MeshBuilder { shift, ..MeshBuilder::default() };
    hand(&mut builder);
    builder.mesh
}

/// Правая и левая рука.
const fn held(name: WeaponName) -> [Held; 2] {
    use hands::{pistol_left, pistol_right, rifle_left, rifle_right, shotgun_left, shotgun_right};
    const HOME: Vec3 = Vec3::ZERO;
    match name {
        WeaponName::Pistol => [(pistol_right, HOME), (pistol_left, HOME)],
        WeaponName::Rifle => [(rifle_right, v(0.0, -0.02, 0.045)), (rifle_left, v(0.0, -0.024, 0.0))],
        WeaponName::Shotgun => [(shotgun_right, HOME), (shotgun_left, HOME)],
        WeaponName::Beretta => [(pistol_right, v(0.0, -0.008, 0.0)), (pistol_left, v(0.0, -0.012, 0.0))],
        WeaponName::Mp9 => [(rifle_right, v(0.0, 0.022, -0.08)), (rifle_left, v(0.0, -0.005, 0.07))],
        WeaponName::Apc9 => [(rifle_right, v(0.0, 0.0, -0.01)), (rifle_left, v(0.0, -0.003, 0.05))],
        WeaponName::Scar => [(rifle_right, v(0.0, -0.015, 0.03)), (rifle_left, v(0.0, -0.012, 0.0))],
        WeaponName::Aa12 => [(rifle_right, v(0.0, -0.02, 0.07)), (rifle_left, v(0.0, -0.02, 0.0))],
        WeaponName::Mrad => [(rifle_right, v(0.0, -0.01, 0.06)), (shotgun_left, v(0.0, 0.011, 0.07))],
        WeaponName::Barrett => [(rifle_right, v(0.0, -0.015, 0.165)), (shotgun_left, v(0.0, 0.011, 0.07))],
        WeaponName::Ak12 => [(rifle_right, v(0.0, -0.012, 0.045)), (rifle_left, v(0.0, -0.0225, 0.013))],
        WeaponName::Akm => [(rifle_right, v(0.0, 0.003, 0.056)), (rifle_left, v(0.0, -0.01, 0.013))],
        WeaponName::Vityaz => [(rifle_right, v(0.0, 0.01, 0.005)), (rifle_left, v(0.0, -0.012, 0.052))],
        WeaponName::Pp2000 => [(rifle_right, v(0.0, 0.022, -0.087)), (rifle_left, v(0.0, 0.004, 0.06))],
        WeaponName::Saiga => [(rifle_right, v(0.0, 0.018, 0.038)), (rifle_left, v(0.0, 0.0095, -0.01))],
        WeaponName::Svch => [(rifle_right, v(0.0, 0.008, 0.067)), (shotgun_left, v(0.0, 0.011, 0.005))],
    }
}

fn uses_open_hand(name: WeaponName) -> bool {
    rack(name).values().flat_map(|row| &row.options).any(|option| option.hand == Some(Part::OpenHand))
}

/// Оружие в руках со всеми сменными модулями. `shared`: модели модулей, общие для всего оружия.
pub fn build_gun(name: WeaponName, model: &GunModel, shared: Option<&Packed>) -> MeshParts {
    let mut parts = model.body.unpack();
    let [right, left] = held(name).map(drawn);
    parts.insert(Part::Hand, left);
    // правая рука отпускает рукоять, чтобы передёрнуть затвор, поэтому у болтовки она отдельно
    if name == WeaponName::Mrad {
        parts.insert(Part::Right, right);
    } else if let Some(frame) = parts.get_mut(&Part::Frame) {
        frame.extend(right);
    }
    let magazine = parts.get(&Part::Magazine).cloned().unwrap_or_default();
    for part in module_parts(name, model) {
        if let Some(mesh) = module_mesh(name, model, shared, &magazine, part) {
            parts.insert(part, mesh);
        }
    }
    if let (true, Some(grip)) = (uses_open_hand(name), mount(name).grip) {
        parts.insert(Part::OpenHand, drawn((hands::open, grip - OPEN_HAND_GRIP)));
    }
    parts
}
