use super::clouds::{CLOUD_WIND, Clouds, UNSET};
use super::meshes::{WeatherMesh, add_hidden, as_haze};
use super::system::WeatherFrame;
use crate::workshop::Workshop;
use gpu::scene::{Attribute, Geometry, Node, NodeKey, Store, TextureKey, Uniforms};
use gpu::shaders::engine::page::shaders::clouds::{AERIAL_CLOUD_FRAG, AERIAL_CLOUD_VERT};
use shared::js;
use shared::math::{Vec3, Vec4, clamp};

/// Слой облаков под игроком на большой высоте.
#[derive(Debug)]
pub(super) struct AerialClouds {
    mesh: Option<WeatherMesh>,
    uniforms: Uniforms,
    /// плавное появление, от 0 до 1
    fade: f64,
    /// номер кадра из шестнадцати; -1: без дрожания
    jitter: f64,
}

impl AerialClouds {
    pub fn new() -> Self {
        let uniforms = Uniforms::new()
            .with("uN3", None::<TextureKey>)
            .with("uK0", UNSET)
            .with("uK1", UNSET)
            .with("uO", Vec3::ZERO)
            .with("uNs", 14)
            .with("uUn", 0)
            .with("uJt", 0);
        Self { mesh: None, uniforms, fade: 0.0, jitter: 0.0 }
    }

    fn create_mesh(&self, workshop: &mut dyn Workshop, store: &mut Store, scene: NodeKey) -> WeatherMesh {
        let corners = vec![-1f32, 0.0, -1.0, -1.0, 0.0, 1.0, 1.0, 0.0, -1.0, 1.0, 0.0, 1.0];
        let geometry = Geometry::new().with("position", Attribute::vertices(corners, 3)).with_index(vec![0u16, 1, 2, 2, 1, 3]);
        let geometry = store.add_geometry(geometry);
        let material = workshop.create_material(store, AERIAL_CLOUD_VERT, AERIAL_CLOUD_FRAG, self.uniforms.clone(), &as_haze);
        add_hidden(store, scene, Node::mesh(geometry, material), 7.0)
    }

    /// Отдаёт, насколько игрок уже в облаках, от 0 до 1.
    pub fn step(&mut self, workshop: &mut dyn Workshop, store: &mut Store, scene: NodeKey, clouds: &Clouds, frame: &WeatherFrame) -> f64 {
        let proximity = clamp((frame.eye.y - 1430.0) / 350.0, 0.0, 1.0);
        if frame.eye.y > 1150.0 && self.mesh.is_none() {
            self.mesh = Some(self.create_mesh(workshop, store, scene));
        }
        let Some(mesh) = &mut self.mesh else { return proximity };
        let noise = clouds.uniforms.noise.texture();
        mesh.is_on = proximity > 0.004 && workshop.is_ready(store, mesh.material) && noise.is_some();
        if !mesh.is_on {
            return proximity;
        }
        let is_plain = frame.quality == 0;
        let [_, _, coverage, density, layers, ragged, ..] = clouds.shape;
        let coverage = js::min(coverage, 0.6) - if is_plain { 0.03 } else { 0.0 };
        let [drift_x, drift_z] = [0, 1].map(|axis| clouds.offset[axis] - CLOUD_WIND[axis] * frame.now);
        self.fade = js::min(1.0, self.fade + frame.dt * 0.7);
        self.jitter = if is_plain { -1.0 } else { (js::max(self.jitter, 0.0) + 1.0) % 16.0 };
        let uniforms = &self.uniforms;
        uniforms.set("uN3", noise);
        uniforms.set("uK0", Vec4::new(560.0, 1420.0, coverage, density * 2.4));
        uniforms.set("uK1", Vec4::new(layers * 0.3, ragged * if is_plain { 0.6 } else { 1.0 }, 0.0, 0.0));
        uniforms.set("uO", Vec3::new(drift_x, 0.0, drift_z));
        uniforms.set("uNs", [18, 16, 20, 30][usize::from(frame.quality.min(3))]);
        uniforms.set("uUn", proximity * proximity * (3.0 - 2.0 * proximity) * self.fade);
        uniforms.set("uJt", self.jitter);
        proximity
    }

    pub fn show(&self, store: &mut Store, is_allowed: bool) {
        if let Some(mesh) = &self.mesh {
            mesh.show(store, is_allowed);
        }
    }
}
