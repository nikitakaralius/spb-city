use std::f64::consts::PI;

use shared::js::{cos, sin};

use super::outfit::{Bag, BodyOptions, Dog, Fingers};
use crate::people::mesh_builder::{Bones, Ends, Material, Paint, PersonMesh, Slot, paint, round_ring};

/// Номера вещей для поз кисти: правая и левая, расслабленная и сжатая, дальше телефон и указание.
pub const RIGHT_RELAXED: u8 = 18;
pub const RIGHT_FIST: u8 = 19;
pub const RIGHT_PHONE: u8 = 20;
pub const LEFT_RELAXED: u8 = 21;
pub const LEFT_FIST: u8 = 22;
pub const RIGHT_POINTING: u8 = 23;

/// Сгибы трёх суставов каждого пальца и путь большого.
struct HandShape {
    bends: [[f64; 3]; 4],
    thumb: [[f64; 2]; 4],
    /// Высоты и глубины двух последних узлов большого пальца.
    thumb_end: [[f64; 2]; 2],
}

fn shape_of(fingers: Fingers) -> HandShape {
    match fingers {
        Fingers::Relaxed => HandShape {
            bends: [[16.0, 26.0, 20.0], [20.0, 30.0, 22.0], [24.0, 34.0, 24.0], [30.0, 38.0, 26.0]],
            thumb: [[0.02, 0.026], [0.027, 0.05], [0.03, 0.08], [0.026, 0.104]],
            thumb_end: [[0.822, 0.066], [0.802, 0.068]],
        },
        Fingers::Fist => HandShape {
            bends: [[62.0, 88.0, 46.0], [66.0, 90.0, 48.0], [68.0, 92.0, 48.0], [70.0, 94.0, 48.0]],
            thumb: [[0.02, 0.024], [0.034, 0.04], [0.05, 0.036], [0.058, 0.02]],
            thumb_end: [[0.822, 0.036 + 0.012], [0.806, 0.02]],
        },
        Fingers::HoldPhone => HandShape {
            bends: [[7.0, 15.0, 20.0], [5.0, 12.0, 24.0], [4.0, 14.0, 34.0], [5.0, 22.0, 46.0]],
            thumb: [[0.022, 0.028], [0.032, 0.044], [0.04, 0.058], [0.04, 0.08]],
            thumb_end: [[0.842, 0.046], [0.826, 0.03]],
        },
        Fingers::Pointing => HandShape {
            bends: [[3.0, 5.0, 4.0], [60.0, 92.0, 50.0], [66.0, 94.0, 50.0], [70.0, 94.0, 48.0]],
            thumb: [[0.02, 0.024], [0.034, 0.04], [0.05, 0.036], [0.056, 0.018]],
            thumb_end: [[0.828, 0.036 + 0.012], [0.812, 0.018]],
        },
    }
}

/// Общее для частей кисти: где она, чем покрыта, к какой кости привязана.
struct Hand {
    side: f64,
    bones: Bones,
    paint: Paint,
    x: f64,
    scale: f64,
}

impl Hand {
    fn new(side: f64, person: &BodyOptions) -> Self {
        let bone = if side > 0.0 { 20.0 } else { 21.0 };
        Self {
            side,
            bones: [bone, bone, 0.0],
            paint: if person.has_gloves { paint(Slot::Glove, Material::Knit) } else { paint(Slot::Skin, Material::Skin) },
            x: side * 0.232,
            scale: if person.is_female { 0.86 } else { 0.97 } * if person.has_gloves { 1.14 } else { 1.0 },
        }
    }

    /// Кисть издалека: сжатая или раскрытая, без пальцев.
    fn add_simple(&self, mesh: &mut PersonMesh, is_fist: bool) {
        let Self { side, x, .. } = *self;
        let rows = if is_fist {
            [
                (0.93, x, 0.007, 0.021, 0.026),
                (0.86, x, 0.013, 0.018, 0.041),
                (0.81, x - side * 0.014, 0.016, 0.026, 0.04),
                (0.775, x - side * 0.026, 0.018, 0.02, 0.034),
            ]
        } else {
            [
                (0.93, x, 0.007, 0.021, 0.026),
                (0.86, x, 0.013, 0.017, 0.04),
                (0.8, x - side * 0.004, 0.016, 0.013, 0.038),
                (0.735, x - side * 0.03, 0.018, 0.008, 0.026),
            ]
        };
        let rings = rows.map(|(y, x, z, radius_x, radius_z)| round_ring(y, x, z, radius_x, radius_z, 5));
        mesh.skin(&rings, self.paint, self.bones, Ends::CapEnd);
    }

    fn add_palm(&self, mesh: &mut PersonMesh) {
        let Self { side, x, scale, .. } = *self;
        let rings = [
            (0.945, side * 0.231, 0.005, 0.0225, 0.0265),
            (0.915, side * 0.231, 0.006, 0.0205, 0.0265),
            (0.888, x, 0.01, 0.0205, 0.032),
            (0.86, x, 0.014, 0.0185, 0.0395),
            (0.835, x, 0.015, 0.016, 0.042),
            (0.818, x - side * 0.001, 0.016, 0.0125, 0.041),
        ]
        .map(|(y, x, z, radius_x, radius_z)| round_ring(y, x, z, radius_x * scale, radius_z * scale, 10));
        mesh.skin(&rings, self.paint, self.bones, Ends::CapEnd);
        mesh.blob(
            [x - side * 0.012 * scale, 0.868, 0.034 * scale],
            [0.0115 * scale, 0.027 * scale, 0.0165 * scale],
            self.paint,
            self.bones,
            7,
            4,
        );
    }

    /// Пальцы в нужной позе; `part` помечает вершины, чтобы толпа выбирала позу без новой сетки.
    fn add_fingers(&self, mesh: &mut PersonMesh, fingers: Fingers, part: u8) {
        const FINGERS: [[f64; 4]; 4] =
            [[0.0455, 0.073, 0.0092, 0.829], [0.0245, 0.081, 0.0095, 0.826], [0.004, 0.075, 0.0091, 0.828], [-0.015, 0.06, 0.008, 0.834]];
        const JOINTS: [(f64, f64, u8); 3] = [(0.46, 0.97, 2), (0.3, 0.9, 2), (0.24, 0.74, 1)];
        let Self { side, x, scale, .. } = *self;
        let previous_part = std::mem::replace(&mut mesh.part, part);
        let shape = shape_of(fingers);
        for ([z, length, radius, y], bends) in FINGERS.into_iter().zip(shape.bends) {
            let (mut tip_x, mut tip_y) = (x, y - 0.004);
            let mut path = vec![[x, y + 0.012, z, radius * scale], [tip_x, tip_y, z, radius * 1.04 * scale]];
            let mut angle = 0.0;
            let mut tip_z = z;
            for (joint, (share, thinning, steps)) in JOINTS.into_iter().enumerate() {
                angle += bends[joint] * PI / 180.0;
                for _ in 0..steps {
                    tip_x -= side * sin(angle) * length * share * scale / f64::from(steps);
                    tip_y -= cos(angle) * length * share * scale / f64::from(steps);
                    let gather = if fingers == Fingers::Relaxed { (0.012 - z) * 0.1 * (joint as f64 + 1.0) / 3.0 } else { 0.0 };
                    tip_z = z + gather;
                    path.push([tip_x, tip_y, tip_z, radius * thinning * scale]);
                }
            }
            path.push([tip_x - side * sin(angle) * 0.004, tip_y - cos(angle) * 0.004, tip_z, radius * 0.4 * scale]);
            mesh.tube(&path, self.paint, self.bones, 6);
        }
        let HandShape { thumb, thumb_end, .. } = shape;
        let lift = if fingers == Fingers::HoldPhone { -0.004 } else { 0.0 };
        let path = [
            [x - side * 0.004, 0.886, 0.026, 0.0105 * scale],
            [x - side * thumb[0][0] * 0.7, 0.866, 0.022 + thumb[0][1], 0.0122 * scale],
            [x - side * thumb[1][0], 0.846 - lift, 0.022 + thumb[1][1] * 0.9, 0.0108 * scale],
            [x - side * thumb[2][0], thumb_end[0][0], thumb_end[0][1], 0.0094 * scale],
            [x - side * thumb[3][0], thumb_end[1][0], thumb_end[1][1], 0.005 * scale],
        ];
        mesh.tube(&path, self.paint, self.bones, 6);
        mesh.part = previous_part;
    }
}

/// Поза пальцев, которую просят вещи в руках.
fn natural_fingers(side: f64, person: &BodyOptions) -> Fingers {
    if side > 0.0 {
        return if person.has_cart || person.has_pram { Fingers::Fist } else { Fingers::Relaxed };
    }
    if person.has_phone {
        Fingers::HoldPhone
    } else if person.has_stick || person.has_umbrella || person.has_rod || person.bag == Bag::Briefcase || person.dog != Dog::None {
        Fingers::Fist
    } else {
        Fingers::Relaxed
    }
}

/// Кисть или варежка с пальцами в нужной позе.
pub fn add_hand(mesh: &mut PersonMesh, side: f64, person: &BodyOptions, is_low_detail: bool) {
    let hand = Hand::new(side, person);
    let chosen = if side > 0.0 { person.left_hand } else { person.right_hand };
    if is_low_detail {
        hand.add_simple(mesh, chosen == Some(Fingers::Fist));
        return;
    }
    hand.add_palm(mesh);
    if !person.is_for_crowd {
        hand.add_fingers(mesh, chosen.unwrap_or_else(|| natural_fingers(side, person)), 0);
    } else if side > 0.0 {
        hand.add_fingers(mesh, Fingers::Relaxed, LEFT_RELAXED);
        hand.add_fingers(mesh, Fingers::Fist, LEFT_FIST);
    } else {
        hand.add_fingers(mesh, Fingers::Relaxed, RIGHT_RELAXED);
        hand.add_fingers(mesh, Fingers::Fist, RIGHT_FIST);
        hand.add_fingers(mesh, Fingers::HoldPhone, RIGHT_PHONE);
        hand.add_fingers(mesh, Fingers::Pointing, RIGHT_POINTING);
    }
}
