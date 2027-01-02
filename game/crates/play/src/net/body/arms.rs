use std::f64::consts::PI;

use shared::js::{cos, max, sin};
use shared::math::lerp;
use shared::people::{Grip, GripRoot, Pose};

use super::motion::Body;
use crate::weapon::names::WeaponName;

/// Оружие в руках: рукоять в осях груди, куда смотрит ствол от взгляда, в градусах вправо и вверх.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Held {
    pub at: [f64; 3],
    pub turn: f64,
    pub lift: f64,
}

const DEGREES: f64 = 180.0 / PI;
const TAU: f64 = PI * 2.0;

/// Как держат такое оружие.
pub(super) struct Hold {
    /// Точка у плеча, вокруг которой ходит ствол, и сколько от неё до рукояти.
    shoulder: [f64; 3],
    reach: f64,
    /// Насколько грудь развёрнута вправо, чтобы левая рука достала до цевья.
    pub(super) blade: f64,
    /// Где левая рука, от рукояти вдоль ствола. Пусто: обе руки на рукояти.
    fore: Option<f64>,
    carried: Held,
}

const LONG: Hold = Hold {
    shoulder: [-0.125, 1.425, 0.02],
    reach: 0.25,
    blade: 24.0,
    fore: Some(0.27),
    carried: Held { at: [-0.17, 1.17, 0.2], turn: -60.0, lift: 30.0 },
};
const SHORT: Hold = Hold { reach: 0.27, blade: 16.0, fore: Some(0.2), ..LONG };
const SMALL: Hold = Hold {
    shoulder: [-0.02, 1.45, 0.02],
    reach: 0.47,
    blade: 0.0,
    fore: None,
    carried: Held { at: [-0.05, 1.2, 0.26], turn: -28.0, lift: -38.0 },
};

pub(super) fn hold_of(weapon: WeaponName) -> &'static Hold {
    match weapon {
        WeaponName::Pistol | WeaponName::Beretta => &SMALL,
        WeaponName::Mp9 | WeaponName::Apc9 | WeaponName::Vityaz | WeaponName::Pp2000 => &SHORT,
        _ => &LONG,
    }
}

fn rotate([x, y]: [f64; 2], angle: f64) -> [f64; 2] {
    [x * cos(angle) - y * sin(angle), x * sin(angle) + y * cos(angle)]
}

/// Направление ствола в осях груди. `torso`: наклон вперёд, поворот вправо и крен груди, в градусах.
pub fn towards(turn: f64, lift: f64, [lean, twist, roll]: [f64; 3]) -> [f64; 3] {
    let (a, p) = ((turn - twist) / DEGREES, lift / DEGREES);
    let [y, z] = rotate([sin(p), cos(a) * cos(p)], -lean / DEGREES);
    let [x, y] = rotate([-sin(a) * cos(p), y], -roll / DEGREES);
    [x, y, z]
}

/// Обе руки на оружии.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hands {
    pub held: Held,
    pub left: Grip,
    pub right: Grip,
}

/// `chest`: наклон, поворот и крен груди относительно взгляда, `lift`: куда целится, в градусах.
pub fn hold_weapon(weapon: WeaponName, body: &Body, chest: [f64; 3], lift: f64, kick: f64) -> Hands {
    let &Body { ready, phase, going, time, .. } = body;
    let &Hold { shoulder, reach, fore, carried, .. } = hold_of(weapon);
    let (step, twice) = (sin(phase * TAU) * going, cos(phase * TAU * 2.0) * going);
    let breath = sin(time * 1.7) * (1.0 - going);
    let turn = lerp(carried.turn + step * 7.0, 0.0, ready);
    let up = lerp(carried.lift + twice * 5.0, lift + kick * 7.0, ready);
    let barrel = towards(turn, up, chest);
    let slung = [carried.at[0] + step * 0.035, carried.at[1] + twice * 0.022, carried.at[2]];
    let mut at: [f64; 3] = std::array::from_fn(|i| lerp(slung[i], shoulder[i] + barrel[i] * (reach - kick * 0.05), ready));
    at[1] += breath * 0.004 - twice * 0.006 * ready;
    let along = |distance: f64, down: f64, aside: f64| {
        [at[0] + barrel[0] * distance + aside, at[1] + barrel[1] * distance - down, at[2] + barrel[2] * distance]
    };
    let grip = |hand_point, finger_direction, palm_normal, elbow_direction| Grip {
        hand_point,
        finger_direction,
        palm_normal,
        elbow_direction: Some(elbow_direction),
        root: GripRoot::Chest,
        weight: None,
        intended_arm: None,
    };
    let right = grip(along(-0.02, 0.06, -0.022), [barrel[0] + 0.12, barrel[1] - 0.2, barrel[2]], [1.0, 0.05, 0.05], [-0.75, -1.0, -0.35]);
    let left = match fore {
        Some(fore) => grip(
            along(fore, 0.012, 0.012),
            [barrel[0] * 0.6 - 0.8, barrel[1] * 0.6 + 0.1, barrel[2] * 0.6],
            [-0.3, 1.0, 0.0],
            [0.45, -1.0, -0.1],
        ),
        None => grip(along(0.02, 0.07, 0.03), [barrel[0] - 0.35, barrel[1] - 0.2, barrel[2]], [-1.0, 0.1, 0.15], [0.75, -1.0, -0.3]),
    };
    Hands { held: Held { at, turn, lift: up }, left, right }
}

/// Свободные руки качаются навстречу ногам, на бегу согнуты. Заполняет в позе только руки.
pub fn swing_arms(body: &Body, lean: f64) -> Pose {
    let &Body { phase, going, running, air, time, .. } = body;
    let swing = cos(phase * TAU) * going * lerp(23.0, 46.0, running);
    let breath = sin(time * 1.7) * 1.2 * (1.0 - going);
    let arm = |reach: f64| {
        let ahead = max(0.0, reach) / 46.0;
        let angles =
            [reach + lean * 0.7 + 4.0 + 14.0 * air - 6.0 * running, 7.0 + breath + 5.0 * running + 38.0 * air, -14.0 * running * ahead];
        (Some(angles), Some(14.0 + breath + going * lerp(6.0, 68.0, running) + 30.0 * ahead + 26.0 * air))
    };
    let ((left_arm, left_elbow), (right_arm, right_elbow)) = (arm(-swing), arm(swing));
    Pose { left_arm, left_elbow, right_arm, right_elbow, ..Pose::default() }
}
