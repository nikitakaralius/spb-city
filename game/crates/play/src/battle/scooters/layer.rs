use std::f64::consts::PI;

use gpu::scene::Side;
use gpu::scene::{Attribute, Geometry};
use gpu::shaders::battle::scooters::shaders::{SCOOTER_FRAG, SCOOTER_VERT};
use render::materials::MaterialOptions;
use render::scene::Scene;
use shared::js::{atan2, hypot};
use shared::math::Vec3;

use super::ShownScooter;
use crate::shots::{Instance, InstanceLayer};
use crate::weapon::models::{Bar, Mesh, MeshBuilder};
use crate::weapon::on_ground::{GlowLayer, glow};

const BLACK: [f64; 3] = [0.018, 0.021, 0.026];
const TYRE: [f64; 3] = [0.006, 0.006, 0.008];
const LAMP: [f64; 3] = [2.2, 2.1, 1.8];
const TAIL: [f64; 3] = [1.6, 0.05, 0.03];
/// Вместо этого цвета шейдер красит самокат в свой.
const PAINT: [f64; 3] = [-1.0, -1.0, -1.0];
const CYAN: [f64; 3] = [0.12, 0.8, 0.95];
const COLORS: u8 = 3;
const LIMIT: usize = 80;
/// Высота и вынос стойки руля: снизу и сверху.
const STEM: [[f64; 2]; 2] = [[0.24, -0.47], [1.08, -0.36]];

/// Самокат проката с городских улиц, смотрит в сторону -z.
pub fn scooter_mesh() -> Mesh {
    const ACROSS: f64 = PI / 2.0;
    let bar = |at: [f64; 3], size: [f64; 3], color| Bar::new(Vec3::from(at), Vec3::from(size), color);
    let [low, high] = STEM;
    let (rise, back) = (high[0] - low[0], high[1] - low[1]);
    let stem_at = [0.0, (low[0] + high[0]) / 2.0, (low[1] + high[1]) / 2.0];
    let bars = [
        bar([0.0, 0.125, 0.05], [0.17, 0.05, 0.86], PAINT),
        bar([0.0, 0.155, 0.05], [0.14, 0.012, 0.7], BLACK).bevel(0.1),
        bar([0.0, 0.1, -0.5], [0.2, 0.2, 0.06], TYRE).bevel(0.29).yaw(ACROSS),
        bar([0.0, 0.1, 0.5], [0.2, 0.2, 0.06], TYRE).bevel(0.29).yaw(ACROSS),
        bar([0.0, 0.2, -0.425], [0.06, 0.05, 0.15], PAINT).pitch(0.8),
        bar(stem_at, [0.055, 0.055, hypot(&[rise, back])], PAINT).pitch(-atan2(rise, back)),
        bar([0.0, 1.08, -0.36], [0.04, 0.04, 0.5], BLACK).bevel(0.3).yaw(ACROSS),
        bar([0.0, 1.09, -0.37], [0.1, 0.06, 0.1], BLACK),
        bar([0.0, 1.0, -0.405], [0.05, 0.05, 0.03], LAMP),
        bar([0.0, 0.22, 0.5], [0.09, 0.02, 0.24], PAINT).pitch(-0.2),
        bar([0.0, 0.2, 0.615], [0.06, 0.03, 0.02], TAIL),
    ];
    let mut builder = MeshBuilder::default();
    bars.into_iter().for_each(|bar| builder.bar(bar));
    builder.mesh
}

fn geometry() -> Geometry {
    let mesh = scooter_mesh();
    let column = |from: usize| mesh.iter().flat_map(|vertex| vertex[from..from + 3].iter().map(|&value| value as f32)).collect();
    let [position, normal, color]: [Vec<f32>; 3] = [0, 3, 6].map(column);
    Geometry::new()
        .with("position", Attribute::vertices(position, 3))
        .with("normal", Attribute::vertices(normal, 3))
        .with("color", Attribute::vertices(color, 3))
}

/// Рисует все самокаты одной сеткой и свечение у тех, на которые можно встать.
#[derive(Default)]
pub struct ScooterLayers {
    scooters: Option<InstanceLayer>,
    glow: GlowLayer,
}

impl ScooterLayers {
    pub fn show(&mut self, scene: &mut Scene, scooters: &[ShownScooter], lit: &[[f64; 3]]) {
        if self.scooters.is_some() || !scooters.is_empty() {
            let layer = self.scooters.get_or_insert_with(|| {
                let options =
                    MaterialOptions { side: Side::Double, casts_shadow: false, is_reflected: false, ..MaterialOptions::default() };
                InstanceLayer::new(scene, geometry(), LIMIT, (SCOOTER_VERT, SCOOTER_FRAG), &options)
            });
            let instance = |one: &ShownScooter| -> Instance {
                let [x, y, height] = one.place;
                [[x, height, -y, one.yaw], [one.lean, f64::from(one.number % COLORS), one.tall, one.ahead]]
            };
            layer.show(scene, &scooters.iter().map(instance).collect::<Vec<_>>());
        }
        let spots: Vec<Instance> = lit.iter().map(|&[x, y, height]| glow([x, y], height, CYAN)).collect();
        self.glow.show(scene, LIMIT, &spots);
    }
}
