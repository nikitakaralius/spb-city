use shared::geometry::PropMesh;
use shared::math::{Mat3, Mat4, Vec3, lerp};

use super::Placement;
use crate::people::looks::PersonModel;

/// Общая сетка площадки.
#[derive(Clone, Debug, Default)]
pub struct StageMesh {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub colors: Vec<[f32; 4]>,
    /// Две кости и доля второй.
    pub bones: Vec<[f32; 3]>,
    /// Место на картинке, а у людей ткань и число человека.
    pub uvs: Vec<[f32; 2]>,
    pub indices: Vec<u32>,
    panel_count: usize,
}

/// Плоская табличка с надписью: низ посередине, размер в метрах.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Panel {
    pub placement: Placement,
    pub width: f64,
    pub height: f64,
    /// Место на картинке: лево, верх, право, низ в долях.
    pub picture: [f64; 4],
}

fn floats<const SIZE: usize>(numbers: [f64; SIZE]) -> [f32; SIZE] {
    numbers.map(|number| number as f32)
}

fn wide<const SIZE: usize>(numbers: [f64; SIZE]) -> [f64; SIZE] {
    numbers.map(|number| f64::from(number as f32))
}

impl StageMesh {
    pub(super) fn add_person(&mut self, model: &PersonModel, first_bone: usize) {
        let first = self.positions.len() as u32;
        let first_bone = first_bone as f64;
        // кисти в сетке человека стоят под номерами 20 и 21
        let bone = |bone: f64| if bone > 19.0 { bone - 7.0 + first_bone } else { bone + first_bone };
        let mesh = &model.mesh;
        self.positions.extend(mesh.positions.iter().map(|&point| floats(point)));
        self.normals.extend(mesh.normals.iter().map(|&normal| floats(normal)));
        for (paint, &[main, second, share]) in mesh.paint.iter().zip(&mesh.bones) {
            let [r, g, b] = model.palette[paint.slot as usize];
            self.colors.push(floats([r, g, b, paint.shade]));
            self.bones.push(floats([bone(main), bone(second), share]));
            self.uvs.push(floats([-2.0 - f64::from(paint.material as u8), model.style_code]));
        }
        self.indices.extend(mesh.indices.iter().map(|index| index + first));
    }

    pub(super) fn add_thing(&mut self, thing: &PropMesh, bone: usize, matrix: &Mat4) {
        let first = self.positions.len() as u32;
        let turn = Mat3::for_normals(matrix);
        for ((&position, &normal), &color) in thing.positions.iter().zip(&thing.normals).zip(&thing.colors) {
            let point = matrix.transform_point(Vec3::from_slice(&wide(position)));
            let normal = (turn * Vec3::from_slice(&wide(normal))).normalized();
            self.positions.push(floats([point.x, point.y, point.z]));
            self.normals.push(floats([normal.x, normal.y, normal.z]));
            self.colors.push(floats(color));
            self.bones.push([bone as f32, bone as f32, 0.0]);
            self.uvs.push([-1.0; 2]);
        }
        self.indices.extend(thing.indices.iter().map(|index| index + first));
    }

    /// Таблички лежат в сетке раньше всех людей и предметов.
    pub(super) fn add_panel(&mut self, panel: &Panel, bone: usize) {
        let (first, first_index) = (self.panel_count * 4, self.panel_count * 6);
        self.panel_count += 1;
        let matrix = Mat4::from(panel.placement);
        let normal = matrix.transform_direction(Vec3::new(0.0, 0.0, 1.0));
        let [left, top, right, bottom] = panel.picture;
        let corners = [[-1.0, 0.0], [1.0, 0.0], [1.0, 1.0], [-1.0, 1.0]];
        let places = corners.map(|[side, up]| {
            let corner = matrix.transform_point(Vec3::new(side * panel.width / 2.0, up * panel.height, 0.0));
            floats([corner.x, corner.y, corner.z])
        });
        self.positions.splice(first..first, places);
        self.normals.splice(first..first, [floats([normal.x, normal.y, normal.z]); 4]);
        self.colors.splice(first..first, [[1.0, 1.0, 1.0, 0.0]; 4]);
        self.bones.splice(first..first, [[bone as f32, bone as f32, 0.0]; 4]);
        let uvs = corners.map(|[side, up]| floats([lerp(left, right, (side + 1.0) / 2.0), lerp(bottom, top, up)]));
        self.uvs.splice(first..first, uvs);
        self.indices[first_index..].iter_mut().for_each(|index| *index += 4);
        self.indices.splice(first_index..first_index, [0, 1, 2, 0, 2, 3].map(|corner| corner + first as u32));
    }

    pub fn triangle_count(&self) -> usize {
        self.indices.len() / 3
    }
}
