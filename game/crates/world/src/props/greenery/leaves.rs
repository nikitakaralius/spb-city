//! Листопад вокруг игрока.

use gpu::scene::{Attribute, Geometry, Uniforms};
use gpu::shaders::engine::page::props::shaders::{FALLING_LEAF_FRAG, FALLING_LEAF_VERT};
use render::materials::MaterialOptions;
use render::meshes::MeshKey;
use render::scene::Scene;
use shared::math::{Sphere, Vec3};

use super::foliage::Growth;

const LEAVES: usize = 110;

pub(super) fn add_falling_leaves(scene: &mut Scene) -> MeshKey {
    let mut growth = Growth::new(77);
    let seeds: Vec<f32> = (0..LEAVES * 4).map(|_| growth.unit() as f32).collect();
    let mut geometry = Geometry::new()
        .with("position", Attribute::vertices(vec![-1f32, 0.0, -1.0, 1.0, 0.0, -1.0, 1.0, 0.0, 1.0, -1.0, 0.0, 1.0], 3))
        .with("iA", Attribute::instances(seeds, 4))
        .with("iB", Attribute::instances(vec![0f32; LEAVES * 4], 4))
        .with_index(vec![0u16, 2, 1, 0, 3, 2]);
    geometry.instances = Some(LEAVES);
    geometry.sphere = Some(Sphere { center: Vec3::ZERO, radius: 1e6 });
    let geometry = scene.store.add_geometry(geometry);
    let options = MaterialOptions { casts_shadow: false, is_reflected: false, ..MaterialOptions::default() };
    let mesh = scene.add_mesh(geometry, (FALLING_LEAF_VERT, FALLING_LEAF_FRAG), &Uniforms::new(), &options);
    scene.meshes[mesh].is_on = false;
    mesh
}
