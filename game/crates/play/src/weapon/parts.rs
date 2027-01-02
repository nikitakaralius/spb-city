//! Где в этом кадре каждая деталь оружия.

use indexmap::IndexMap;
use shared::js::{self, clamp};
use shared::math::Vec3;
use shared::motion::{mix, smooth};

use super::catalog::{REST, Weapon, v};
use super::names::{Part, WeaponName};
use super::pose::Stance;
use super::projection::Placing;
use super::reload::{Fling, MagazinePlace};
use super::trigger::Trigger;

/// Сдвиг детали, поворот и точка, вокруг которой она вертится.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PartPlace {
    pub shift: Vec3,
    pub turn: Vec3,
    pub pivot: Vec3,
}

/// Детали по именам. `None`: деталь не видна.
pub type Places = IndexMap<Part, Option<PartPlace>>;

/// Старый магазин летит на землю.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FallenMagazine {
    pub name: WeaponName,
    pub part: Part,
    pub fling: Fling,
    pub held: Placing,
    pub age: f64,
}

pub const FALL_TIME: f64 = 0.8;
const HAND_BELOW_VIEW: f64 = -0.45;
const PULLED: f64 = 0.35;
const PUSHED: f64 = 0.5;

fn ramp(value: f64, from: f64, to: f64) -> f64 {
    smooth(clamp((value - from) / (to - from), 0.0, 1.0))
}

fn pump_shift(part: f64) -> f64 {
    if part < PUSHED { ramp(part, 0.0, PULLED) } else { 1.0 - ramp(part, PUSHED, 1.0) }
}

/// Правая рука берёт рукоять затвора, поднимает, тянет, толкает и опускает.
fn place_bolt(weapon: &Weapon, trigger: &Trigger) -> Option<[(Part, Option<PartPlace>); 2]> {
    let (bolt, cycle) = weapon.bolt.zip(weapon.cycle)?;
    let part = js::min(1.0, trigger.pumped / cycle.time);
    let reach = ramp(part, 0.0, 0.2) - ramp(part, 0.76, 1.0);
    let turn = ramp(part, 0.2, 0.3) - ramp(part, 0.64, 0.74);
    let pull = ramp(part, 0.3, 0.44) - ramp(part, 0.5, 0.64);
    let back = v(0.0, 0.0, pull * weapon.slide_travel);
    let right = blend(REST, bolt.reach, reach) + (back + v(0.0, turn * 0.03, 0.0));
    Some([
        (Part::Slide, Some(PartPlace { shift: back, turn: v(0.0, 0.0, turn * bolt.turn), pivot: bolt.axis })),
        (Part::Right, Some(PartPlace { shift: right, ..PartPlace::default() })),
    ])
}

fn blend(from: Vec3, to: Vec3, share: f64) -> Vec3 {
    Vec3::from(mix(from.to_array(), to.to_array(), share))
}

fn slide_shift(weapon: &Weapon, trigger: &Trigger, stance: &Stance) -> f64 {
    match weapon.cycle.filter(|_| weapon.pump) {
        Some(cycle) => pump_shift(js::min(1.0, trigger.pumped / cycle.time)),
        None if trigger.locked => 1.0,
        None => stance.slide,
    }
}

fn magazine_grip(weapon: &Weapon) -> Vec3 {
    weapon.grip + weapon.grab
}

fn place_magazine(place: MagazinePlace, weapon: &Weapon, hand: &Placing) -> Option<PartPlace> {
    match place {
        MagazinePlace::Gone => None,
        MagazinePlace::Fitted => Some(PartPlace::default()),
        MagazinePlace::Held => Some(PartPlace { shift: hand.shift - weapon.grab, turn: hand.turn, pivot: magazine_grip(weapon) }),
    }
}

/// Детали оружия и левая рука.
pub fn place_parts(weapon: &Weapon, trigger: &Trigger, stance: &Stance, magazine: MagazinePlace) -> (Places, Option<PartPlace>) {
    let slide = v(0.0, 0.0, slide_shift(weapon, trigger, stance) * weapon.slide_travel);
    let hand = stance.hand;
    let on_pump = weapon.pump && magazine == MagazinePlace::Gone && js::hypot(&hand.shift.to_array()) < 0.02;
    let mut gun = Places::from([
        (Part::Frame, Some(PartPlace::default())),
        (Part::Slide, Some(PartPlace { shift: slide, ..PartPlace::default() })),
        (Part::Magazine, place_magazine(magazine, weapon, &hand)),
    ]);
    gun.extend(place_bolt(weapon, trigger).into_iter().flatten());
    let grasp = PartPlace { shift: if on_pump { hand.shift + slide } else { hand.shift }, turn: hand.turn, pivot: weapon.grip };
    (gun, (hand.shift.y >= HAND_BELOW_VIEW).then_some(grasp))
}

/// Рука отпустила оружие и машет сама по себе, `share` от 0 до 1. Отдаёт её место и сдвиг детали.
pub fn place_free_hand(weapon: &Weapon, held: &Placing, hand: &Placing, free: &Placing, share: f64) -> (Placing, PartPlace) {
    let placed = Placing {
        shift: blend(held.point(weapon.grip + hand.shift), free.shift, share),
        turn: blend(held.turn + hand.turn, free.turn, share),
    };
    (placed, PartPlace { shift: weapon.grip.map(|value| -value), ..PartPlace::default() })
}

pub fn place_fallen_magazine(weapon: &Weapon, FallenMagazine { fling, held, age, .. }: &FallenMagazine) -> (Placing, PartPlace) {
    let fallen = v(
        held.shift.x + fling.velocity.x * age,
        held.shift.y + fling.velocity.y * age - 4.9 * age * age,
        held.shift.z + fling.velocity.z * age,
    );
    (Placing { shift: fallen, turn: held.turn }, PartPlace { shift: REST, turn: fling.spin * *age, pivot: magazine_grip(weapon) })
}
