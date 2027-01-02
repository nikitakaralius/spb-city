use gpu::scene::{Attribute, Blend, Blending, Geometry};
use gpu::shaders::world::shaders::{BLOOD_POOL_FRAG, BLOOD_POOL_VERT};
use gpu::{BlendFactor, BlendOperation};
use render::materials::MaterialOptions;
use render::scene::Scene;
use shared::js;
use shared::math::Vec2;
use shared::random::Random;

use super::{Instance, InstanceLayer};

/// Полный оборот пятна, как он записан в старой игре: чуть меньше двух пи.
#[expect(clippy::approx_constant, reason = "число старой игры")]
const TURN: f64 = 6.28;
const LIMIT: usize = 240;
const KEEP: f64 = 100.0;
const FADE: f64 = 10.0;
const AFTER_WALLS: f64 = 3.95e6;

/// Новое пятно.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spill {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub size: f64,
    /// За сколько секунд растекается.
    pub grow: f64,
    /// У пятна на стене: куда смотрит стена, x и z.
    pub normal: Option<Vec2>,
    /// Через сколько секунд появится.
    pub delay: f64,
}

#[derive(Clone, Copy, Debug)]
struct Pool {
    spill: Spill,
    seed: f64,
    since: f64,
}

/// Пятна на земле и на стенах.
#[derive(Clone, Debug, Default)]
pub struct Pools(Vec<Pool>);

fn to_instance(Pool { spill, seed, since }: &Pool, i: usize, time: f64) -> Instance {
    let Spill { x, y, z, size, grow, normal, .. } = *spill;
    let age = js::max(0.0, time - since);
    let left = 1.0 - js::min(1.0, age / grow);
    let grown = if age > 0.0 { 1.0 - left * left } else { 0.0 };
    let lift = 0.012 + i as f64 * 0.00006;
    let Vec2 { x: nx, y: nz } = normal.unwrap_or(Vec2::ZERO);
    let alpha = js::min(1.0, (KEEP + FADE - age) / FADE) * 0.99;
    let scale = if normal.is_some() { 1.0 } else { 0.15 + 0.85 * grown };
    let (height, drips) = if normal.is_some() { (0.0, (grown * 100.0).floor()) } else { (lift, 0.0) };
    [[x + nx * lift, y + height, z + nz * lift, if age > 0.0 { size * scale } else { 0.0 }], [*seed, alpha + drips, nx, nz]]
}

impl Pools {
    /// `time`: секунды игры.
    pub fn add(&mut self, spill: Spill, time: f64, random: &mut dyn Random) {
        if self.0.len() == LIMIT {
            self.0.remove(0);
        }
        self.0.push(Pool { spill, since: time + spill.delay, seed: random.unit() * TURN });
    }

    pub fn step(&mut self, time: f64) {
        self.0.retain(|pool| (-5.0..=KEEP + FADE).contains(&(time - pool.since)));
    }

    /// Пятна на земле.
    pub fn floor(&self, time: f64) -> Vec<Instance> {
        self.instances(time, false)
    }

    /// Пятна на стенах. Второе число `iB`: целая часть, насколько стекли потёки, дробная, видимость.
    pub fn walls(&self, time: f64) -> Vec<Instance> {
        self.instances(time, true)
    }

    fn instances(&self, time: f64, is_wall: bool) -> Vec<Instance> {
        self.0
            .iter()
            .filter(|pool| pool.spill.normal.is_some() == is_wall)
            .enumerate()
            .map(|(i, pool)| to_instance(pool, i, time))
            .collect()
    }
}

/// Сетки пятен в сцене.
pub struct PoolLayers {
    pub floor: InstanceLayer,
    pub walls: InstanceLayer,
}

impl PoolLayers {
    pub fn new(scene: &mut Scene) -> Self {
        let base = MaterialOptions { depth_write: false, casts_shadow: false, is_reflected: false, ..MaterialOptions::default() };
        let blend =
            Blend { source: BlendFactor::SrcAlpha, target: BlendFactor::OneMinusSrcAlpha, operation: BlendOperation::Add, alpha: None };
        let mut layer = |options: &MaterialOptions| {
            let corners = vec![-1f32, -1., 1., -1., 1., 1., -1., 1.];
            let geometry = Geometry::new().with("position", Attribute::vertices(corners, 2)).with_index(vec![0u16, 2, 1, 0, 3, 2]);
            InstanceLayer::new(scene, geometry, LIMIT, (BLOOD_POOL_VERT, BLOOD_POOL_FRAG), options)
        };
        let floor = layer(&MaterialOptions { is_transparent: true, render_order: 3.0, ..base.clone() });
        let walls = layer(&MaterialOptions { blending: Blending::Custom(blend), ..base });
        scene.meshes[walls.mesh].sort_rank = AFTER_WALLS;
        Self { floor, walls }
    }

    pub fn show(&self, scene: &mut Scene, pools: &mut Pools, time: f64) {
        pools.step(time);
        self.floor.show(scene, &pools.floor(time));
        self.walls.show(scene, &pools.walls(time));
    }
}
