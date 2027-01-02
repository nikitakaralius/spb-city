//! Читает модель glb: точки, треугольники, кости и материалы.

use serde::Deserialize;
use shared::js;
use shared::math::{Mat4, Vec3};

use super::Rgb;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Accessor {
    buffer_view: usize,
    component_type: u32,
    count: usize,
    #[serde(rename = "type")]
    kind: String,
    #[serde(default)]
    byte_offset: usize,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct BufferView {
    #[serde(default)]
    byte_offset: usize,
}

#[derive(Deserialize)]
struct Skin {
    joints: Vec<usize>,
}

#[derive(Deserialize)]
struct Scene {
    nodes: Vec<usize>,
}

#[derive(Deserialize)]
struct Node {
    #[serde(default)]
    name: String,
    mesh: Option<usize>,
    #[serde(default)]
    children: Vec<usize>,
    matrix: Option<[f64; 16]>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Roughness {
    base_color_factor: Option<[f64; 4]>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Material {
    #[serde(default)]
    name: String,
    pbr_metallic_roughness: Option<Roughness>,
}

#[derive(Deserialize)]
struct Attributes {
    #[serde(rename = "POSITION")]
    position: usize,
    #[serde(rename = "JOINTS_0")]
    joints: Option<usize>,
    #[serde(rename = "WEIGHTS_0")]
    weights: Option<usize>,
}

#[derive(Deserialize)]
struct RawPrimitive {
    attributes: Attributes,
    indices: usize,
    material: usize,
}

#[derive(Deserialize)]
struct RawMesh {
    primitives: Vec<RawPrimitive>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Gltf {
    accessors: Vec<Accessor>,
    buffer_views: Vec<BufferView>,
    #[serde(default)]
    skins: Vec<Skin>,
    scenes: Vec<Scene>,
    nodes: Vec<Node>,
    materials: Vec<Material>,
    meshes: Vec<RawMesh>,
}

/// Кусок модели одного материала, уже на своём месте в сцене.
pub struct Primitive {
    /// Деталь, которой он принадлежит. Пусто, если детали это кости скелета.
    pub owner: Option<String>,
    pub material: String,
    pub base_color: Option<Rgb>,
    pub points: Vec<Vec3>,
    /// Кость каждой вершины.
    bones: Option<Vec<String>>,
    pub order: Vec<u32>,
}

impl Primitive {
    pub fn bone_of(&self, vertex: u32) -> Option<&str> {
        self.owner.as_deref().or_else(|| Some(self.bones.as_ref()?.get(vertex as usize)?.as_str()))
    }
}

pub struct Glb {
    pub primitives: Vec<Primitive>,
}

struct Reader<'a> {
    gltf: &'a Gltf,
    binary: &'a [u8],
}

impl Reader<'_> {
    /// Числа по `size` штук на элемент.
    fn read(&self, index: usize) -> Option<(usize, Vec<f64>)> {
        let Accessor { buffer_view, component_type, count, kind, byte_offset } = self.gltf.accessors.get(index)?;
        let start = self.gltf.buffer_views.get(*buffer_view)?.byte_offset + byte_offset;
        let size = match kind.as_str() {
            "SCALAR" => 1,
            "VEC3" => 3,
            "VEC4" => 4,
            _ => return None,
        };
        let width = match component_type {
            5121 => 1,
            5123 => 2,
            5125 | 5126 => 4,
            _ => return None,
        };
        let bytes = self.binary.get(start..start + count * size * width)?;
        let values = bytes.chunks_exact(width).map(|bytes| match (*component_type, bytes) {
            (5126, &[a, b, c, d]) => f64::from(f32::from_le_bytes([a, b, c, d])),
            (_, &[a]) => f64::from(a),
            (_, &[a, b]) => f64::from(u16::from_le_bytes([a, b])),
            (_, bytes) => f64::from(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])),
        });
        Some((size, values.collect()))
    }

    /// Самая тяжёлая кость каждой вершины.
    fn bones(&self, attributes: &Attributes) -> Option<Vec<String>> {
        let names = &self.gltf.skins.first()?.joints;
        let ((_, joints), (_, weights)) = (self.read(attributes.joints?)?, self.read(attributes.weights?)?);
        let bone = |(joints, weights): (&[f64; 4], &[f64; 4])| {
            let most = js::max(js::max(weights[0], weights[1]), js::max(weights[2], weights[3]));
            let heaviest = weights.iter().position(|&weight| weight == most)?;
            Some(self.gltf.nodes.get(*names.get(joints[heaviest] as usize)?)?.name.clone())
        };
        joints.as_chunks::<4>().0.iter().zip(weights.as_chunks::<4>().0).map(bone).collect()
    }

    fn primitives(&self, mesh: usize, owner: Option<&str>, place: &dyn Fn(Vec3) -> Vec3) -> Option<Vec<Primitive>> {
        let one = |raw: &RawPrimitive| {
            let (size, points) = self.read(raw.attributes.position)?;
            let material = self.gltf.materials.get(raw.material)?;
            let base = material.pbr_metallic_roughness.as_ref().and_then(|look| look.base_color_factor);
            Some(Primitive {
                owner: owner.map(str::to_owned),
                material: material.name.clone(),
                base_color: base.map(|[r, g, b, _]| [r, g, b]),
                points: points.chunks_exact(size).map(|point| place(Vec3::new(point[0], point[1], point[2]))).collect(),
                bones: if owner.is_none() { Some(self.bones(&raw.attributes)?) } else { None },
                order: self.read(raw.indices)?.1.into_iter().map(|index| index as u32).collect(),
            })
        };
        self.gltf.meshes.get(mesh)?.primitives.iter().map(one).collect()
    }

    /// В одних моделях деталь это кость скелета, в других ветка сцены: её имя без номера в конце.
    fn walk(&self, index: usize, place: &dyn Fn(Vec3) -> Vec3, owner: &str, found: &mut Vec<Primitive>) -> Option<()> {
        let Node { name, mesh, children, matrix } = self.gltf.nodes.get(index)?;
        let here = |point: Vec3| place(matrix.map_or(point, |elements| apply(&Mat4 { elements }, point)));
        if let Some(mesh) = mesh {
            found.extend(self.primitives(*mesh, Some(owner), &here)?);
        }
        let own = if mesh.is_none() { without_number(name) } else { owner };
        children.iter().try_for_each(|&child| self.walk(child, &here, own, found))
    }
}

fn apply(matrix: &Mat4, Vec3 { x, y, z }: Vec3) -> Vec3 {
    let m = &matrix.elements;
    let along = |row: usize| m[row] * x + m[row + 4] * y + m[row + 8] * z + m[row + 12];
    Vec3::new(along(0), along(1), along(2))
}

fn without_number(name: &str) -> &str {
    match name.rsplit_once('_') {
        Some((rest, number)) if !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit()) => rest,
        _ => name,
    }
}

impl Glb {
    /// `None`: файл битый или в нём то, чего у наших моделей не бывает.
    pub fn parse(bytes: &[u8]) -> Option<Self> {
        let header = u32::from_le_bytes(bytes.get(12..16)?.try_into().ok()?) as usize;
        let gltf: Gltf = serde_json::from_slice(bytes.get(20..20 + header)?).ok()?;
        let reader = Reader { gltf: &gltf, binary: bytes.get(28 + header..)? };
        let mut primitives = Vec::new();
        if gltf.skins.is_empty() {
            for &root in &gltf.scenes.first()?.nodes {
                reader.walk(root, &|point| point, "", &mut primitives)?;
            }
        } else {
            for mesh in 0..gltf.meshes.len() {
                primitives.extend(reader.primitives(mesh, None, &|point| point)?);
            }
        }
        Some(Self { primitives })
    }
}
