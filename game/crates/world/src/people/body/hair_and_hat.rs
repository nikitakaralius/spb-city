use shared::js::sin;

use super::outfit::{Beard, HairStyle, Hat, Outfit};
use crate::people::hats;
use crate::people::head::{self, FallingHair, HairBones, HairShell};
use crate::people::mesh_builder::{Material, PersonMesh, Slot, paint};

/// Волосы, которые видно из-под головного убора.
fn add_hair_under_hat(mesh: &mut PersonMesh, outfit: &Outfit) {
    let (person, is_low_detail, face) = (outfit.person, outfit.is_low_detail, &outfit.face);
    let hair = paint(Slot::Hair, Material::Hair);
    let style = head::style_under_hat(person);
    if matches!(style, HairStyle::Long | HairStyle::Bob) {
        let sides = if is_low_detail { 10 } else { 26 };
        let hair = FallingHair { is_long: style == HairStyle::Long, sides, top: 1.79, thickness: 0.013 };
        head::add_falling_hair(mesh, person, is_low_detail, face, &hair);
        return;
    }
    let seed = face.seed * 40.0;
    let edge = |degrees, angle: f64| head::short_hairline(degrees) + if is_low_detail { 0.0 } else { 0.004 * sin(angle * 17.0 + seed) };
    let thickness = |_, t, _| if t > 0.99 { 0.001 } else { 0.0075 };
    let shell = HairShell::new(if is_low_detail { 8 } else { 22 }, 3, &edge, &thickness);
    head::add_hair_shell(mesh, face, hair, &HairShell { top: 1.77, ..shell });
    if style == HairStyle::Tail && !is_low_detail {
        let path = [[0.0, 1.7, -0.098, 0.018], [0.0, 1.68, -0.135, 0.024], [0.0, 1.58, -0.15, 0.024], [0.0, 1.47, -0.158, 0.008]];
        mesh.tube(&path, hair, HairBones::Falling, 6);
    }
}

/// Причёска или головной убор, борода и усы.
pub fn add_hair_and_hat(mesh: &mut PersonMesh, outfit: &Outfit) {
    let (person, is_low_detail, face) = (outfit.person, outfit.is_low_detail, &outfit.face);
    match person.hat {
        None => head::add_hair(mesh, person, is_low_detail, face),
        Some(hat) => {
            let covers_hair = matches!(hat, Hat::Hood | Hat::Headscarf) || (hat == Hat::Ushanka && !person.is_female);
            if !covers_hair && !person.is_bald {
                add_hair_under_hat(mesh, outfit);
            }
            hats::add_hat(mesh, hat, person, is_low_detail, face);
        }
    }
    if person.beard != Beard::None {
        head::add_beard(mesh, person, is_low_detail, face);
    }
    if person.has_mustache && !is_low_detail {
        head::add_mustache(mesh);
    }
}
