use render::particles::Puff;
use shared::js::{cos, exp, min, sin};
use shared::math::{Inertia, Spring, Vec3, clamp, lerp};
use sound::city::Hit;

use super::{Moment, Player, PlayerEvent};

/// Корпус на пружине: с места подаётся вперёд, в повороте ложится внутрь. Взгляд от этого почти не уходит, чтобы не сбивать прицел.
const TORSO: Spring = Spring { frequency: 10.0, damping: 0.55 };
/// Радианы и метры на каждый м/с² ускорения.
const LEAN_ROLL: f64 = 0.0011;
const LEAN_PITCH: f64 = 0.0003;
const LEAN_DIP: f64 = 0.0011;
const SNOW: [f64; 3] = [0.85, 0.88, 0.94];

/// Пружина толчков: приземление, удар волны, подъём на берег.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Bounce {
    pub offset: f64,
    pub speed: f64,
}

impl Bounce {
    pub fn step(&mut self, dt: f64) {
        self.speed += (-self.offset * 190.0 - self.speed * 17.0) * dt;
        self.offset = clamp(self.offset + self.speed * dt, -0.42, 0.2);
    }

    /// Удар ногами о землю.
    pub fn land(&mut self, player: &mut Player, moment: &mut Moment<'_>, speed: f64) {
        if speed < 2.0 {
            return;
        }
        self.speed -= min(3.2, speed * 0.3);
        let around = moment.around;
        let is_on_ice = around.is_frozen() && player.ground < 0.0;
        let hit = if around.is_winter && !is_on_ice { Hit::Snow } else { Hit::Flap };
        moment.events.push(PlayerEvent::Hit { hit, strength: min(1.0, speed / 11.0) });
        if around.is_winter {
            moment.events.push(PlayerEvent::Puff(Puff {
                count: 10,
                place: Vec3::new(player.x, player.ground + 0.05, -player.y),
                velocity: Vec3::new(0.0, 0.6, 0.0),
                spread: 1.5,
                size: 0.09,
                life: 0.6,
                gravity: 3.0,
                color: SNOW,
                alpha: 0.5,
            }));
        }
        if speed > 9.0 {
            player.shake = 0.25;
        }
    }
}

/// Качание камеры на ходу: шаги, крен, наклон от разгона.
#[derive(Clone, Debug)]
pub(super) struct Sway {
    torso: Inertia,
    roll: f64,
    bob: f64,
}

impl Default for Sway {
    fn default() -> Self {
        Self { torso: Inertia::new(TORSO), roll: 0.0, bob: 0.0 }
    }
}

impl Sway {
    /// Кренит взгляд и отвечает, на сколько поднять камеру. `speed`: с какой скоростью тело сдвинулось на самом деле.
    pub fn step(&mut self, player: &mut Player, bounce: &mut Bounce, velocity: [f64; 2], dt: f64, speed: f64) -> f64 {
        bounce.step(dt);
        let share = min(1.0, speed / 4.2);
        let wave = sin(player.bob_phase);
        let wanted = if player.is_in_air || player.is_swimming { 0.0 } else { share };
        self.bob = lerp(self.bob, wanted, min(1.0, dt * 6.0));
        let aside = velocity[0] * cos(player.yaw) - velocity[1] * sin(player.yaw);
        self.roll = lerp(self.roll, clamp(aside * 0.0026, -0.02, 0.02) + wave * 0.0022 * self.bob, min(1.0, dt * 7.0));
        self.torso.step(dt, Some(velocity), player.yaw);
        player.roll = self.roll - self.torso.aside() * LEAN_ROLL;
        player.pitch_offset = bounce.offset * 0.16 - self.torso.ahead() * LEAN_PITCH;
        bounce.offset - self.torso.ahead().abs() * LEAN_DIP + wave.abs() * (0.034 + 0.012 * min(1.0, speed / 11.0)) * self.bob
    }
}

/// Доля пути к цели за кадр.
pub(super) fn ease(dt: f64, rate: f64) -> f64 {
    1.0 - exp(-dt * rate)
}
