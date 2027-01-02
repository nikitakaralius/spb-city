use super::meshes::{BOLT_SEGMENTS, PrecipitationMeshes};
use gpu::scene::{Store, UniformValue, Uniforms};
use shared::js;
use shared::math::{Vec3, length3};
use shared::random::Random;

/// Шпиль Петропавловского собора в осях сцены: x, z и высота. Молнии его любят.
pub(super) const SPIRE: [f64; 3] = [37.0, -1241.0, 121.0];

/// Отрезки молнии для шейдера.
struct Bolt {
    places: Vec<f32>,
    ends: Vec<f32>,
}

impl Bolt {
    fn add(&mut self, from: Vec3, to: Vec3, width: f64) {
        if self.places.len() >= BOLT_SEGMENTS * 16 {
            return;
        }
        for corner in 0..4 {
            let is_end = corner > 1;
            let point = if is_end { to } else { from };
            let side = f64::from(corner % 2) * 2.0 - 1.0;
            let ahead = if is_end { to + (to - from) } else { to };
            self.places.extend([point.x, point.y, point.z, side].map(|value| value as f32));
            self.ends.extend([ahead.x, ahead.y, ahead.z, width].map(|value| value as f32));
        }
    }

    fn add_path(&mut self, path: &[Vec3], width: impl Fn(usize) -> f64) {
        for (i, pair) in path.windows(2).enumerate() {
            self.add(pair[0], pair[1], width(i + 1));
        }
    }
}

/// Ломает отрезок пополам depth раз, каждую середину уводит вбок.
fn jagged_path(from: Vec3, to: Vec3, depth: u32, spread: f64, random: &mut dyn Random) -> Vec<Vec3> {
    let mut path = vec![from, to];
    for _ in 0..depth {
        let mut refined = vec![path[0]];
        for pair in path.windows(2) {
            let [a, b] = [pair[0], pair[1]];
            let jitter = length3(b.x - a.x, b.y - a.y, b.z - a.z) * spread;
            let mut shake = |from: f64, to: f64, amount: f64| (from + to) / 2.0 + (random.unit() - 0.5) * jitter * amount;
            let x = shake(a.x, b.x, 1.0);
            let y = shake(a.y, b.y, 0.4);
            refined.extend([Vec3::new(x, y, shake(a.z, b.z, 1.0)), b]);
        }
        path = refined;
    }
    path
}

/// Ломаный ствол из облаков в землю и девять ветвей.
pub(super) fn strike(meshes: &PrecipitationMeshes, store: &mut Store, cloud_base: f64, [x, z]: [f64; 2], random: &mut dyn Random) {
    let mut bolt = Bolt { places: Vec::new(), ends: Vec::new() };
    let ground = if x == SPIRE[0] { SPIRE[2] } else { 0.0 };
    let start_x = x + (random.unit() - 0.5) * 700.0;
    let start = Vec3::new(start_x, cloud_base + 120.0, z + (random.unit() - 0.5) * 700.0);
    let trunk = jagged_path(start, Vec3::new(x, ground, z), 6, 0.34, random);
    bolt.add_path(&trunk, |_| 1.0);
    for _ in 0..9 {
        let fork = trunk[js::int32(4.0 + random.unit() * (trunk.len() as f64 * 0.75)) as usize];
        let drop = (fork.y - ground) * (0.25 + 0.45 * random.unit());
        let end_x = fork.x + (random.unit() - 0.5) * drop * 2.2;
        let end = Vec3::new(end_x, fork.y - drop, fork.z + (random.unit() - 0.5) * drop * 2.2);
        let branch = jagged_path(fork, end, 4, 0.42, random);
        bolt.add_path(&branch, |i| 0.42 * (1.0 - i as f64 / branch.len() as f64) + 0.06);
    }
    store[meshes.lightning.geometry].set_draw_range(0, bolt.places.len() / 16 * 6);
    meshes.bolt_places.write(0, &bolt.places);
    meshes.bolt_ends.write(0, &bolt.ends);
}

/// Две вспышки после первой, через 0,11 и 0,27 секунды. None: молния отгорела.
pub(super) fn flash_at(age: f64) -> Option<f64> {
    let later = |delay: f64, strength: f64, fade: f64| if age > delay { strength * js::exp(-(age - delay) * fade) } else { 0.0 };
    (age <= 1.6).then(|| js::exp(-age * 13.0) + later(0.11, 0.75, 16.0) + later(0.27, 0.9, 7.0))
}

/// Подсвечивает солнце, небо и горизонт вспышкой.
pub(super) fn light_by_flash(shared: &Uniforms, flash: f64) {
    if flash < 0.004 {
        return;
    }
    let night = shared.get("uNight").expect("общее значение есть").number();
    let boost = if night > 0.9 { 1.0 } else { 1.7 };
    for (name, color) in [("uSunC", [2.6, 3.1, 4.2]), ("uAmbT", [0.22, 0.27, 0.38]), ("uHor", [0.1, 0.13, 0.19])] {
        shared.get(name).expect("общее значение есть").edit(|value| {
            if let UniformValue::Vec3(value) = value {
                *value += Vec3::from(color.map(|part| part * flash * boost));
            }
        });
    }
}
