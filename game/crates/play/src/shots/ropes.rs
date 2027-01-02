use gpu::scene::{Attribute, Geometry};
use gpu::shaders::world::shaders::{ROPE_FRAG, ROPE_VERT};
use render::materials::MaterialOptions;
use render::scene::Scene;
use shared::math::Vec3;

use super::{Instance, InstanceLayer};

/// Натянутый трос от руки до точки зацепа, в осях сцены.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Line {
    pub from: Vec3,
    pub to: Vec3,
}

const LIMIT: usize = 24;

/// Рисует все тросы одной сеткой. Сетка заводится к первому тросу.
#[derive(Default)]
pub struct RopeLayer(Option<InstanceLayer>);

impl RopeLayer {
    pub fn show(&mut self, scene: &mut Scene, lines: &[Line]) {
        if self.0.is_none() && lines.is_empty() {
            return;
        }
        let layer = self.0.get_or_insert_with(|| {
            let corners = vec![-1f32, 0., 1., 0., 1., 1., -1., 1.];
            let geometry = Geometry::new().with("position", Attribute::vertices(corners, 2)).with_index(vec![0u16, 1, 2, 0, 2, 3]);
            let options = MaterialOptions { casts_shadow: false, is_reflected: false, ..MaterialOptions::default() };
            InstanceLayer::new(scene, geometry, LIMIT, (ROPE_VERT, ROPE_FRAG), &options)
        });
        let instances: Vec<Instance> = lines.iter().map(|line| [line.from, line.to].map(|Vec3 { x, y, z }| [x, y, z, 0.0])).collect();
        layer.show(scene, &instances);
    }
}
