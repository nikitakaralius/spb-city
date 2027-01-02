use shared::js::{cos, sin};
use shared::math::{Vec3, clamp};
use shared::random::Random;

/// Рана от одной полицейской пули.
pub const WOUND: f64 = 8.0;
pub const CAUSE: &str = "Застрелила полиция";

pub fn hit_chance(level: usize, distance: f64, speed: f64) -> f64 {
    clamp(0.6 + level as f64 * 0.02 - distance * 0.013 - speed * 0.045, 0.05, 0.65)
}

pub fn shot_pause(level: usize, random: &mut dyn Random) -> f64 {
    (1.35 - level as f64 * 0.07) * random.between(0.75, 1.35)
}

/// Точка рядом с целью, куда уходит промах.
pub fn miss_point(at: Vec3, yaw: f64, random: &mut dyn Random) -> Vec3 {
    let side = random.between(0.45, 1.5) * random.side();
    let up = random.between(-0.4, 0.7);
    Vec3::new(at.x + cos(yaw) * side, at.y + up, at.z + sin(yaw) * side)
}
