use shared::js::{atan2, cos, exp, hypot, max, min, sin};
use shared::math::Vec3;
use shared::random::Random;
use sound::engines::Mix;

use super::{JetPose, JetTown};
use crate::health::PlayerBody;
use crate::weapon::city::Heard;
use crate::weapon::names::{GunStep, WeaponName};
use render::particles::Puff;

/// Что слышно и как трясёт от самолётов вокруг.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Roar {
    pub engine: Option<Mix>,
    /// Тряска камеры.
    pub shake: f64,
}

/// Двигатели и взрывы: звук, частицы и тряска.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Sky {
    shock: f64,
}

impl Sky {
    /// Слышен ближайший. `is_own`: игрок сам за штурвалом.
    pub(super) fn step(&mut self, player: &PlayerBody, planes: &[JetPose], is_own: bool, dt: f64) -> Roar {
        let (mut nearest, mut mix) = (f64::INFINITY, Mix::default());
        for plane in planes {
            let (dx, dy) = (plane.x - player.x, plane.y - player.y);
            let distance = hypot(&[dx, dy, plane.height - player.eye_height]);
            if distance >= nearest {
                continue;
            }
            nearest = distance;
            let approach = -(dx * sin(plane.yaw) + dy * cos(plane.yaw)) / max(1.0, distance);
            mix.pan = (dx * cos(player.yaw) - dy * sin(player.yaw)) / max(1.0, distance);
            mix.tone = (if plane.is_boosted { 755.0 } else { 570.0 }) * (1.0 + approach * 0.32);
        }
        let share = max(0.0, 1.0 - nearest / 600.0);
        mix.level = if is_own { 0.19 } else { 0.62 * (share * share) };
        self.shock *= exp(-dt * 12.0);
        let close = if !is_own && nearest < 65.0 { 0.006 * (1.0 - nearest / 65.0) } else { 0.0 };
        Roar { engine: (mix.level != 0.0).then_some(mix), shake: self.shock + close }
    }

    /// Выстрел пушки и разрыв снаряда.
    pub(super) fn blast(
        &mut self,
        town: &mut dyn JetTown,
        player: &PlayerBody,
        [from, point]: [Vec3; 2],
        has_hit: bool,
        random: &mut dyn Random,
    ) {
        let away = |spot: Vec3| hypot(&[spot.x - player.x, spot.y - player.eye_height, spot.z + player.y]);
        let (distance, gun_distance) = (away(point), away(from));
        let pan = sin(atan2(point.x - player.x, -point.z - player.y) - player.yaw);
        let mut boom = |weapon, loudness, tone, distance: f64| {
            let heard = Heard { loudness, pan, tone: Some(tone), delay: distance / 340.0, ..Heard::new(GunStep::Shot, Some(weapon)) };
            town.gun_sound(heard, random);
        };
        boom(WeaponName::Ak12, 0.48 / (1.0 + gun_distance / 125.0), 2300.0, gun_distance);
        if !has_hit {
            return;
        }
        self.shock = max(self.shock, 0.026 * max(0.0, 1.0 - distance / 48.0));
        boom(WeaponName::Barrett, min(1.0, 1.6 / (1.0 + distance / 65.0)), 950.0, distance);
        let puff = |count, up, rise| Puff {
            count,
            place: point + Vec3::new(0.0, up, 0.0),
            velocity: Vec3::new(0.0, rise, 0.0),
            spread: 5.0,
            size: 2.4,
            life: 0.16,
            gravity: 0.0,
            color: [9.0, 2.0, 0.25],
            alpha: 0.95,
        };
        town.emit(&puff(6, 0.55, 2.0));
        town.emit(&Puff { spread: 13.0, size: 0.14, life: 0.48, gravity: 16.0, color: [6.0, 2.0, 0.18], alpha: 1.0, ..puff(13, 0.3, 5.0) });
        town.emit(&Puff {
            spread: 4.0,
            size: 2.1,
            life: 1.15,
            gravity: -1.0,
            color: [0.24, 0.19, 0.16],
            alpha: 0.66,
            ..puff(10, 0.45, 3.0)
        });
    }
}
