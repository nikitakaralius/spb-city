//! Листопад вокруг игрока.

use gpu::scene::{Attribute, Geometry, Uniforms};
use gpu::shaders::engine::page::props::shaders::{FALLING_LEAF_FRAG, FALLING_LEAF_VERT};
use render::materials::MaterialOptions;
use render::meshes::MeshKey;
use render::scene::Scene;
use shared::math::{Sphere, Vec3};

use super::foliage::Growth;

const LEAVES: usize = 110;

fn leaf_places() -> Vec<f32> {
    let mut growth = Growth::new(77);
    (0..LEAVES * 4).map(|_| growth.unit() as f32).collect()
}

pub(super) fn add_falling_leaves(scene: &mut Scene) -> MeshKey {
    let mut geometry = Geometry::new()
        .with("position", Attribute::vertices(vec![-1f32, 0.0, -1.0, 1.0, 0.0, -1.0, 1.0, 0.0, 1.0, -1.0, 0.0, 1.0], 3))
        .with("iA", Attribute::instances(leaf_places(), 4))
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

#[cfg(test)]
mod tests {
    use serde_json::Value;
    use shared::digest::Digest;

    #[test]
    fn place_falling_leaves_matches_old_game() {
        // Arrange
        let reference: Value = serde_json::from_str(include_str!("../../../tests/garden.json")).unwrap();

        // Act
        let places = super::leaf_places();

        // Assert
        assert_eq!(Digest::new().numbers(&places).hex(), reference["leaves"]);
    }
}
