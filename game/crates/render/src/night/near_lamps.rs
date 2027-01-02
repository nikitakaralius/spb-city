use super::lamp_points::NEAR_LAMPS;
use super::light_mesh::{LightScene, buffer_of, glowing, repeated};
use crate::scene::Scene;
use gpu::scene::{Attribute, Geometry, GeometryKey, NodeKey, Store, Uniform, Uniforms};
use gpu::shaders::engine::page::render::night_lights::create_night_lights::shaders::{
    LAMP_BEAM_FRAG, LAMP_BEAM_VERT, LIGHT_DOT_FRAG, STREET_LAMP_VERT,
};
use shared::js;
use shared::math::{Vec2, Vec4};

const BEAMS: usize = 400;
/// Луч под фонарём виден не дальше.
const BEAM_REACH: f64 = 200.;

/// Фонари рядом с игроком точками, у ближайших ещё и луч.
#[derive(Debug)]
pub(super) struct NearLamps {
    points: GeometryKey,
    beams: GeometryKey,
    beam_node: NodeKey,
}

/// Числа для видеокарты.
#[derive(Debug, Default, PartialEq)]
struct Rows {
    places: Vec<f32>,
    looks: Vec<u8>,
    beams: Vec<f32>,
}

impl Rows {
    fn new(lamps: &[f32], eye: Vec2) -> Self {
        let mut rows = Self::default();
        for lamp in lamps.as_chunks::<5>().0.iter().take(NEAR_LAMPS) {
            let [x, y, height, kind, ground] = lamp.map(f64::from);
            rows.places.extend([lamp[0], -lamp[1]]);
            rows.looks.extend([js::to_u8(js::min(255., height * 4.)), js::to_u8(kind), 90, 0]);
            let is_close = (x - eye.x).abs() < BEAM_REACH && (y - eye.y).abs() < BEAM_REACH;
            if is_close && rows.beams.len() < BEAMS * 4 {
                let level = js::min(0.98, js::max(0., ground) / 64.);
                rows.beams.extend([lamp[0], lamp[2], -lamp[1], (kind + level) as f32]);
            }
        }
        rows
    }
}

impl NearLamps {
    pub fn new(scene: &mut Scene, lights: &mut LightScene) -> Self {
        let mut points = Geometry::new()
            .with("aP", Attribute::vertices(vec![0f32; NEAR_LAMPS * 2], 2))
            .with("aL", Attribute::vertices(vec![0u8; NEAR_LAMPS * 4], 4).normalized());
        points.set_draw_range(0, 0);
        let points = scene.store.add_geometry(points);
        let everywhere = Uniforms::new().with("uNr", Vec4::new(0., 0., -2., -1.));
        let material = scene.create_material((STREET_LAMP_VERT, LIGHT_DOT_FRAG), &everywhere, &glowing());
        lights.add_points(scene, points, material, 3.);

        let mut beams = repeated(&[-1., 0., 1., 0., 1., 1., -1., 1.], 2, vec![0, 1, 2, 0, 2, 3])
            .with("aL4", Attribute::instances(vec![0f32; BEAMS * 4], 4));
        beams.instances = Some(0);
        let beams = scene.store.add_geometry(beams);
        let material = scene.create_material((LAMP_BEAM_VERT, LAMP_BEAM_FRAG), &Uniforms::new(), &glowing());
        let beam_node = lights.add_mesh(scene, beams, material, 4.);
        Self { points, beams, beam_node }
    }

    pub fn beams(&self) -> NodeKey {
        self.beam_node
    }

    /// range: с какого расстояния светят далёкие точки.
    pub fn place(&mut self, store: &mut Store, range: &Uniform, lamps: &[f32], eye: Vec2, reach: f64) {
        let rows = Rows::new(lamps, eye);
        buffer_of(store, self.points, "aP").write(0, &rows.places);
        buffer_of(store, self.points, "aL").write(0, &rows.looks);
        buffer_of(store, self.beams, "aL4").write(0, &rows.beams);
        store[self.points].set_draw_range(0, rows.places.len() / 2);
        store[self.beams].instances = Some(rows.beams.len() / 4);
        range.set(Vec4::new(eye.x, -eye.y, reach * 0.8, reach));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_far_lamp_has_no_beam() {
        // Arrange
        let lamps = [10., 20., 8., 1., 32., 250., 20., 70., 0., 0.];

        // Act
        let rows = Rows::new(&lamps, Vec2::ZERO);

        // Assert
        assert_eq!(rows.places, [10., -20., 250., -20.]);
        assert_eq!(rows.looks, [32, 1, 90, 0, 255, 0, 90, 0]);
        assert_eq!(rows.beams, [10., 8., -20., 1.5]);
    }
}
