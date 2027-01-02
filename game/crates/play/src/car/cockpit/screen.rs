//! Тонкий слой: салон и мокрое стекло в сцене видеокарты.

use canvas::Studio;
use gpu::scene::{Attribute, Geometry, PixelFormat, Pixels, Sampling, Texture, TextureKey, Uniform, Uniforms};
use gpu::shaders::engine::page::player::shaders::{CABIN_FRAG, CABIN_VERT, WINDSHIELD_FRAG, WINDSHIELD_VERT};
use render::materials::MaterialOptions;
use render::meshes::MeshKey;
use render::scene::Scene;
use render::stage::Stage;
use shared::math::{Mat4, Vec2, Vec3, Vec4};

use super::atlas::{ATLAS_HEIGHT, ATLAS_WIDTH, WallClock, dashboard_atlas};
use super::build::{cockpit_mesh, windshield_glass};
use super::motion::{CockpitPose, WIPERS};
use crate::car::player::DEPTH_SQUASH;

/// Из точек от камеры на экран, глубина салона сжата.
pub fn cabin_to_screen(to_screen: &Mat4, eye: Vec3) -> Mat4 {
    DEPTH_SQUASH * *to_screen * Mat4::translation(eye.x, eye.y, eye.z)
}

/// Салон в сцене. Строится сразу, показывается, когда игрок за рулём и смотрит изнутри.
#[derive(Debug)]
pub struct Cockpit {
    cabin: MeshKey,
    glass: MeshKey,
    parts: Uniform,
    /// Кузов отдельно: стеклу детали не нужны.
    body: Uniform,
    to_screen: Uniform,
    lights: Uniform,
    mirror_cars: Uniform,
    wiper: Uniform,
    time: Uniform,
    speed: Uniform,
}

fn vec4([x, y, z, w]: [f64; 4]) -> Vec4 {
    Vec4::new(x, y, z, w)
}

fn picture(scene: &mut Scene, studio: &Studio, time: WallClock) -> TextureKey {
    let picture = Texture::new(ATLAS_WIDTH as u32, ATLAS_HEIGHT as u32, PixelFormat::Rgba8, Pixels::Bytes(dashboard_atlas(studio, time)));
    scene.store.add_texture(picture.with_sampling(Sampling::SMOOTH.with_anisotropy(4)).with_mips().freed_after_upload())
}

fn cabin_geometry() -> Geometry {
    let mesh = cockpit_mesh();
    let column = |rows: &[f32], size: usize| Attribute::vertices(rows.to_vec(), size);
    Geometry::new()
        .with("position", column(mesh.positions.as_flattened(), 3))
        .with("normal", column(mesh.normals.as_flattened(), 3))
        .with("color", column(mesh.colors.as_flattened(), 4))
        .with("aT", column(mesh.details.as_flattened(), 3))
        .with_index(mesh.indices)
}

fn glass_geometry() -> Geometry {
    let (positions, places) = windshield_glass();
    Geometry::new()
        .with("position", Attribute::vertices(positions.as_flattened().to_vec(), 3))
        .with("aB", Attribute::vertices(places.as_flattened().to_vec(), 2))
        .with_index(vec![0u32, 1, 2, 0, 2, 3])
}

impl Cockpit {
    pub fn new(scene: &mut Scene, studio: &Studio, time: WallClock) -> Self {
        let atlas = picture(scene, studio, time);
        let parts = Uniform::new(vec![Mat4::IDENTITY; 10]);
        let [body, to_screen] = std::array::from_fn(|_| Uniform::new(Mat4::IDENTITY));
        let lights = Uniform::new(Vec4::ZERO);
        let mirror_cars = Uniform::new(vec![Vec4::ZERO; 3]);
        let wiper = Uniform::new(Vec4::new(-1.0, 1.0, 0.0, 0.0));
        let [time, speed] = std::array::from_fn(|_| Uniform::new(0.0));
        let cabin_uniforms = Uniforms::new()
            .with_shared("uK", &parts)
            .with_shared("uVR", &to_screen)
            .with("uAt", Some(atlas))
            .with_shared("uDl", &lights)
            .with_shared("uRv", &mirror_cars);
        let hidden = MaterialOptions { casts_shadow: false, is_reflected: false, ..MaterialOptions::default() };
        let shape = scene.store.add_geometry(cabin_geometry());
        let cabin = scene.add_mesh(shape, (CABIN_VERT, CABIN_FRAG), &cabin_uniforms, &hidden);
        let glass_uniforms = Uniforms::new()
            .with_shared("uK0", &body)
            .with_shared("uVR", &to_screen)
            .with_shared("uW", &wiper)
            .with("uWp", WIPERS.map(|pivot| Vec2::new(pivot[0], 0.0)).to_vec())
            .with_shared("uRt", &time)
            .with_shared("uRs", &speed);
        let wet = MaterialOptions { is_transparent: true, depth_write: false, render_order: 40.0, ..hidden };
        let shape = scene.store.add_geometry(glass_geometry());
        let glass = scene.add_mesh(shape, (WINDSHIELD_VERT, WINDSHIELD_FRAG), &glass_uniforms, &wet);
        scene.meshes[cabin].sort_rank = 0.0;
        let cockpit = Self { cabin, glass, parts, body, to_screen, lights, mirror_cars, wiper, time, speed };
        cockpit.hide(scene);
        cockpit
    }

    /// Разбирает шейдеры заранее: первый взгляд из салона их не ждёт.
    pub fn warm(&self, stage: &mut Stage) {
        for mesh in [self.cabin, self.glass] {
            let node = stage.scene.meshes[mesh].node;
            stage.renderer.warm(&stage.scene.store, node);
        }
    }

    pub fn hide(&self, scene: &mut Scene) {
        scene.meshes[self.cabin].is_on = false;
        scene.meshes[self.glass].is_on = false;
    }

    /// Ставит салон по числам кадра. Матрицу экрана потом даёт [`Self::aim`].
    pub fn show(&self, scene: &mut Scene, pose: &CockpitPose) {
        self.parts.set(pose.parts.to_vec());
        self.body.set(pose.parts[0]);
        self.lights.set(vec4(pose.lights));
        self.mirror_cars.set(pose.mirror_cars.map(vec4).to_vec());
        self.time.set(pose.time);
        self.speed.set(pose.speed);
        if let Some(wiper) = pose.rain {
            self.wiper.set(vec4(wiper));
        }
        scene.meshes[self.cabin].is_on = true;
        scene.meshes[self.glass].is_on = pose.rain.is_some();
    }

    /// Перед самой сценой: камера уже дрогнула на долю точки.
    pub fn aim(&self, scene: &Scene) {
        self.to_screen.set(cabin_to_screen(&scene.shared.to_screen.mat4(), scene.shared.eye.vec3()));
    }
}
