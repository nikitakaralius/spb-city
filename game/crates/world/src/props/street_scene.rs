//! Предметы, которые можно сдвинуть, птицы, катер игрока и ткань: их сетки в сцене.

use canvas::Studio;
use gpu::scene::{Attribute, Buffer, Geometry, GeometryKey, PixelFormat, Pixels, Sampling, Texture, TextureKey, Uniform, Uniforms};
use gpu::shaders::engine::page::people::shaders::{PERSON_FRAG, PERSON_VERT};
use render::instances::prop_geometry;
use render::materials::MaterialOptions;
use render::meshes::MeshKey;
use render::scene::Scene;
use shared::math::{Mat4, Sphere, Vec3};

use super::catalog::PropModel;
use super::cloth_atlas::ClothAtlas;
use crate::physics::cloth::{ATLAS_SIZE, Cloth, ClothMesh};
use crate::physics::loose::{LooseProps, SlotMesh};

/// Предметы вокруг игрока видны не дальше этого, м.
const PROPS_RADIUS: f64 = 160.0;
const CLOTH_RADIUS: f64 = 150.0;

/// Сетка, у которой место вершины задаёт матрица из картинки.
struct BoneMesh {
    mesh: MeshKey,
    geometry: GeometryKey,
    bones: TextureKey,
    transform: Uniform,
    index: Buffer,
    radius: f64,
}

impl BoneMesh {
    fn new(scene: &mut Scene, geometry: Geometry, bones: Vec<f32>, picture: Texture, capacity: usize, radius: f64) -> Self {
        let index = Buffer::index(vec![0u16; capacity]);
        let mut geometry = geometry;
        geometry.set_index(Some(index.clone()));
        geometry.set_draw_range(0, 0);
        let geometry = scene.store.add_geometry(geometry);
        let rows = (bones.len() / 16) as u32;
        let bones = scene.store.add_texture(Texture::new(4, rows, PixelFormat::Rgba32F, Pixels::Floats(bones)));
        let picture = scene.store.add_texture(picture);
        let transform = Uniform::new(Mat4::IDENTITY);
        let uniforms = Uniforms::new().with_shared("uW", &transform).with("uBn", bones).with("uAt", picture);
        let options = MaterialOptions { is_reflected: false, ..MaterialOptions::default() };
        let mesh = scene.add_mesh(geometry, (PERSON_VERT, PERSON_FRAG), &uniforms, &options);
        scene.meshes[mesh].is_on = false;
        Self { mesh, geometry, bones, transform, index, radius }
    }

    fn write_index(&self, scene: &mut Scene, indices: &[u16]) {
        self.index.write(0, indices);
        scene.store[self.geometry].set_draw_range(0, indices.len());
    }

    /// center: игрок на карте; is_rich: тень ещё и во втором каскаде.
    fn place(&self, scene: &mut Scene, [origin_x, origin_z]: [f64; 2], [x, y]: [f64; 2], is_rich: bool) {
        self.transform.set(Mat4::translation(origin_x, 0.0, origin_z));
        scene.store[self.geometry].sphere = Some(Sphere { center: Vec3::new(x, 4.0, -y), radius: self.radius });
        let mesh = &mut scene.meshes[self.mesh];
        mesh.is_on = true;
        mesh.last_shadow_cascade = Some(i32::from(is_rich));
    }
}

/// Ткань в сцене.
struct ClothScene {
    drawn: BoneMesh,
    positions: Buffer,
    normals: Buffer,
    uvs: Buffer,
}

impl ClothScene {
    fn new(scene: &mut Scene, mesh: &ClothMesh, atlas: Vec<u8>) -> Self {
        let positions = Buffer::vertices(mesh.positions.as_flattened().to_vec(), 3);
        let normals = Buffer::vertices(mesh.normals.as_flattened().to_vec(), 3);
        let uvs = Buffer::vertices(mesh.uvs.as_flattened().to_vec(), 2);
        let geometry = Geometry::new()
            .with("position", Attribute::new(positions.clone()))
            .with("normal", Attribute::new(normals.clone()))
            .with("color", Attribute::vertices(mesh.colors.as_flattened().to_vec(), 4))
            .with("aB", Attribute::vertices(vec![0f32; mesh.positions.len() * 3], 3))
            .with("aT", Attribute::new(uvs.clone()));
        let [width, height] = ATLAS_SIZE;
        let picture = Texture::new(width, height, PixelFormat::Rgba8, Pixels::Bytes(atlas))
            .with_sampling(Sampling::SMOOTH.with_anisotropy(8))
            .with_mips()
            .freed_after_upload();
        let still = Mat4::IDENTITY.elements.map(|value| value as f32).to_vec();
        let drawn = BoneMesh::new(scene, geometry, still, picture, mesh.index_capacity(), CLOTH_RADIUS);
        Self { drawn, positions, normals, uvs }
    }

    fn show(&self, scene: &mut Scene, mesh: &mut ClothMesh, player: [f64; 2], is_rich: bool) {
        let changes = mesh.take_changes();
        if changes.indices {
            self.drawn.write_index(scene, &mesh.indices);
        }
        if changes.uvs {
            self.uvs.write(0, mesh.uvs.as_flattened());
        }
        if !mesh.changed.is_empty() {
            let rows = mesh.changed.clone();
            self.positions.write(rows.start * 3, mesh.positions[rows.clone()].as_flattened());
            self.normals.write(rows.start * 3, mesh.normals[rows].as_flattened());
        }
        self.drawn.place(scene, mesh.origin, player, is_rich);
    }
}

/// Катер игрока: качается на волне вместе с камерой.
pub struct BoatScene(BoneMesh);

const BOAT_RADIUS: f64 = 12.0;

impl BoatScene {
    pub fn new(scene: &mut Scene) -> Self {
        let boat = PropModel::TourBoat.build();
        let geometry = prop_geometry(&boat)
            .with("aB", Attribute::vertices(vec![0f32; boat.positions.len() * 3], 3))
            .with("aT", Attribute::vertices(vec![-1f32; boat.positions.len() * 2], 2));
        let still = Mat4::IDENTITY.elements.map(|value| value as f32).to_vec();
        let white = Texture::new(1, 1, PixelFormat::Rgba8, Pixels::Bytes(vec![255; 4]));
        let drawn = BoneMesh::new(scene, geometry, still, white, boat.indices.len(), BOAT_RADIUS);
        let indices: Vec<u16> = boat.indices.iter().map(|&index| index as u16).collect();
        drawn.write_index(scene, &indices);
        Self(drawn)
    }

    /// `pose`: поворот по строкам и место в сцене. Пусто: игрок не на катере.
    pub fn show(&self, scene: &mut Scene, pose: Option<([f64; 9], Vec3)>, is_rich: bool) {
        let Some((r, place)) = pose else {
            scene.meshes[self.0.mesh].is_on = false;
            return;
        };
        if let Some(bones) = scene.store.texture_mut(self.0.bones) {
            let columns = [r[0], r[3], r[6], 0.0, r[1], r[4], r[7], 0.0, r[2], r[5], r[8], 0.0, 0.0, place.y, 0.0, 1.0];
            bones.set_pixels(Pixels::Floats(columns.map(|value| value as f32).to_vec()));
        }
        self.0.place(scene, [place.x, place.z], [place.x, -place.z], is_rich);
    }
}

/// Сетки всего, что лежит и висит на улицах. Считает их [`LooseProps`].
pub struct StreetScene {
    props: BoneMesh,
    atlas: ClothAtlas,
    /// готовый атлас ждёт, пока из него сделают сетку
    picture: Option<Vec<u8>>,
    cloth: Option<ClothScene>,
}

fn props_mesh(scene: &mut Scene, mesh: &SlotMesh) -> BoneMesh {
    let vertices = &mesh.vertices;
    let geometry = Geometry::new()
        .with("position", Attribute::vertices(vertices.positions.clone(), 3))
        .with("normal", Attribute::vertices(vertices.normals.clone(), 3))
        .with("color", Attribute::vertices(vertices.colors.clone(), 4))
        .with("aB", Attribute::vertices(vertices.bones.clone(), 3))
        .with("aT", Attribute::vertices(vec![-1f32; mesh.vertex_count() * 2], 2));
    let white = Texture::new(1, 1, PixelFormat::Rgba8, Pixels::Bytes(vec![255; 4]));
    BoneMesh::new(scene, geometry, mesh.matrices.clone(), white, mesh.triangle_count() * 3, PROPS_RADIUS)
}

impl StreetScene {
    pub fn new(scene: &mut Scene, props: &LooseProps, studio: &Studio) -> Self {
        Self { props: props_mesh(scene, props.mesh()), atlas: ClothAtlas::new(studio), picture: None, cloth: None }
    }

    /// Рисует следующую часть картинок ткани: это `paint_atlas` для [`LooseProps::step`].
    pub fn paint_atlas(&mut self) -> bool {
        self.picture = self.atlas.step();
        self.picture.is_some()
    }

    /// Кладёт в сцену то, что посчитал [`LooseProps::step`]. player: место на карте.
    pub fn show(&mut self, scene: &mut Scene, props: &mut LooseProps, player: [f64; 2], is_rich: bool) {
        self.show_props(scene, props, player, is_rich);
        self.show_cloth(scene, &mut props.cloth, player, is_rich);
    }

    fn show_props(&self, scene: &mut Scene, props: &mut LooseProps, player: [f64; 2], is_rich: bool) {
        if !props.is_visible() {
            scene.meshes[self.props.mesh].is_on = false;
            return;
        }
        let mesh = props.mesh_mut();
        let changes = mesh.take_changes();
        if changes.indices {
            self.props.write_index(scene, &mesh.indices);
        }
        if changes.matrices
            && let Some(bones) = scene.store.texture_mut(self.props.bones)
        {
            bones.set_pixels(Pixels::Floats(mesh.matrices.clone()));
        }
        self.props.place(scene, mesh.origin, player, is_rich);
    }

    fn show_cloth(&mut self, scene: &mut Scene, cloth: &mut Cloth, player: [f64; 2], is_rich: bool) {
        if let Some(picture) = self.picture.take() {
            self.cloth = Some(ClothScene::new(scene, &cloth.mesh, picture));
        }
        let Some(drawn) = &self.cloth else { return };
        if cloth.is_visible() {
            drawn.show(scene, &mut cloth.mesh, player, is_rich);
        } else {
            scene.meshes[drawn.drawn.mesh].is_on = false;
        }
    }
}
