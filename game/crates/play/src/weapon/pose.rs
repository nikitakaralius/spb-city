//! Как оружие лежит в руках прямо сейчас.

use shared::js::{self, clamp, exp};
use shared::math::Vec3;
use shared::motion::{approach, mix};

use super::aim::{AimView, eye_place};
use super::catalog::{REST, Weapon, v};
use super::idle::heaviness;
use super::projection::{Placing, rotate};
use super::recoil::Recoil;
use super::reload::{MagazinePlace, ReloadPose};
use super::trigger::Reloading;
use super::walk::stride;

const RELOAD_LOOK: Vec3 = v(-0.03, 0.03, 0.035);
const SWAY_LIMIT: f64 = 0.03;
const FLASH_GONE: f64 = 0.12;
/// На узком экране телефона оружие дальше от глаз, иначе закрывает улицу.
const NARROW_BACK: f64 = 0.12;

/// Подъём, отдача ствола вверх, качание от поворотов, положение руки. Доли от 0 до 1, углы в радианах.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stance {
    pub raise: f64,
    pub slide: f64,
    pub flash: f64,
    pub flash_turn: f64,
    /// Сколько ещё уводить взгляд вверх.
    pub rise: f64,
    /// Сколько из этого вернуть.
    pub climb: f64,
    pub tilt: Vec3,
    pub lift: Vec3,
    pub hand: Placing,
    pub sway: [f64; 2],
    look: [f64; 2],
    position: [f64; 2],
    pace: f64,
}

/// Откуда смотрит игрок: место и взгляд.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Looker {
    pub x: f64,
    pub y: f64,
    pub yaw: f64,
    pub pitch: f64,
}

/// Что влияет на место оружия в этом кадре.
pub struct Holding<'a> {
    pub view: &'a AimView,
    /// Место от бедра с учётом бега.
    pub carried: Placing,
    pub recoil: &'a Recoil,
    pub aim: f64,
    /// Насколько оружие опущено для бега.
    pub carry: f64,
    /// Ширина экрана от 0 до 1.
    pub breadth: f64,
    /// Фаза шага.
    pub phase: f64,
    pub speed: f64,
    pub dt: f64,
}

/// Поза перезарядки, а без неё обычная.
pub fn pose_of(weapon: &Weapon, reload: Option<&Reloading>) -> ReloadPose {
    reload.map_or_else(
        || ReloadPose {
            gun: Placing::REST,
            hand: Placing::new(weapon.hand, REST),
            magazine: if weapon.pump { MagazinePlace::Gone } else { MagazinePlace::Fitted },
            slide: None,
        },
        Reloading::pose,
    )
}

impl Stance {
    pub fn take_in_hands(&mut self, weapon: Option<&Weapon>) {
        *self = Self {
            raise: 0.0,
            flash: 0.0,
            rise: 0.0,
            climb: 0.0,
            tilt: REST,
            lift: REST,
            hand: Placing::new(weapon.map_or(REST, |weapon| weapon.hand), REST),
            ..*self
        };
    }

    pub fn follow_pose(&mut self, ReloadPose { gun, hand, slide, .. }: &ReloadPose, dt: f64) {
        self.slide = js::max(slide.unwrap_or(0.0), self.slide * exp(-dt * 24.0));
        self.tilt = self.tilt.lerp(gun.turn, approach(dt, 24.0));
        self.lift = self.lift.lerp(gun.shift, approach(dt, 24.0));
        self.hand.shift = self.hand.shift.lerp(hand.shift, approach(dt, 45.0));
        self.hand.turn = self.hand.turn.lerp(hand.turn, approach(dt, 45.0));
        self.flash = if self.flash > FLASH_GONE { self.flash * exp(-dt * 38.0) } else { 0.0 };
        self.raise += (1.0 - self.raise) * approach(dt, 9.0);
    }

    /// Уводит взгляд вверх после выстрелов и возвращает на 60 % назад. Отдаёт новый наклон взгляда.
    pub fn climb_view(&mut self, pitch: f64, dt: f64) -> f64 {
        let rise = self.rise * approach(dt, 45.0);
        let settle = self.climb * approach(dt, 7.0);
        self.rise -= rise;
        self.climb += rise * 0.6 - settle;
        clamp(pitch + rise - settle, -1.5, 1.5)
    }

    /// Качает оружие вслед за поворотом взгляда. Отдаёт скорость игрока, м/с.
    pub fn follow_player(&mut self, Looker { x, y, yaw, pitch }: Looker, dt: f64) -> f64 {
        let look = [yaw, pitch];
        self.sway = std::array::from_fn(|i| {
            clamp(self.sway[i] * exp(-dt * 9.0) + clamp(look[i] - self.look[i], -0.2, 0.2) * 0.12, -SWAY_LIMIT, SWAY_LIMIT)
        });
        let walked = js::min(1.0, js::hypot(&[x - self.position[0], y - self.position[1]]));
        self.look = look;
        self.position = [x, y];
        js::or(walked / dt, 0.0)
    }

    /// Место оружия в осях камеры: от бедра с учётом бега, у глаза при `aim` равном 1.
    pub fn hold(&mut self, holding: &Holding) -> Placing {
        let Holding { view, carried, recoil, aim, carry, breadth, phase, speed, dt } = *holding;
        let loose = 1.0 - aim * 0.8;
        let gait = stride(phase, self.pace * clamp(1.0 - carry, 0.0, 1.0), heaviness(view.time));
        self.pace = self.pace * exp(-dt * 8.0) + js::min(1.0, speed / 3.0) * approach(dt, 8.0);
        let hip = v(carried.shift.x * (0.25 + 0.75 * breadth), carried.shift.y, carried.shift.z - NARROW_BACK * (1.0 - breadth));
        let place = hip.lerp(eye_place(view), aim);
        let shift = v(
            place.x + (gait.shift.x - self.sway[0]) * loose,
            place.y + (gait.shift.y - self.sway[1]) * loose - (1.0 - self.raise) * 0.25,
            place.z + gait.shift.z * loose,
        ) + self.lift;
        let turn =
            v((self.raise - 1.0) * 0.7, self.sway[0] * 1.5 * loose, 0.0) + carried.turn * (1.0 - aim) + gait.turn * (1.0 - aim) + self.tilt;
        kick(Placing { shift, turn }, recoil, view, aim)
    }
}

/// Отдача крутит оружие вокруг кисти, при прицеливании вокруг прицела.
fn kick(held: Placing, recoil: &Recoil, view: &AimView, aim: f64) -> Placing {
    let strength = 1.0 + (view.kick - 1.0) * aim;
    let pivot = Vec3::from(mix(recoil.pivot().to_array(), view.sight.to_array(), aim));
    let turn = recoil.turn() * strength + held.turn;
    let (before, after) = (rotate(pivot, held.turn), rotate(pivot, turn));
    Placing { shift: held.shift + recoil.shift() * strength + before - after, turn }
}

/// Руки заняты рюкзаком: оружие опущено.
pub fn lowered(mut held: Placing, share: f64) -> Placing {
    held.shift.y -= 0.16 * share;
    held.turn.x -= 0.4 * share;
    held
}

/// Углы камеры с отдачей, бегом и наклоном при перезарядке.
pub fn shake_view(angles: Vec3, tilt: Vec3, recoil_turn: Vec3, jolt: Vec3, aim: f64) -> Vec3 {
    let tilted = v(tilt.x * RELOAD_LOOK.x, tilt.y * RELOAD_LOOK.y, tilt.z * RELOAD_LOOK.z);
    angles + jolt + recoil_turn * (1.0 - 0.35 * aim) + tilted
}
