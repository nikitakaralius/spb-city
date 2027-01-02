use gpu::scene::{Buffer, Uniform};
use render::meshes::MeshKey;
use render::scene::Scene;
use shared::city::TILE_SIZE;
use shared::js;
use shared::math::{length2, length3};

use super::kit::{Shape, TownKit, add_instances, tile_sphere, unreflected};
use crate::props::{InstanceLists, PropModel};

const HALF: f64 = TILE_SIZE / 2.0;

/// Один вид предмета: сетка, до какого расстояния она видна на трёх уровнях качества и последний каскад теней с ней.
#[derive(Clone, Copy, Debug)]
pub(super) struct Level {
    pub shape: Shape,
    pub reach: [f64; 3],
    pub last_shadow_cascade: i32,
}

impl Level {
    pub const fn new(model: PropModel, reach: [f64; 3], last_shadow_cascade: i32) -> Self {
        Self { shape: Shape::Model(model), reach, last_shadow_cascade }
    }
}

/// Как копии разложены сейчас.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Spread {
    Unknown,
    /// Вся плитка одного вида; число видов: плитку не видно совсем.
    Whole {
        level: usize,
        quality: usize,
    },
    Mixed {
        quality: usize,
    },
}

/// Одинаковые предметы плитки: вблизи подробные, вдали простые.
#[derive(Debug)]
pub(super) struct LevelGroup {
    levels: Vec<Level>,
    meshes: Vec<Option<LevelMesh>>,
    lists: InstanceLists,
    origin: Uniform,
    corner: [f64; 2],
    defines: &'static str,
    /// фонари на слабом телефоне видны дальше остального
    is_lamps: bool,
    /// где стоял игрок, когда копии раскладывали
    place: [f64; 3],
    spread: Spread,
}

#[derive(Debug)]
struct LevelMesh {
    key: MeshKey,
    places: Buffer,
    params: Buffer,
}

/// Откуда смотрят на предметы.
#[derive(Clone, Copy, Debug)]
pub(super) struct LevelSight {
    pub x: f64,
    pub y: f64,
    pub eye_height: f64,
    pub quality: usize,
    /// доля обычной дальности
    pub scale: f64,
    pub is_weak: bool,
}

impl LevelGroup {
    pub fn new(levels: Vec<Level>, lists: InstanceLists, origin: &Uniform, corner: [f64; 2]) -> Self {
        Self {
            meshes: levels.iter().map(|_| None).collect(),
            levels,
            lists,
            origin: origin.clone(),
            corner,
            defines: "",
            is_lamps: false,
            place: [1e9, 0.0, 0.0],
            spread: Spread::Unknown,
        }
    }

    pub fn with_defines(mut self, defines: &'static str) -> Self {
        self.defines = defines;
        self
    }

    pub fn of_lamps(mut self) -> Self {
        self.is_lamps = true;
        self
    }

    /// Настройки сменились: разложить заново при первом же взгляде.
    pub fn forget(&mut self) {
        self.spread = Spread::Unknown;
    }

    /// Раскладывает копии по видам. Новые сетки попадают в список плитки `meshes`, лишние из него уходят.
    pub fn update(&mut self, scene: &mut Scene, kit: &mut TownKit, meshes: &mut Vec<MeshKey>, sight: &LevelSight) {
        let quality = sight.quality;
        let scale = sight.scale
            * if !sight.is_weak {
                1.0
            } else if self.is_lamps {
                0.6
            } else {
                0.35
            };
        let altitude = js::max(0.0, sight.eye_height - 14.0);
        let [dx, dy] = [(self.corner[0] + HALF - sight.x).abs(), (self.corner[1] + HALF - sight.y).abs()];
        let nearest = length3(js::max(0.0, dx - HALF), js::max(0.0, dy - HALF), altitude);
        let farthest = length3(dx + HALF, dy + HALF, altitude);
        let count = self.levels.len();
        let level_at = |distance: f64, from: usize| {
            (from..count).find(|&level| distance <= self.levels[level].reach[quality] * scale).unwrap_or(count)
        };
        let first = level_at(nearest, 0);
        if first == level_at(farthest, first) {
            let spread = Spread::Whole { level: first, quality };
            if self.spread != spread {
                self.spread = spread;
                self.show_only(scene, kit, meshes, sight, first);
            }
            return;
        }
        let [x, y, height] = self.place;
        let moved = length3(sight.x - x, sight.y - y, sight.eye_height - height);
        if self.spread == (Spread::Mixed { quality }) && moved < if altitude > 40.0 { 18.0 } else { 5.0 } {
            return;
        }
        self.spread = Spread::Mixed { quality };
        self.place = [sight.x, sight.y, sight.eye_height];
        self.mix(scene, kit, meshes, sight, scale, altitude);
    }

    /// Вся плитка одного вида.
    fn show_only(&mut self, scene: &mut Scene, kit: &mut TownKit, meshes: &mut Vec<MeshKey>, sight: &LevelSight, shown: usize) {
        for level in 0..self.levels.len() {
            if level != shown {
                if let Some(mesh) = self.meshes[level].take() {
                    meshes.retain(|&key| key != mesh.key);
                    scene.drop_mesh(mesh.key);
                }
                continue;
            }
            self.ensure(scene, kit, meshes, sight, level);
            let Some(mesh) = &self.meshes[level] else { continue };
            mesh.fill(scene, &self.lists.places, &self.lists.params);
            scene.meshes[mesh.key].is_on = true;
        }
    }

    /// Каждой копии свой вид по расстоянию.
    fn mix(&mut self, scene: &mut Scene, kit: &mut TownKit, meshes: &mut Vec<MeshKey>, sight: &LevelSight, scale: f64, altitude: f64) {
        let reaches: Vec<f64> = self.levels.iter().map(|level| (level.reach[sight.quality] * scale).powi(2)).collect();
        let (x, z) = (sight.x - self.corner[0], self.corner[1] - sight.y);
        let mut chosen = vec![InstanceLists::default(); reaches.len()];
        let mut order = Vec::new();
        let (places, params) = (self.lists.places.as_chunks::<4>().0, self.lists.params.as_chunks::<4>().0);
        for (place, param) in places.iter().zip(params) {
            let (dx, dz) = (f64::from(place[0]) - x, f64::from(place[2]) - z);
            let squared = dx * dx + dz * dz + altitude * altitude;
            if let Some(level) = reaches.iter().position(|&reach| squared <= reach) {
                if chosen[level].is_empty() {
                    order.push(level);
                }
                chosen[level].places.extend(place);
                chosen[level].params.extend(param);
            }
        }
        order.into_iter().for_each(|level| self.ensure(scene, kit, meshes, sight, level));
        for (level, lists) in chosen.iter().enumerate() {
            if let Some(mesh) = &self.meshes[level] {
                scene.meshes[mesh.key].is_on = !lists.is_empty();
                mesh.fill(scene, &lists.places, &lists.params);
            }
        }
    }

    fn ensure(&mut self, scene: &mut Scene, kit: &mut TownKit, meshes: &mut Vec<MeshKey>, sight: &LevelSight, level: usize) {
        if self.meshes[level].is_some() {
            return;
        }
        let Level { shape, last_shadow_cascade, .. } = self.levels[level];
        let [places, params] = [(); 2].map(|()| Buffer::instances(vec![0f32; self.lists.len() * 4], 4));
        let mut geometry = kit.instanced(shape, places.clone(), params.clone(), 0);
        geometry.sphere = tile_sphere(self.corner, 8.0, 380.0);
        let known = scene.meshes.loose().len();
        let key = add_instances(scene, geometry, &self.origin, &unreflected(self.defines));
        meshes.extend(scene.meshes.claim_since(known));
        let mesh = &mut scene.meshes[key];
        mesh.has_levels = true;
        mesh.last_shadow_cascade = Some(last_shadow_cascade);
        mesh.distance = js::max(0.0, length2(self.corner[0] + HALF - sight.x, self.corner[1] + HALF - sight.y) - HALF);
        self.meshes[level] = Some(LevelMesh { key, places, params });
    }
}

impl LevelMesh {
    fn fill(&self, scene: &mut Scene, places: &[f32], params: &[f32]) {
        if let Some(geometry) = scene.store[scene.meshes[self.key].node].geometry() {
            scene.store[geometry].instances = Some(places.len() / 4);
        }
        if !places.is_empty() {
            self.places.write(0, places);
            self.params.write(0, params);
        }
    }
}
