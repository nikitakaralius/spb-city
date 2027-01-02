use std::collections::VecDeque;

use gpu::shaders::jet::{BURST_FRAG, BURST_VERT};
use render::materials::MaterialOptions;
use render::scene::Scene;
use shared::math::Vec3;

use crate::battle::air::square;
use crate::shots::{Instance, InstanceLayer};

const LIMIT: usize = 96;
const LIFE: f64 = 1050.0;
const TRACER: f64 = 0.14;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Burst {
    from: Vec3,
    point: Vec3,
    /// Попал во что-то, значит есть взрыв.
    has_hit: bool,
    at: f64,
}

/// Трассы и взрывы всех очередей, в том числе на низком качестве без городских частиц.
#[derive(Clone, Debug, Default)]
pub struct Bursts(VecDeque<Burst>);

impl Bursts {
    /// `now`: часы игры, мс.
    pub fn add(&mut self, from: Vec3, point: Vec3, has_hit: bool, now: f64) {
        if self.0.len() == LIMIT {
            self.0.pop_front();
        }
        self.0.push_back(Burst { from, point, has_hit, at: now });
    }

    /// Что рисовать сейчас. Догоревшие исчезают.
    pub fn instances(&mut self, now: f64) -> Vec<Instance> {
        while self.0.front().is_some_and(|burst| now - burst.at > LIFE) {
            self.0.pop_front();
        }
        let shown = self.0.iter().flat_map(|&Burst { from, point, has_hit, at }| {
            let age = (now - at) / 1000.0;
            let instance = |kind: f64| [[from.x, from.y, from.z, age], [point.x, point.y, point.z, kind]];
            let has_tracer = age < TRACER && from != point;
            [has_hit.then(|| instance(0.0)), has_tracer.then(|| instance(1.0))].into_iter().flatten()
        });
        shown.collect()
    }
}

#[derive(Default)]
pub struct BurstLayer(Option<InstanceLayer>);

impl BurstLayer {
    pub fn show(&mut self, scene: &mut Scene, instances: &[Instance]) {
        if self.0.is_none() && instances.is_empty() {
            return;
        }
        let layer = self.0.get_or_insert_with(|| {
            let options = MaterialOptions {
                is_transparent: true,
                depth_write: false,
                casts_shadow: false,
                is_reflected: false,
                render_order: 6.0,
                ..MaterialOptions::default()
            };
            InstanceLayer::new(scene, square(), LIMIT * 2, (BURST_VERT, BURST_FRAG), &options)
        });
        layer.show(scene, instances);
    }
}
