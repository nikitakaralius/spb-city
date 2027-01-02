use std::f64::consts::PI;

use gpu::scene::{Attribute, Geometry};
use gpu::shaders::battle::zone::shaders::{WALL_FRAG, WALL_VERT};
use render::materials::MaterialOptions;
use render::scene::Scene;
use shared::js::{cos, sin};

use crate::battle::round::Ring;
use crate::shots::InstanceLayer;

const SIDES: u16 = 240;
const BOTTOM: f64 = -12.0;
const TOP: f64 = 130.0;

/// Стена вокруг круга. Сетка собирается, когда круг впервые появился.
#[derive(Default)]
pub struct WallLayer(Option<InstanceLayer>);

/// Кольцо из точек внизу и вверху стены единичного радиуса.
pub fn wall_points() -> Vec<f32> {
    let point = |i: u16| {
        let angle = f64::from(i) / f64::from(SIDES) * 2.0 * PI;
        let (x, z) = (cos(angle), sin(angle));
        [x, BOTTOM, z, x, TOP, z].map(|value| value as f32)
    };
    (0..SIDES).flat_map(point).collect()
}

/// Стёкла стены: по два треугольника на сторону.
pub fn wall_index() -> Vec<u16> {
    let pane = |i: u16| {
        let (low, next) = (i * 2, (i + 1) % SIDES * 2);
        [low, next, next + 1, low, next + 1, low + 1]
    };
    (0..SIDES).flat_map(pane).collect()
}

fn geometry() -> Geometry {
    Geometry::new().with("position", Attribute::vertices(wall_points(), 3)).with_index(wall_index())
}

impl WallLayer {
    pub fn show(&mut self, scene: &mut Scene, circle: Option<&Ring>) {
        if self.0.is_none() && circle.is_none() {
            return;
        }
        let layer = self.0.get_or_insert_with(|| {
            let options = MaterialOptions {
                defines: format!("#define FADE_HEIGHT {}.\n", TOP - 6.0),
                is_transparent: true,
                depth_write: false,
                casts_shadow: false,
                is_reflected: false,
                render_order: 4.0,
                ..MaterialOptions::default()
            };
            InstanceLayer::new(scene, geometry(), 1, (WALL_VERT, WALL_FRAG), &options)
        });
        let instance = circle.map(|Ring { x, y, radius }| [[*x, -y, *radius, 0.0], [0.0; 4]]);
        layer.show(scene, instance.as_slice());
    }
}
