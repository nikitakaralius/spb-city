use std::collections::HashMap;

use gpu::scene::{Attribute, Buffer, DrawRange, Geometry, PixelFormat, Pixels, Texture, TextureKey, Uniform, Uniforms, WHOLE};
use gpu::shaders::engine::page::people::crowd::create_crowd::shaders::{BREATH_FRAG, BREATH_VERT, CROWD_FRAG, CROWD_VERT};
use render::materials::MaterialOptions;
use render::meshes::MeshKey;
use render::scene::Scene;
use shared::math::Vec3;

use super::breath::{BREATH_CORNERS, BREATH_LIMIT, BREATH_QUADS};
use super::drawing::{CrowdBatch, CrowdDrawing, PersonModelKind};
use super::person_geometry::{PERSON_NUMBERS, PersonGeometry};
use crate::people::clips::CLIP_SHEET;

/// Сетка на видеокарте, её числа по людям и начало координат.
struct Layer {
    mesh: MeshKey,
    origin: Uniform,
    numbers: Buffer,
}

impl Layer {
    /// Показывает `count` экземпляров, `index_count` индексов из каждой сетки.
    fn show(&self, scene: &mut Scene, origin: [f64; 2], count: usize, index_count: usize) {
        scene.meshes[self.mesh].is_on = count > 0;
        if count > 0 {
            self.origin.set(Vec3::new(origin[0], 0.0, -origin[1]));
        }
        if let Some(geometry) = scene.store[scene.meshes[self.mesh].node].geometry() {
            scene.store[geometry].instances = Some(count);
            scene.store[geometry].draw_range = DrawRange { start: 0, count: index_count };
        }
    }
}

/// Толпа на видеокарте: по сетке на модель и облачка пара.
#[derive(Default)]
pub struct CrowdScreen {
    poses: Option<TextureKey>,
    models: HashMap<PersonModelKind, Layer>,
    breath: Option<Layer>,
}

fn pose_texture() -> Texture {
    let sheet = &*CLIP_SHEET;
    Texture::new(sheet.width as u32, sheet.height as u32, PixelFormat::Rgba32F, Pixels::Floats(sheet.texels.clone())).freed_after_upload()
}

fn model_geometry(model: &PersonGeometry, numbers: &Buffer) -> Geometry {
    let mut geometry = Geometry::new()
        .with("position", Attribute::vertices(model.positions.as_flattened().to_vec(), 3))
        .with("normal", Attribute::vertices(model.normals.as_flattened().to_vec(), 4).normalized())
        .with("aH", Attribute::vertices(model.parts.as_flattened().to_vec(), 4))
        .with("aB", Attribute::vertices(model.bones.as_flattened().to_vec(), 4))
        .with_index(model.indices.clone());
    for (i, name) in ["iA", "iB", "iC", "iD", "iE"].into_iter().enumerate() {
        geometry.set(name, Attribute::part(numbers, i * 4, 4));
    }
    geometry.instances = Some(0);
    geometry
}

fn create_model(scene: &mut Scene, batch: &CrowdBatch, poses: TextureKey) -> Layer {
    let numbers = Buffer::instances(vec![0f32; batch.kind.capacity() * PERSON_NUMBERS], PERSON_NUMBERS);
    let geometry = scene.store.add_geometry(model_geometry(&batch.geometry, &numbers));
    let origin = Uniform::new(Vec3::ZERO);
    let uniforms = Uniforms::new().with_shared("uO", &origin).with("uBn", poses);
    let mesh = scene.add_mesh(geometry, (CROWD_VERT, CROWD_FRAG), &uniforms, &MaterialOptions::default());
    scene.meshes[mesh].last_shadow_cascade = Some(1);
    Layer { mesh, origin, numbers }
}

fn create_breath(scene: &mut Scene) -> Layer {
    let corners = [BREATH_CORNERS; BREATH_QUADS].as_flattened().as_flattened().to_vec();
    let indices: Vec<u16> = (0..BREATH_QUADS as u16).flat_map(|quad| [0, 1, 2, 0, 2, 3].map(|vertex| vertex + quad * 4)).collect();
    let numbers = Buffer::instances(vec![0f32; BREATH_LIMIT * 8], 8);
    let mut geometry = Geometry::new()
        .with("position", Attribute::vertices(corners, 2))
        .with("iA", Attribute::part(&numbers, 0, 4))
        .with("iB", Attribute::part(&numbers, 4, 4))
        .with_index(indices);
    geometry.instances = Some(0);
    let geometry = scene.store.add_geometry(geometry);
    let origin = Uniform::new(Vec3::ZERO);
    let options = MaterialOptions {
        is_transparent: true,
        depth_write: false,
        casts_shadow: false,
        is_reflected: false,
        render_order: 40.0,
        ..MaterialOptions::default()
    };
    let mesh = scene.add_mesh(geometry, (BREATH_VERT, BREATH_FRAG), &Uniforms::new().with_shared("uO", &origin), &options);
    Layer { mesh, origin, numbers }
}

impl CrowdScreen {
    /// Отправляет посчитанную толпу в сцену. Зовётся и после расчёта, и после сдвига идущих.
    pub fn show(&mut self, scene: &mut Scene, drawing: &CrowdDrawing) {
        let origin = drawing.origin();
        let poses = *self.poses.get_or_insert_with(|| scene.store.add_texture(pose_texture()));
        for batch in drawing.batches() {
            let layer = self.models.entry(batch.kind).or_insert_with(|| create_model(scene, batch, poses));
            if !batch.instances.is_empty() {
                layer.numbers.write(0, &batch.instances);
            }
            layer.show(scene, origin, batch.count(), batch.index_count);
        }
        let breath = drawing.breath();
        if self.breath.is_none() && breath.is_empty() {
            return;
        }
        let layer = self.breath.get_or_insert_with(|| create_breath(scene));
        if !breath.is_empty() {
            layer.numbers.write(0, breath.as_flattened());
        }
        layer.show(scene, origin, breath.len(), WHOLE);
    }

    /// Убирает толпу со сцены.
    pub fn hide(&self, scene: &mut Scene) {
        for layer in self.models.values().chain(&self.breath) {
            scene.meshes[layer.mesh].is_on = false;
        }
    }
}
