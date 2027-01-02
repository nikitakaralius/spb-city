//! Чужой выстрел: след пули, вспышка у ствола и звук с той стороны, откуда стреляли.

use render::particles::Puff;
use shared::js;
use shared::math::{Vec3, clamp};
use shared::random::Random;

use super::city::{City, Heard};
use super::names::{GunStep, WeaponName};
use super::quads::Tracer;

const HEARD: f64 = 2.5;
const FADES: f64 = 350.0;
const SILENT: f64 = 700.0;
const SOUND_SPEED: f64 = 340.0;
/// Выстрел с глушителем слышно так, будто стреляли во столько раз дальше.
const MUFFLED: f64 = 5.0;
const INAUDIBLE: f64 = 0.001;

#[derive(Clone, Debug, PartialEq)]
pub struct FarShot {
    pub name: WeaponName,
    /// Где стоит стрелок, в осях города.
    pub shooter: [f64; 2],
    /// Сколько до него метров.
    pub distance: f64,
    /// Ствол и куда прилетели пули, в осях сцены.
    pub from: Vec3,
    pub ends: Vec<Vec3>,
    pub is_quiet: bool,
}

/// Кто слышит выстрел.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Listener {
    pub x: f64,
    pub y: f64,
    pub eye_height: f64,
    pub yaw: f64,
}

/// Прошла ли пуля мимо уха: 1 вплотную, 0 дальше двух с половиной метров или если она до игрока не долетела.
pub fn closeness_of(from: Vec3, to: Vec3, ear: Vec3) -> f64 {
    let way = to - from;
    let share = way.dot(ear - from) / way.dot(way);
    if !(share > 0.05 && share < 1.0) {
        return 0.0;
    }
    let gap = js::hypot(&(from + way * share - ear).to_array());
    js::max(0.0, 1.0 - gap / HEARD)
}

/// Далёкий выстрел ещё слышно, но за полкилометра он затихает.
pub fn loudness_at(distance: f64) -> f64 {
    let near = distance / 14.0;
    js::max(0.08 * clamp((SILENT - distance) / (SILENT - FADES), 0.0, 1.0), 1.0 / (1.0 + near * near))
}

/// Верхняя частота выстрела в герцах: резкий треск гаснет в воздухе первым, издалека доходит глухой хлопок.
pub fn tone_at(distance: f64) -> f64 {
    20000.0 / (1.0 + distance / 12.0)
}

pub fn direction_to(from: Vec3, to: Vec3) -> Vec3 {
    let way = to - from;
    let length = js::hypot(&way.to_array());
    way.map(|value| value / length)
}

/// С какой стороны стрелок: от -1 слева до 1 справа.
fn side_of(listener: &Listener, [x, y]: [f64; 2]) -> f64 {
    clamp(js::sin(js::atan2(x - listener.x, y - listener.y) - listener.yaw), -0.8, 0.8)
}

fn flash(city: &mut dyn City, from: Vec3, dir: Vec3) {
    let light = Puff {
        count: 3,
        place: from,
        velocity: Vec3::ZERO,
        spread: 0.3,
        size: 0.13,
        life: 0.06,
        gravity: 0.0,
        color: [6.0, 4.0, 1.8],
        alpha: 0.9,
    };
    city.emit(&light);
    city.emit(&Puff { count: 5, velocity: dir * 3.0, spread: 1.2, size: 0.03, life: 0.12, color: [6.0, 3.4, 1.0], alpha: 1.0, ..light });
}

/// Показывает чужой выстрел. Отданные следы надо добавить к своим: `Gun::add_tracers`.
pub fn show_far_shot(city: &mut dyn City, shot: &FarShot, listener: &Listener, random: &mut dyn Random) -> Vec<Tracer> {
    let FarShot { name, shooter, distance, from, ref ends, is_quiet } = *shot;
    if let Some(&end) = ends.first().filter(|_| !is_quiet) {
        flash(city, from, direction_to(from, end));
    }
    let loudness = loudness_at(if is_quiet { distance * MUFFLED } else { distance });
    let pan = side_of(listener, shooter);
    if loudness > INAUDIBLE {
        let step = if is_quiet { GunStep::Quiet } else { GunStep::Shot };
        let heard = Heard { loudness, pan, tone: Some(tone_at(distance)), delay: distance / SOUND_SPEED, ..Heard::new(step, Some(name)) };
        city.gun_sound(heard, random);
    }
    let ear = Vec3::new(listener.x, listener.eye_height, -listener.y);
    let closeness = ends.iter().map(|&to| closeness_of(from, to, ear)).fold(f64::NEG_INFINITY, js::max);
    if closeness > 0.0 {
        city.whizz(closeness, pan);
    }
    ends.iter().map(|&to| Tracer { from, to, age: 0.0 }).collect()
}
