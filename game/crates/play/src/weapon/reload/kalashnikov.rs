use super::curve::{Key, key};
use super::{FLUNG, GunStep, MagazinePlace, MagazineTrack, Nudge, Placing, Plan, ReloadStep, Vec3, ZERO, clamp, look, place, ramp, v};

const POUCH: Placing = place(v(-0.1, -0.5, 0.15), v(0.4, 0.0, 0.3));
/// Магазин заводят передним зацепом, низом вперёд, и рывком на себя ставят на защёлку.
const TILTED: f64 = 0.5;
const GRASPED: f64 = 0.3;
const FREED_DRY: f64 = 0.44;
const FREED_TACTICAL: f64 = 0.66;
const TAKEN: f64 = 0.8;
const HOOKED: f64 = 1.24;
const SEATED: f64 = 1.36;
/// Затвор взводят: рука взялась, отвела, отпустила, затвор закрылся.
const GRASP: f64 = 1.98;
const PULLED: f64 = 2.12;
const LET: f64 = 2.15;
const CLOSED: f64 = 2.19;
const TRAVEL: f64 = 0.075;
/// Чтобы взвести затвор, оружие заваливают налево, а рука тянется к рукоятке под цевьём.
const RACKING: Placing = place(v(-0.02, 0.078, -0.07), v(0.1, 0.08, 0.6));
const GRIP_TURN: Vec3 = v(0.0, 0.0, 0.55);
const NO_TURN: Vec3 = Vec3::ZERO;

const ROCK: Nudge = Nudge { lift: 0.014, back: 0.012, pitch: 0.06, roll: 0.05, view: look(0.0055, 0.0, 0.005), ..Nudge::NONE };
const UNHOOK: Nudge = Nudge { lift: -0.005, pitch: -0.025, roll: -0.03, view: look(0.0, 0.0, -0.002), ..Nudge::NONE };
const PULL: Nudge = Nudge { back: 0.014, yaw: -0.02, roll: -0.04, view: look(0.0, -0.002, 0.0), ..Nudge::NONE };
const SLAM: Nudge = Nudge { back: -0.022, lift: 0.005, pitch: -0.035, roll: 0.06, view: look(-0.004, 0.0, 0.005), ..Nudge::NONE };

fn gun_keys(dry: bool, end: f64) -> Vec<Key> {
    let mut keys = vec![
        (0.0, ZERO),
        key(0.26, v(0.0, 0.055, -0.06), v(0.14, 0.2, -0.3)),
        key(0.5, v(0.012, 0.09, -0.1), v(0.24, 0.34, -0.5)),
        key(HOOKED, v(0.01, 0.088, -0.1), v(0.24, 0.36, -0.44)),
        key(SEATED + 0.06, v(0.012, 0.094, -0.09), v(0.2, 0.32, -0.36)),
    ];
    if dry {
        keys.extend([(GRASP - 0.08, RACKING), (CLOSED + 0.04, RACKING), key(CLOSED + 0.3, v(0.0, 0.008, 0.004), v(-0.03, -0.01, 0.06))]);
    } else {
        keys.push(key(SEATED + 0.32, v(0.0, 0.004, 0.008), v(-0.035, -0.02, 0.06)));
    }
    keys.push((end, ZERO));
    keys
}

fn hand_keys(grab: Vec3, handle: Vec3, dry: bool, end: f64) -> Vec<Key> {
    let pulled = handle + v(0.0, 0.0, TRAVEL);
    let mut keys = vec![
        (0.0, ZERO),
        key(0.14, grab + v(-0.03, -0.03, -0.02), v(0.1, 0.0, 0.1)),
        key(GRASPED, grab, NO_TURN),
        key(0.42, grab + v(0.0, -0.012, -0.012), v(TILTED * 0.8, 0.0, 0.0)),
        (0.7, POUCH),
        (0.86, POUCH),
        key(1.1, grab + v(-0.03, -0.12, -0.02), v(TILTED, 0.0, 0.14)),
        key(HOOKED, grab + v(0.0, -0.02, -0.014), v(TILTED, 0.0, 0.0)),
        key(SEATED, grab, NO_TURN),
        key(SEATED + 0.1, grab, NO_TURN),
    ];
    if dry {
        keys.extend([
            key(GRASP - 0.2, handle + v(-0.03, -0.1, 0.06), v(0.0, 0.0, 0.3)),
            key(GRASP, handle, GRIP_TURN),
            key(PULLED, pulled, GRIP_TURN),
            key(LET, pulled + v(0.0, -0.004, 0.012), GRIP_TURN),
            key(CLOSED + 0.16, handle + v(-0.03, -0.08, 0.06), v(0.0, 0.0, 0.25)),
        ]);
    } else {
        keys.push(key(SEATED + 0.26, v(-0.03, -0.05, 0.05), v(0.0, 0.0, 0.12)));
    }
    keys.push((end - 0.08, ZERO));
    keys
}

pub fn magazine_at(freed: f64, now: f64) -> MagazinePlace {
    if !(GRASPED..SEATED).contains(&now) {
        MagazinePlace::Fitted
    } else if (freed..TAKEN).contains(&now) {
        MagazinePlace::Gone
    } else {
        MagazinePlace::Held
    }
}

/// Затвор идёт назад за рукой, вперёд его бросает пружина.
pub fn slide_at(now: f64) -> f64 {
    ramp(now, GRASP, PULLED) * (1.0 - clamp((now - LET) / (CLOSED - LET), 0.0, 1.0))
}

fn steps(dry: bool) -> Vec<ReloadStep> {
    let rest = ReloadStep::default();
    let mut steps = vec![ReloadStep { at: 0.36, sound: Some(GunStep::MagazineOut), nudge: Some(UNHOOK), ..rest }];
    if dry {
        steps.push(ReloadStep { at: FREED_DRY, drop: Some(FLUNG), ..rest });
    }
    steps.extend([
        ReloadStep { at: SEATED - 0.05, sound: Some(GunStep::MagazineIn), ..rest },
        ReloadStep { at: SEATED, nudge: Some(ROCK), load: true, ..rest },
    ]);
    if dry {
        steps.extend([
            ReloadStep { at: GRASP + 0.02, sound: Some(GunStep::Bolt), nudge: Some(PULL), ..rest },
            ReloadStep { at: CLOSED, nudge: Some(SLAM), ..rest },
        ]);
    }
    steps
}

pub fn plan(dry: bool, grab: Vec3, handle: Vec3) -> Plan {
    let duration = if dry { 2.75 } else { 2.0 };
    let magazine = MagazineTrack::Rocked { freed: if dry { FREED_DRY } else { FREED_TACTICAL } };
    let plan = Plan::new(duration, steps(dry), &gun_keys(dry, duration), &hand_keys(grab, handle, dry, duration), magazine);
    Plan { racks: dry, ..plan }
}
