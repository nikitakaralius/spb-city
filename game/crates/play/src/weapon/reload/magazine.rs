use super::curve::{Key, key};
use super::{FLUNG, FREE_FALL, GunStep, MagazineTrack, Nudge, Placing, Plan, RELEASE, ReloadStep, SEAT, Vec3, ZERO, look, place, v};

const POUCH: Placing = place(v(-0.1, -0.5, 0.15), v(0.4, 0.0, 0.3));
const TAP: Nudge = Nudge { lift: 0.007, pitch: 0.022, roll: 0.02, view: look(0.002, 0.0, 0.0), ..Nudge::NONE };
const SLAP: Nudge = Nudge { side: 0.008, back: 0.01, yaw: 0.03, roll: 0.06, view: look(0.0, 0.002, 0.004), ..Nudge::NONE };
const NO_TURN: Vec3 = Vec3::ZERO;

/// Левая рука хлопает по затвору, который стоит в `bolt`.
type Slap = Option<Vec3>;

fn gun_keys(dry: bool, slap: Slap, end: f64) -> Vec<Key> {
    let mut keys = vec![(0.0, ZERO), key(0.2, v(0.0, 0.05, -0.05), v(0.16, 0.14, -0.2))];
    if dry {
        keys.extend([
            key(0.38, v(0.02, 0.075, -0.09), v(0.22, 0.26, 0.02)),
            key(0.52, v(-0.01, 0.1, -0.1), v(0.3, 0.34, -0.72)),
            key(0.74, v(0.01, 0.1, -0.1), v(0.26, 0.38, -0.46)),
        ]);
    } else {
        keys.push(key(0.42, v(0.01, 0.1, -0.1), v(0.27, 0.36, -0.48)));
    }
    keys.extend([key(1.1, v(0.01, 0.088, -0.1), v(0.23, 0.36, -0.4)), key(1.42, v(0.012, 0.096, -0.09), v(0.2, 0.34, -0.33))]);
    if slap.is_some() {
        keys.extend([
            key(1.8, v(0.02, 0.07, -0.09), v(0.1, 0.36, 0.12)),
            key(2.0, v(0.018, 0.064, -0.08), v(0.08, 0.33, 0.1)),
            key(2.2, v(0.0, 0.004, 0.006), v(-0.03, -0.02, 0.05)),
        ]);
    } else {
        keys.push(key(1.72, v(0.0, 0.004, 0.008), v(-0.035, -0.02, 0.06)));
    }
    keys.push((end, ZERO));
    keys
}

fn hand_keys(grab: Vec3, slap: Slap, end: f64) -> Vec<Key> {
    let mut keys = vec![
        (0.0, ZERO),
        key(0.1, v(-0.012, -0.02, 0.01), v(0.0, 0.0, 0.1)),
        (0.4, POUCH),
        (0.74, POUCH),
        key(1.02, grab + v(-0.031, -0.13, 0.02), v(0.4, 0.0, 0.16)),
        key(1.13, grab + v(-0.002, -0.045, 0.003), v(0.08, 0.0, 0.02)),
        key(1.2, grab, NO_TURN),
        key(1.27, grab, NO_TURN),
        key(1.36, grab + v(-0.004, -0.05, 0.0), v(0.06, 0.0, 0.0)),
        key(1.42, grab, NO_TURN),
        key(1.47, grab, NO_TURN),
    ];
    if let Some(bolt) = slap {
        keys.extend([
            key(1.72, bolt + v(-0.047, -0.04, 0.005), v(0.0, -0.2, 0.35)),
            key(1.88, bolt, v(0.0, 0.0, 0.1)),
            key(1.95, bolt, v(0.0, 0.0, 0.1)),
            key(2.12, v(-0.045, -0.03, 0.06), v(0.0, 0.0, 0.14)),
        ]);
    } else {
        keys.push(key(1.65, v(-0.03, -0.05, 0.06), v(0.0, 0.0, 0.12)));
    }
    keys.push((end - 0.08, ZERO));
    keys
}

fn steps(dry: bool, slaps: bool) -> Vec<ReloadStep> {
    let mut steps = vec![
        ReloadStep {
            at: 0.46,
            sound: Some(GunStep::MagazineOut),
            nudge: Some(RELEASE),
            drop: Some(if dry { FLUNG } else { FREE_FALL }),
            ..ReloadStep::default()
        },
        ReloadStep { at: 1.18, sound: Some(GunStep::MagazineIn), nudge: Some(SEAT), ..ReloadStep::default() },
        ReloadStep { at: 1.4, nudge: Some(TAP), load: true, ..ReloadStep::default() },
    ];
    if slaps {
        steps.push(ReloadStep { at: 1.88, sound: Some(GunStep::Bolt), nudge: Some(SLAP), unlock: true, ..ReloadStep::default() });
    } else if dry {
        steps.push(ReloadStep { at: 1.7, sound: Some(GunStep::Pump), pump: true, ..ReloadStep::default() });
    }
    steps
}

pub fn plan(dry: bool, grab: Vec3, bolt: Option<Vec3>, by_hand: bool) -> Plan {
    let slap = bolt.filter(|_| dry && !by_hand);
    let settled = if slap.is_some() { 2.4 } else { 1.95 };
    let duration = if dry && by_hand { 2.6 } else { settled };
    let magazine = MagazineTrack::Swapped { removed: 0.46, taken: 0.6, fitted: 1.24 };
    Plan::new(duration, steps(dry, slap.is_some()), &gun_keys(dry, slap, settled), &hand_keys(grab, slap, settled), magazine)
}
