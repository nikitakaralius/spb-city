use super::curve::{Key, key};
use super::{FLUNG, FREE_FALL, GunStep, MagazineTrack, Nudge, Placing, Plan, RELEASE, ReloadStep, SEAT, ZERO, look, place, v};

const POUCH: Placing = place(v(-0.08, -0.5, 0.1), v(0.4, 0.0, 0.3));
const SLIDE_RELEASE: Nudge = Nudge { back: -0.012, pitch: -0.07, roll: 0.03, view: look(-0.002, 0.0, 0.0), ..Nudge::NONE };

fn gun_keys(dry: bool, end: f64) -> Vec<Key> {
    let mut keys = vec![(0.0, ZERO)];
    if dry {
        keys.extend([
            key(0.16, v(-0.01, 0.06, -0.06), v(0.24, 0.2, 0.14)),
            key(0.31, v(-0.02, 0.1, -0.1), v(0.3, 0.5, -0.6)),
            key(0.5, v(-0.01, 0.1, -0.1), v(0.24, 0.56, -0.28)),
        ]);
    } else {
        keys.push(key(0.24, v(-0.01, 0.1, -0.1), v(0.26, 0.54, -0.3)));
    }
    keys.extend([key(0.8, v(-0.01, 0.09, -0.1), v(0.22, 0.55, -0.24)), key(0.98, v(-0.01, 0.095, -0.09), v(0.18, 0.5, -0.18))]);
    if dry {
        keys.extend([
            key(1.22, v(-0.01, 0.06, -0.07), v(0.1, 0.3, 0.06)),
            key(1.34, v(-0.008, 0.05, -0.06), v(0.08, 0.25, 0.05)),
            key(1.52, v(0.0, 0.003, 0.004), v(-0.04, -0.01, 0.02)),
        ]);
    } else {
        keys.push(key(1.17, v(0.0, 0.003, 0.004), v(-0.04, -0.01, 0.02)));
    }
    keys.push((end, ZERO));
    keys
}

const fn hand_keys(end: f64) -> [Key; 8] {
    [
        (0.0, POUCH),
        (0.5, POUCH),
        key(0.74, v(-0.03, -0.17, 0.03), v(0.4, 0.0, 0.18)),
        key(0.83, v(-0.004, -0.075, 0.008), v(0.08, 0.0, 0.03)),
        (0.89, ZERO),
        (1.0, ZERO),
        (1.25, POUCH),
        (end, POUCH),
    ]
}

fn steps(dry: bool) -> Vec<ReloadStep> {
    let mut steps = vec![
        ReloadStep {
            at: 0.27,
            sound: Some(GunStep::MagazineOut),
            nudge: Some(RELEASE),
            drop: Some(if dry { FLUNG } else { FREE_FALL }),
            ..ReloadStep::default()
        },
        ReloadStep {
            at: 0.87,
            sound: Some(GunStep::MagazineIn),
            nudge: Some(Nudge { pitch: 0.09, ..SEAT }),
            load: true,
            ..ReloadStep::default()
        },
    ];
    if dry {
        steps.push(ReloadStep { at: 1.28, sound: Some(GunStep::Bolt), nudge: Some(SLIDE_RELEASE), unlock: true, ..ReloadStep::default() });
    }
    steps
}

pub fn plan(dry: bool) -> Plan {
    let duration = if dry { 1.7 } else { 1.35 };
    let magazine = MagazineTrack::Swapped { removed: 0.27, taken: 0.45, fitted: 0.95 };
    Plan::new(duration, steps(dry), &gun_keys(dry, duration), &hand_keys(duration), magazine)
}
