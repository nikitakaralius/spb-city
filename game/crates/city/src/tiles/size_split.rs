//! Порядок треугольников: сперва мелочь, которую видно только вблизи, в конце самое крупное. Вдали рисуется хвост списка.

use super::TileMeshBuilder;

/// Где в списке номеров точек начинаются части. До `medium_start` идёт мелочь земли, дальше дома от мелкого к крупному.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, wincode::SchemaRead, wincode::SchemaWrite)]
pub struct SizeSplit {
    /// Конец мелочи земли и мостов.
    pub ground_details_end: usize,
    /// Концы трёх классов размера у домов.
    pub tiny_end: usize,
    pub small_end: usize,
    pub medium_end: usize,
    /// Дальше только крупное у земли и мостов.
    pub coarse_start: usize,
}

const SIZE_CLASSES: u8 = 4;

fn size_class(mesh: &TileMeshBuilder, triangle: [u32; 3], is_building: bool) -> u8 {
    /// Квадрат удвоенной площади в метрах: сетка в 20 раз крупнее.
    const AREA_UNIT: f64 = 4.0 * 160000.0;
    let positions = mesh.positions();
    let [a, b, c] = triangle.map(|vertex| [0, 1, 2].map(|axis| f64::from(positions[vertex as usize * 4 + axis])));
    let side = |to: [f64; 3]| [to[0] - a[0], to[1] - a[1], to[2] - a[2]];
    let ([ux, uy, uz], [wx, wy, wz]) = (side(b), side(c));
    let normal = [uy * wz - uz * wy, uz * wx - ux * wz, ux * wy - uy * wx];
    let area = normal.iter().fold(0.0, |sum, v| sum + v * v) / AREA_UNIT;
    let is_upright = i32::from(mesh.normals()[triangle[0] as usize * 4 + 1]).abs() < 45;
    let medium = if is_building { 144.0 } else { 64.0 };
    match area {
        _ if area < 2.56 => 0,
        _ if area < medium && is_upright => 1,
        _ if is_building && area < 900.0 => 2,
        _ => 3,
    }
}

/// Раскладывает треугольники по размеру. Номера до `building_end` принадлежат домам, остальные земле.
pub(super) fn sort_by_size(mesh: &mut TileMeshBuilder, building_end: usize) -> SizeSplit {
    let triangles: Vec<[u32; 3]> = mesh.indices.as_chunks::<3>().0.to_vec();
    let building_count = building_end / 3;
    let mut classes: Vec<u8> = triangles.iter().enumerate().map(|(i, &triangle)| size_class(mesh, triangle, i < building_count)).collect();
    for &(triangle, class) in &mesh.size_classes {
        if let Some(own) = classes.get_mut(triangle) {
            *own = class;
        }
    }
    let mut groups: [[Vec<u32>; SIZE_CLASSES as usize]; 2] = Default::default();
    for (i, (triangle, class)) in triangles.iter().zip(classes).enumerate() {
        groups[usize::from(i >= building_count)][usize::from(class)].extend(triangle);
    }
    let [[tiny, small, medium, large], [ground_tiny, ground_small, ground_medium, ground_large]] = groups;
    mesh.indices.clear();
    let mut add = |part: Vec<u32>| {
        mesh.indices.extend(part);
        mesh.indices.len()
    };
    add(ground_tiny);
    let ground_details_end = add(ground_small);
    let tiny_end = add(tiny);
    let small_end = add(small);
    let medium_end = add(medium);
    add(large);
    let coarse_start = add(ground_medium);
    add(ground_large);
    SizeSplit { ground_details_end, tiny_end, small_end, medium_end, coarse_start }
}
