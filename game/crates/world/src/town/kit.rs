use std::collections::HashMap;

use city::landmarks::statue_models::{StatueModel, statue_models};
use gpu::scene::{Attribute, Buffer, Geometry, Numbers, Pixels, Sampling, Texture, TextureKey, Uniform, Uniforms};
use gpu::scene::{PixelFormat, Store};
use render::instances::prop_geometry;
use render::materials::{MaterialOptions, ShaderText};
use render::meshes::MeshKey;
use render::scene::Scene;
use shared::city::TILE_SIZE;
use shared::math::{Mat4, Sphere, Vec3};

use city::tiles::TileMesh;
use gpu::shaders::engine::page::shaders::surface::{INSTANCED_FRAG, INSTANCED_VERT};

use crate::props::{InstanceLists, PropModel};

const HALF: f64 = TILE_SIZE / 2.0;
/// Сетки плиток хранят места целыми, шаг 5 см.
const TILE_STEP: f64 = 0.05;
/// Предметы улицы мельче, у них шаг 1 см.
const STREET_STEP: f64 = 0.01;

/// Чья сетка у копий: готовая модель или подробный памятник.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Shape {
    Model(PropModel),
    Statue,
    Bust,
}

/// Общее у всех плиток: сетки предметов, порядок вершин стен и карнизов.
#[derive(Debug)]
pub(super) struct TownKit {
    matrix: Uniform,
    scale: Uniform,
    street_scale: Uniform,
    pub wall_index: Buffer,
    pub cornice_index: Buffer,
    shapes: HashMap<Shape, Geometry>,
}

/// Порядок вершин карниза: профиль двумя полосами.
fn cornice_index() -> Buffer {
    let strips = (0..7).chain(8..11);
    let corners = strips.flat_map(|i| [i * 2, i * 2 + 1, i * 2 + 3, i * 2, i * 2 + 3, i * 2 + 2]);
    Buffer::index(corners.collect::<Vec<u16>>())
}

fn statue_geometry(model: &StatueModel) -> Geometry {
    Geometry::new()
        .with("position", Attribute::vertices(model.positions.clone(), 3))
        .with("normal", Attribute::vertices(model.normals.clone(), 3))
        .with("color", Attribute::vertices(model.colors.clone(), 4))
        .with_index(model.indices.clone())
}

pub(super) fn owned(attribute: Attribute) -> Attribute {
    Attribute { buffer: attribute.buffer.freed_after_upload(), ..attribute }
}

/// Шар вокруг плитки. Высота: его середины.
pub(super) fn tile_sphere([x, y]: [f64; 2], height: f64, radius: f64) -> Option<Sphere> {
    Some(Sphere { center: Vec3::new(x + HALF, height, -y - HALF), radius })
}

impl Default for TownKit {
    fn default() -> Self {
        Self {
            matrix: Uniform::new(Mat4::IDENTITY),
            scale: Uniform::new(TILE_STEP),
            street_scale: Uniform::new(STREET_STEP),
            wall_index: Buffer::index(vec![0u16, 1, 2, 0, 2, 3]),
            cornice_index: cornice_index(),
            shapes: HashMap::new(),
        }
    }
}

impl TownKit {
    /// Свои значения сеток плитки с таким началом координат.
    pub fn tile_uniforms(&self, origin: &Uniform) -> Uniforms {
        Uniforms::new().with_shared("uO", origin).with_shared("uMat", &self.matrix).with_shared("uS", &self.scale)
    }

    /// То же для предметов улицы: их места считаны от середины плитки.
    pub fn street_uniforms(&self, [x, y]: [f64; 2]) -> Uniforms {
        let middle = Uniform::new(Vec3::new(x + HALF, 0.0, -y - HALF));
        Uniforms::new().with_shared("uO", &middle).with_shared("uMat", &self.matrix).with_shared("uS", &self.street_scale)
    }

    /// Сетка предмета с местами для копий. Вершины у всех плиток общие.
    pub fn instanced(&mut self, shape: Shape, places: Buffer, params: Buffer, count: usize) -> Geometry {
        let model = self.shapes.entry(shape).or_insert_with(|| match shape {
            Shape::Model(model) => prop_geometry(&model.build()),
            Shape::Statue => statue_geometry(&statue_models().statue),
            Shape::Bust => statue_geometry(&statue_models().bust),
        });
        let mut geometry = Geometry::new();
        for (name, attribute) in model.attributes() {
            geometry.set(name, attribute.clone());
        }
        geometry.set_index(model.index().cloned());
        geometry.set("iA", Attribute::new(places));
        geometry.set("iB", Attribute::new(params));
        geometry.instances = Some(count);
        geometry
    }

    /// Копии, которые больше не переставляют: их места уходят из памяти вместе с отправкой в видеокарту.
    pub fn add_still(&mut self, scene: &mut Scene, shape: Shape, lists: InstanceLists, placing: &Placing<'_>) -> MeshKey {
        let count = lists.len();
        let [places, params] = [lists.places, lists.params].map(|list| Buffer::instances(list, 4).freed_after_upload());
        let mut geometry = self.instanced(shape, places, params, count);
        geometry.sphere = placing.sphere;
        add_instances(scene, geometry, placing.origin, placing.options)
    }
}

/// Куда и чем рисовать копии.
pub(super) struct Placing<'a> {
    pub origin: &'a Uniform,
    pub sphere: Option<Sphere>,
    pub options: &'a MaterialOptions,
}

const INSTANCED: (ShaderText, ShaderText) = (INSTANCED_VERT, INSTANCED_FRAG);

pub(super) fn add_instances(scene: &mut Scene, geometry: Geometry, origin: &Uniform, options: &MaterialOptions) -> MeshKey {
    let geometry = scene.store.add_geometry(geometry);
    scene.add_mesh(geometry, INSTANCED, &Uniforms::new().with_shared("uO", origin), options)
}

/// Предметы, которых нет в зеркале воды.
pub(super) fn unreflected(defines: &str) -> MaterialOptions {
    MaterialOptions { is_reflected: false, ..MaterialOptions::with_defines(defines) }
}

pub(super) fn tile_geometry(mesh: TileMesh, origin: [f64; 2], height: f64) -> Geometry {
    let index: Numbers = if mesh.has_short_indices() {
        mesh.indices.iter().map(|&index| index as u16).collect::<Vec<_>>().into()
    } else {
        mesh.indices.into()
    };
    let mut geometry = Geometry::new()
        .with("aP", owned(Attribute::vertices(mesh.positions, 4)))
        .with("aN", owned(Attribute::vertices(mesh.normals, 4)))
        .with("aK", owned(Attribute::vertices(mesh.colors, 4)))
        .with("aT", owned(Attribute::vertices(mesh.uvs, 2)));
    geometry.set_index(Some(Buffer::index(index).freed_after_upload()));
    geometry.sphere = tile_sphere(origin, height / 2.0, 420.0 + height / 2.0);
    geometry
}

fn add_picture(store: &mut Store, width: u32, height: u32, format: PixelFormat, pixels: Vec<u16>) -> TextureKey {
    let texture = Texture::new(width, height, format, Pixels::Shorts(pixels));
    store.add_texture(texture.with_sampling(Sampling::SMOOTH.with_anisotropy(8)).with_mips().freed_after_upload())
}

pub(super) fn add_ground_picture(store: &mut Store, side: u32, pixels: Vec<u16>) -> TextureKey {
    add_picture(store, side, side, PixelFormat::Rgb5A1, pixels)
}

pub(super) fn add_sign_picture(store: &mut Store, height: u32, pixels: Vec<u16>) -> TextureKey {
    add_picture(store, SIGN_WIDTH, height, PixelFormat::Rgba4, pixels)
}

pub(super) const SIGN_WIDTH: u32 = 2048;
