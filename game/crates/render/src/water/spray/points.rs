use crate::materials::{MaterialOptions, ShaderText};
use crate::scene::Scene;
use gpu::scene::{Geometry, Node, NodeKey, Uniforms};

/// Добавляет в сцену прозрачные точки. Показывают их только в проходе игрока.
pub(super) fn add_points(scene: &mut Scene, geometry: Geometry, shaders: (ShaderText, ShaderText)) -> NodeKey {
    let options = MaterialOptions { is_transparent: true, depth_write: false, ..MaterialOptions::default() };
    let material = scene.create_material(shaders, &Uniforms::new(), &options);
    let geometry = scene.store.add_geometry(geometry);
    scene.add_hidden(Node::points(geometry, material), 4.0)
}
