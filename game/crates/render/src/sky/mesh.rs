use crate::materials::MaterialOptions;
use crate::meshes::MeshKey;
use crate::scene::Scene;
use gpu::scene::{Attribute, Geometry, Uniforms};
use gpu::shaders::engine::page::shaders::{SKY_FRAG, SKY_VERT};

/// Небо на весь экран. Рисуется после города, только там, где ничего нет.
pub fn add_sky(scene: &mut Scene) -> MeshKey {
    let triangle = vec![-1f32, -1.0, 0.0, 3.0, -1.0, 0.0, -1.0, 3.0, 0.0];
    let geometry = scene.store.add_geometry(Geometry::new().with("position", Attribute::vertices(triangle, 3)));
    let options = MaterialOptions { casts_shadow: false, render_order: 1.0, depth_write: false, ..MaterialOptions::default() };
    let sky = scene.add_mesh(geometry, (SKY_VERT, SKY_FRAG), &Uniforms::new(), &options);
    scene.meshes[sky].is_sky = true;
    sky
}
