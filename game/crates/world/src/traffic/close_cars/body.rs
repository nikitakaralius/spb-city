//! Сетки кузовов вблизи: «Классика» из города и машины из `client/models`.

use serde_json::Value;
use shared::driving::vehicles::VehicleProfile;
use shared::geometry::PropMesh;

use crate::traffic::models::{Detail, VehicleKind, build_car_body};

/// Сетка машины или сидящего в ней человека. Оси: вправо, вверх, вперёд.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BodyMesh {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    /// Цвет и что это: 0 краска, 1 и 2 стёкла, 3..6 огни.
    pub colors: Vec<[f32; 4]>,
    /// Ось колеса, с которым точка крутится; нули: точка кузова.
    pub hubs: Vec<[f32; 3]>,
    pub indices: Vec<u32>,
}

impl From<PropMesh> for BodyMesh {
    fn from(mesh: PropMesh) -> Self {
        fn single<const SIZE: usize>(rows: &[[f64; SIZE]]) -> Vec<[f32; SIZE]> {
            rows.iter().map(|row| row.map(|number| number as f32)).collect()
        }
        Self {
            hubs: vec![[0.0; 3]; mesh.positions.len()],
            positions: single(&mesh.positions),
            normals: single(&mesh.normals),
            colors: single(&mesh.colors),
            indices: mesh.indices,
        }
    }
}

fn paint(color: [f64; 3], kind: f64) -> [f32; 4] {
    [color[0] as f32, color[1] as f32, color[2] as f32, kind as f32]
}

/// Городской седан с прозрачными стёклами: метки в четвёртом числе цвета становятся видами поверхности.
pub fn classic_body(profile: &VehicleProfile) -> BodyMesh {
    let mut spec = *VehicleKind::Classic.car_spec().expect("у «Классики» есть чертёж");
    spec.cab.has_clear_panes = true;
    let mut body = BodyMesh::from(build_car_body(spec, Detail::Full).model.mesh);
    let wheels = profile.wheels();
    for (i, color) in body.colors.iter_mut().enumerate() {
        let mark = f64::from(color[3]);
        let [x, _, z] = body.positions[i];
        let is_front = z > 0.0;
        if mark < 0.01 {
            *color = paint([0.24, 0.36, 0.41], 1.0);
        } else if (mark - 0.3).abs() < 0.001 {
            *color = paint([0.16, 0.27, 0.34], 2.0);
        } else if mark > 0.515 && mark < 0.54 {
            let [side, along] = wheels[if is_front { 0 } else { 2 } + usize::from(x <= 0.0)];
            body.hubs[i] = [side, profile.wheel_radius, along].map(|number| number as f32);
            *color = paint(if mark < 0.525 { [0.018, 0.021, 0.023] } else { [0.30, 0.32, 0.35] }, 0.0);
        } else if mark > 0.90 {
            *color = if is_front { paint([0.8, 0.78, 0.66], 3.0) } else { paint([0.50, 0.017, 0.01], 4.0) };
        } else if (mark - 0.56).abs() < 0.002 {
            *color = paint([0.24, 0.25, 0.26], 0.0);
        } else {
            color[3] = 0.0;
        }
    }
    body
}

/// Точки файла лежат не так, как их кладёт подготовка моделей.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnexpectedLayout;

impl std::fmt::Display for UnexpectedLayout {
    fn fmt(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
        formatter.write_str("Непривычная раскладка точек в модели машины")
    }
}

impl std::error::Error for UnexpectedLayout {}

const STRIDE: usize = 16;

/// Сжатая модель машины: точки по шестнадцать байт, за ними тройки номеров.
struct PackedVehicle<'a> {
    count: usize,
    vertices: &'a [u8],
    indices: &'a [u8],
}

fn number(value: &Value) -> Option<usize> {
    usize::try_from(value.as_u64()?).ok()
}

fn open(bytes: &[u8]) -> Option<PackedVehicle<'_>> {
    let length = u32::from_le_bytes(bytes.get(12..16)?.try_into().ok()?) as usize;
    let end = 20 + length;
    let gltf: Value = serde_json::from_slice(bytes.get(20..end)?).ok()?;
    let primitive = &gltf["meshes"][0]["primitives"][0];
    let accessor = |name: &str| Some(&gltf["accessors"][number(&primitive["attributes"][name])?]);
    let [vertices, elements] = gltf["bufferViews"].as_array()?.as_slice() else { return None };
    let count = number(&accessor("POSITION")?["count"])?;
    let is_usual = number(&vertices["byteStride"]) == Some(STRIDE)
        && number(&elements["byteOffset"]) == Some(count * STRIDE)
        && number(&gltf["accessors"][number(&primitive["indices"])?]["componentType"]) == Some(5123)
        && gltf["nodes"][0]["scale"][0].as_f64() == Some(1.0 / 8192.0)
        && [("POSITION", 0), ("_WHEEL", 6), ("_FINISH", 7), ("NORMAL", 8), ("COLOR_0", 12)]
            .into_iter()
            .all(|(name, offset)| accessor(name).and_then(|accessor| number(&accessor["byteOffset"])) == Some(offset));
    if !is_usual {
        return None;
    }
    let data = bytes.get(end + 8..end + 8 + count * STRIDE + number(&elements["byteLength"])?)?;
    let (vertices, indices) = data.split_at(count * STRIDE);
    Some(PackedVehicle { count, vertices, indices })
}

/// Читает машину из файла `.glb`.
pub fn read_vehicle(profile: &VehicleProfile, glb: &[u8]) -> Result<BodyMesh, UnexpectedLayout> {
    let PackedVehicle { count, vertices, indices } = open(glb).ok_or(UnexpectedLayout)?;
    let wheels = profile.wheels();
    let mut body = BodyMesh {
        positions: Vec::with_capacity(count),
        normals: Vec::with_capacity(count),
        colors: Vec::with_capacity(count),
        hubs: Vec::with_capacity(count),
        indices: indices.as_chunks::<2>().0.iter().map(|index| u16::from_le_bytes(*index).into()).collect(),
    };
    for vertex in vertices.as_chunks::<STRIDE>().0 {
        let place = |axis: usize| f64::from(i16::from_le_bytes([vertex[2 * axis], vertex[2 * axis + 1]])) / 8192.0;
        let normal = |axis: usize| f64::from(vertex[8 + axis].cast_signed()) / 127.0;
        let color = |part: usize| f64::from(vertex[12 + part]) / 255.0;
        body.positions.push(std::array::from_fn(|axis| place(axis) as f32));
        body.normals.push(std::array::from_fn(|axis| normal(axis) as f32));
        body.colors.push(paint(std::array::from_fn(color), vertex[7].into()));
        let hub = match vertex[6] {
            0 => [0.0; 3],
            wheel => {
                let [side, along] = *wheels.get(usize::from(wheel) - 1).ok_or(UnexpectedLayout)?;
                [side, profile.wheel_radius, along]
            }
        };
        body.hubs.push(hub.map(|number| number as f32));
    }
    Ok(body)
}

impl BodyMesh {
    /// Тройки номеров непрозрачных частей и стёкол.
    pub fn separate_panes(&self) -> [Vec<u32>; 2] {
        let mut parts = [vec![], vec![]];
        for triangle in self.indices.as_chunks::<3>().0 {
            let is_glass = self.colors[triangle[0] as usize][3] == 2.0;
            parts[usize::from(is_glass)].extend(triangle);
        }
        parts
    }
}
