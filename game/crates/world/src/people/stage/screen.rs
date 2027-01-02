use gpu::scene::{Attribute, Geometry, GeometryKey, PixelFormat, Pixels, Sampling, Texture, TextureKey, Uniform, Uniforms};
use gpu::shaders::engine::page::people::shaders::{PERSON_FRAG, PERSON_VERT};
use render::materials::MaterialOptions;
use render::meshes::MeshKey;
use render::post::WalkerTrack;
use render::scene::Scene;
use shared::math::{Mat4, Sphere, Vec3};

use super::Stage;

/// Надписи площадки: точки сверху вниз, по четыре байта.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picture {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

impl Default for Picture {
    /// Чистый лист, когда надписей нет.
    fn default() -> Self {
        Self { width: 1, height: 1, rgba: vec![255; 4] }
    }
}

/// Площадка с фигурами на видеокарте.
pub struct StageScreen {
    pub mesh: MeshKey,
    geometry: GeometryKey,
    bones: TextureKey,
    picture: TextureKey,
    transform: Uniform,
    /// Вокруг площадки на столько метров могут стоять фигуры.
    size: f64,
}

impl StageScreen {
    /// Звать, когда на площадке уже все люди и вещи.
    pub fn new(scene: &mut Scene, stage: &Stage, picture: Picture, size: f64) -> Self {
        let mesh = &stage.mesh;
        let geometry = Geometry::new()
            .with("position", Attribute::vertices(mesh.positions.as_flattened().to_vec(), 3))
            .with("normal", Attribute::vertices(mesh.normals.as_flattened().to_vec(), 3))
            .with("color", Attribute::vertices(mesh.colors.as_flattened().to_vec(), 4))
            .with("aB", Attribute::vertices(mesh.bones.as_flattened().to_vec(), 3))
            .with("aT", Attribute::vertices(mesh.uvs.as_flattened().to_vec(), 2))
            .with_index(mesh.indices.clone());
        let geometry = scene.store.add_geometry(geometry);
        let rows = stage.bone_count();
        let bones = scene.store.add_texture(Texture::new(4, rows as u32, PixelFormat::Rgba32F, Pixels::Floats(vec![0.0; rows * 16])));
        let picture = Texture::new(picture.width, picture.height, PixelFormat::Rgba8, Pixels::Bytes(picture.rgba))
            .with_sampling(Sampling::SMOOTH.with_anisotropy(8))
            .with_mips()
            .freed_after_upload();
        let picture = scene.store.add_texture(picture);
        let transform = Uniform::new(Mat4::IDENTITY);
        let uniforms = Uniforms::new().with_shared("uW", &transform).with("uBn", bones).with("uAt", picture).with("uSn", 1.0);
        let options = MaterialOptions { is_reflected: false, ..MaterialOptions::default() };
        let mesh = scene.add_mesh(geometry, (PERSON_VERT, PERSON_FRAG), &uniforms, &options);
        scene.meshes[mesh].last_shadow_cascade = Some(1);
        scene.meshes[mesh].is_on = false;
        Self { mesh, geometry, bones, picture, transform, size }
    }

    /// Площадка больше не нужна: отдаёт её память видеокарты.
    pub fn remove(self, scene: &mut Scene) {
        scene.drop_mesh(self.mesh);
        scene.store.remove_texture(self.bones);
        scene.store.remove_texture(self.picture);
    }

    /// `smooth`: номер сдвига человека для сглаживания, его даёт `render::post::Motion::track_walker`.
    pub fn show(
        &self,
        scene: &mut Scene,
        stage: &mut Stage,
        player: [f64; 2],
        eye_height: f64,
        smooth: impl FnMut(&mut WalkerTrack, Vec3) -> usize,
    ) {
        let is_visible = stage.is_visible(player, eye_height);
        scene.meshes[self.mesh].is_on = is_visible;
        if !is_visible {
            return;
        }
        self.transform.set(stage.transform());
        let [x, y] = stage.place();
        scene.store[self.geometry].sphere = Some(Sphere { center: Vec3::new(x, stage.base() + 4.0, -y), radius: self.size });
        if let (Some(texels), Some(texture)) = (stage.bone_texels(player, smooth), scene.store.texture_mut(self.bones)) {
            texture.set_pixels(Pixels::Floats(texels.to_vec()));
        }
    }
}
