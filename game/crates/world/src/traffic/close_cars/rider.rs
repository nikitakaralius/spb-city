//! Сидящий в машине человек: та же сетка, что у пешего игрока, один раз сложенная в позу.

use shared::math::Vec3;
use shared::people::Pose;

use super::body::BodyMesh;
use crate::people::body::outfit::Fingers;
use crate::people::looks::{PLAYER_LOOKS, PersonLook};
use crate::people::skeleton::Figure;

/// Внешность игрока по его номеру.
pub fn look_of(id: i32) -> usize {
    id.max(0) as usize % PLAYER_LOOKS.len()
}

fn seated_pose(is_driver: bool) -> Pose {
    let arm = if is_driver { [38.0, -8.0, 0.0] } else { [12.0, -13.0, 0.0] };
    Pose {
        free: Some(true),
        dy: Some(-0.925),
        torso: Some([-3.0, 0.0, 0.0]),
        head: Some([3.0, 0.0, 0.0]),
        left_leg: Some([105.0, 2.0]),
        right_leg: Some([104.0, 2.0]),
        left_knee: Some(73.0),
        right_knee: Some(71.0),
        left_arm: Some(arm),
        right_arm: Some(arm),
        left_elbow: Some(if is_driver { 76.0 } else { 69.0 }),
        right_elbow: Some(if is_driver { 76.0 } else { 68.0 }),
        ..Pose::default()
    }
}

/// Ноль тела на подушке. У водителя руки на руле, у пассажира на коленях.
pub fn seated_player(look: usize, is_driver: bool) -> BodyMesh {
    let hands = Some(if is_driver { Fingers::Fist } else { Fingers::Relaxed });
    let person = PersonLook { number: look as f64, shoes: Some(0x15161a), left_hand: hands, right_hand: hands, ..PLAYER_LOOKS[look] };
    let model = person.model(true);
    let height = person.height.unwrap_or(1.77);
    let mut figure = Figure::new(0.0, 0.0, 0.0, 1.66 + (height - 1.77) * 0.42);
    figure.pose(&seated_pose(is_driver));
    // кисти 20 и 21 двигаются запястьями
    let bone = |number: f64| match number as usize {
        20 => &figure.bones[13],
        21 => &figure.bones[14],
        bone => &figure.bones[bone],
    };
    // левая сторона человека смотрит в минус правой стороны машины
    let mirrored = |point: Vec3| [-point.x, point.y, point.z].map(|number| number as f32);
    let mesh = &model.mesh;
    let mut body = BodyMesh { hubs: vec![[0.0; 3]; mesh.positions.len()], ..BodyMesh::default() };
    for (i, &[first, second, blend]) in mesh.bones.iter().enumerate() {
        let (position, normal) = (Vec3::from_slice(&mesh.positions[i]), Vec3::from_slice(&mesh.normals[i]));
        let mut place = bone(first).transform_point(position);
        let mut facing = bone(first).transform_direction(normal);
        if blend != 0.0 {
            place = place.lerp(bone(second).transform_point(position), blend);
            facing = facing.lerp(bone(second).transform_direction(normal), blend).normalized();
        }
        body.positions.push(mirrored(place));
        body.normals.push(mirrored(facing));
        let paint = &mesh.paint[i];
        let [red, green, blue] = model.palette[paint.slot as usize].map(|part| (part * paint.shade) as f32);
        body.colors.push([red, green, blue, 0.0]);
    }
    // отражение меняет обход треугольников
    body.indices = mesh.indices.as_chunks::<3>().0.iter().flat_map(|&[a, b, c]| [a, c, b]).collect();
    body
}
