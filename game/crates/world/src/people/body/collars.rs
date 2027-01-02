use std::f64::consts::PI;

use shared::js::{cos, max, pow, sign};
use shared::math::lerp;

use super::cloth::Wear;
use super::outfit::{CoatLength, Outfit};
use super::torso_shape::COLLAR_BONES;
use crate::people::mesh_builder::{Ends, Material, Paint, PersonMesh, Ring, Slot, paint, ring};

struct Collar {
    base: f64,
    height: f64,
    back_width: f64,
    front_width: f64,
    tip_drop: f64,
    gap: f64,
    stand_off: f64,
    down_drop: f64,
    tip_sweep: f64,
}

const COLLAR: Collar = Collar {
    base: 1.505,
    height: 0.036,
    back_width: 0.01,
    front_width: 0.01,
    tip_drop: 0.03,
    gap: 0.3,
    stand_off: 0.004,
    down_drop: 0.01,
    tip_sweep: 0.42,
};

/// Отложной воротник полосой вокруг шеи.
fn add_collar(mesh: &mut PersonMesh, outfit: &Outfit, paint: Paint, collar: &Collar) {
    let shift = if outfit.person.is_female { -0.01 } else { 0.0 };
    let Collar { base, stand_off, .. } = *collar;
    let point = |row: usize, j: usize| {
        let from_back = (j as f64 / 16.0 - 0.5) * 2.0 * (PI - collar.gap);
        let frontness = (1.0 - cos(from_back)) / 2.0;
        let angle = PI + from_back;
        let top = base + collar.height - 0.016 * frontness * frontness + shift;
        match row {
            0 => outfit.surface_point(base - 0.02 * frontness * frontness + shift, angle, stand_off, 0.6),
            1 => outfit.surface_point(top, angle, stand_off + 0.004, 0.95),
            2 => outfit.surface_point(top - 0.003, angle, stand_off + 0.01, 1.0),
            _ => outfit.surface_point(
                base - collar.down_drop - collar.tip_drop * pow(frontness, 6.0) - 0.01 * frontness + shift,
                angle - sign(from_back) * collar.tip_sweep * pow(frontness, 6.0),
                lerp(collar.back_width, collar.front_width, pow(frontness, 3.0)),
                0.92,
            ),
        }
    };
    let rings: Vec<Ring> = (0..4).map(|row| (0..17).map(|j| point(row, j)).collect()).collect();
    mesh.skin(&rings, paint, COLLAR_BONES, Ends::Strip);
}

/// Ворот издалека.
pub fn add_simple_collar(mesh: &mut PersonMesh, outfit: &Outfit) {
    let wear = outfit.person.wear;
    if !matches!(wear, Wear::Tee | Wear::Skin) {
        let slot = if wear == Wear::Suit { Slot::Light } else { outfit.top_slot };
        mesh.skin(&[1.49, 1.545].map(|y| outfit.torso_ring(y, 0.012, 0.0)), paint(slot, Material::Plain), COLLAR_BONES, Ends::Through);
    }
}

/// Круглый вырез футболки и свитера.
pub fn add_round_neck(mesh: &mut PersonMesh, outfit: &Outfit) {
    let wear = outfit.person.wear;
    let is_knit = wear == Wear::Knit;
    let thickness = wear.thickness();
    let roll = if is_knit { 0.006 } else { 0.002 };
    let rows = [
        (if is_knit { -0.018 } else { -0.01 }, thickness * 0.7 + roll * 0.4, 1.0),
        (-0.003, thickness * 0.6 + roll + 0.0005, 1.0),
        (0.003, thickness * 0.6 + roll * 0.6, 1.0),
        (0.003, 0.0005, 0.7),
        (-0.012, -0.001, 0.7),
    ];
    let rings = rows.map(|(dy, offset, shade)| {
        ring(outfit.sides, |angle| outfit.surface_point(outfit.collar_height(angle) + dy, angle, offset, shade))
    });
    let material = if is_knit { Material::Rib } else { wear.material() };
    mesh.skin(&rings, paint(outfit.top_slot, material), COLLAR_BONES, Ends::Through);
}

/// Воротник рубашки, поверх него воротник пиджака и узел у горла.
fn add_shirt_and_jacket_collars(mesh: &mut PersonMesh, outfit: &Outfit) {
    let thickness = outfit.person.wear.thickness();
    add_collar(
        mesh,
        outfit,
        paint(Slot::Light, Material::Plain),
        &Collar { front_width: 0.0125, tip_drop: 0.02, gap: 0.16, stand_off: 0.003, down_drop: -0.006, tip_sweep: 0.1, ..COLLAR },
    );
    add_collar(
        mesh,
        outfit,
        paint(outfit.top_slot, Material::Plain),
        &Collar {
            base: 1.496,
            height: 0.037,
            back_width: thickness + 0.008,
            front_width: thickness + 0.012,
            tip_drop: 0.004,
            gap: 0.46,
            stand_off: 0.013,
            down_drop: 0.026,
            tip_sweep: 0.1,
        },
    );
    if outfit.person.wear == Wear::Suit {
        let z = outfit.front_point(0.0, 1.487, thickness * 0.6 + 0.004, 1.0)[2] - 0.004;
        mesh.blob([0.0, 1.487, z], [0.0125, 0.014, 0.009], paint(outfit.top_slot, Material::Suit), COLLAR_BONES, 6, 3);
    }
}

/// Отложные воротники рубашки, пиджака и пальто.
pub fn add_folded_collars(mesh: &mut PersonMesh, outfit: &Outfit) {
    let person = outfit.person;
    let thickness = person.wear.thickness();
    if person.wear == Wear::Plaid {
        let collar = Collar { stand_off: 0.006, back_width: thickness + 0.004, front_width: thickness + 0.008, ..COLLAR };
        add_collar(mesh, outfit, paint(outfit.top_slot, Material::Plaid), &collar);
    }
    if person.wear == Wear::Puff {
        return;
    }
    if person.wear == Wear::Suit || (person.wear == Wear::Coat && person.coat == CoatLength::None && !person.has_vest) {
        add_shirt_and_jacket_collars(mesh, outfit);
    } else if outfit.has_coat() {
        let collar = Collar {
            base: 1.494,
            height: 0.046,
            back_width: thickness + 0.008,
            front_width: thickness + 0.011,
            tip_drop: 0.0,
            gap: 0.74,
            stand_off: 0.014,
            down_drop: 0.034,
            ..COLLAR
        };
        add_collar(mesh, outfit, paint(outfit.top_slot, Material::Plain), &collar);
    }
}

/// Воротник-стойка куртки и пуховика.
pub fn add_stand_collar(mesh: &mut PersonMesh, outfit: &Outfit) {
    let person = outfit.person;
    let is_puffer = person.wear == Wear::Puff;
    let by_wear = |puffer: f64, jacket: f64| if is_puffer { puffer } else { jacket };
    let height = by_wear(0.056, 0.04);
    let rows = [
        (1.494, person.wear.thickness() * 0.75),
        (1.51, by_wear(0.024, 0.014)),
        (1.512 + height * 0.55, by_wear(0.028, 0.013)),
        (1.512 + height, by_wear(0.022, 0.013)),
        (1.511 + height, by_wear(0.01, 0.008)),
        (1.505, 0.004),
    ];
    let rings: Vec<Ring> = rows
        .iter()
        .enumerate()
        .map(|(row, &(y, offset))| {
            ring(outfit.sides, |angle| {
                let frontness = max(0.0, cos(angle));
                let dip = if (2..5).contains(&row) { 0.014 * frontness * frontness } else { 0.0 };
                let y = y - dip - if person.is_female { 0.008 } else { 0.0 };
                outfit.surface_point(y, angle, offset, if row > 3 { 0.6 } else { 1.0 })
            })
        })
        .collect();
    let material = if is_puffer { Material::Puff } else { Material::Rib };
    mesh.skin(&rings, paint(outfit.top_slot, material), COLLAR_BONES, Ends::Through);
}
