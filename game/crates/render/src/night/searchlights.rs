use super::light_mesh::{add_hidden, glowing, repeated};
use crate::scene::Scene;
use gpu::scene::{Attribute, Node, NodeKey, Store, Uniform, Uniforms};
use gpu::shaders::engine::page::render::night_lights::create_night_lights::shaders::{SEARCHLIGHT_FRAG, SEARCHLIGHT_VERT};
use shared::js;
use shared::math::{Vec2, length2};

/// Место на карте и высота. Последний это маяк в парке 300-летия.
const SPOTS: [[f64; 3]; 8] = [
    [-560., 560., 4.],
    [-505., 640., 4.],
    [-150., 985., 4.],
    [60., 1010., 4.],
    [-265., 215., 4.],
    [75., 428., 4.],
    [-820., 150., 4.],
    [-6414.2, 4732.5, 20.6],
];

/// Лучи прожекторов в небо.
#[derive(Debug)]
pub(super) struct Searchlights {
    node: NodeKey,
    strength: Uniform,
}

impl Searchlights {
    pub fn new(scene: &mut Scene) -> Self {
        let corners = [-1., 0., 0., 1., 0., 0., 1., 0.25, 0., -1., 0.25, 0., 1., 1., 0., -1., 1., 0.];
        let place = |(i, [x, y, height]): (usize, [f64; 3])| [x, height, -y, i as f64].map(|number| number as f32);
        let places: Vec<f32> = SPOTS.into_iter().enumerate().flat_map(place).collect();
        let beams = repeated(&corners, 3, vec![0, 1, 2, 0, 2, 3, 3, 2, 4, 3, 4, 5]).with("iP", Attribute::instances(places, 4));
        let beams = scene.store.add_geometry(beams);
        let strength = Uniform::new(0);
        let uniforms = Uniforms::new().with_shared("uBm", &strength);
        let material = scene.create_material((SEARCHLIGHT_VERT, SEARCHLIGHT_FRAG), &uniforms, &glowing());
        Self { node: add_hidden(scene, Node::mesh(beams, material), 4.), strength }
    }

    pub fn step(&self, store: &mut Store, is_active: bool, dt: f64, eye: Vec2, night: f64) {
        let change = if is_active { dt * 0.5 } else { -dt * 0.4 };
        let strength = js::max(0., js::min(1., self.strength.number() + change));
        self.strength.set(strength);
        let sees_beacon = night > 0.3 && length2(eye.x + 6414., eye.y - 4732.) < 4500.;
        store[self.node].is_visible = strength > 0. || sees_beacon;
    }
}
