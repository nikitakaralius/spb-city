use super::curve::{Key, key};
use super::{GunStep, MagazineTrack, Nudge, Placing, Plan, ReloadStep, Vec3, ZERO, look, place, v};

/// Сколько длится передёргивание цевья.
pub const PUMP_TIME: f64 = 0.45;
const SHELL_TIME: f64 = 0.52;
const SHELL_START: f64 = 0.34;
const SHELL_IN: f64 = 0.64;
const PORT: Vec3 = v(0.0, -0.035, 0.255);
const POUCH: Placing = place(v(-0.07, -0.3, 0.28), v(0.5, 0.0, 0.35));
const LOADING: Placing = place(v(0.0, 0.1, -0.1), v(0.2, 0.3, -0.55));
const PUSH: Nudge = Nudge { lift: 0.006, back: -0.008, pitch: 0.025, roll: 0.02, view: look(0.0015, 0.0, 0.0), ..Nudge::NONE };
const NO_TURN: Vec3 = Vec3::ZERO;

fn wobble((i, start): (usize, &f64)) -> Key {
    let (lift, turn) = if i % 2 == 1 { (0.004, v(0.02, 0.0, -0.03)) } else { (-0.003, v(-0.01, 0.0, 0.03)) };
    key(start + SHELL_TIME * 0.3, LOADING.shift + v(0.0, lift, 0.0), LOADING.turn + turn)
}

fn gun_keys(dry: bool, shells: &[f64], loaded: f64, end: f64) -> Vec<Key> {
    let mut keys = vec![(0.0, ZERO), (0.3, LOADING)];
    keys.extend(shells.iter().enumerate().map(wobble));
    keys.push((loaded - 0.1, LOADING));
    if dry {
        keys.extend([
            key(loaded + 0.12, v(-0.01, 0.03, -0.02), v(0.08, 0.1, -0.12)),
            key(loaded + 0.45, v(-0.005, 0.012, 0.0), v(0.02, 0.02, -0.04)),
        ]);
    } else {
        keys.push(key(loaded + 0.12, v(0.0, 0.004, 0.006), v(-0.03, -0.01, 0.05)));
    }
    keys.push((end, ZERO));
    keys
}

fn insert_shell(&start: &f64) -> [Key; 5] {
    [
        (start, POUCH),
        key(start + SHELL_TIME * 0.36, PORT + v(-0.02, -0.06, 0.02), v(0.32, 0.0, 0.1)),
        key(start + SHELL_TIME * 0.52, PORT, v(0.05, 0.0, 0.0)),
        key(start + SHELL_TIME * 0.66, PORT + v(0.0, 0.014, -0.035), NO_TURN),
        key(start + SHELL_TIME * 0.76, PORT + v(0.0, 0.01, -0.035), NO_TURN),
    ]
}

pub fn holds_shell(start: f64, now: f64) -> bool {
    now >= start - 0.05 && now < start + SHELL_TIME * SHELL_IN
}

fn steps(dry: bool, shells: &[f64], loaded: f64) -> Vec<ReloadStep> {
    let inserted = |start: &f64| ReloadStep {
        at: start + SHELL_TIME * SHELL_IN,
        sound: Some(GunStep::Shell),
        nudge: Some(PUSH),
        load: true,
        ..ReloadStep::default()
    };
    let pumped = dry.then(|| ReloadStep { at: loaded + 0.1, sound: Some(GunStep::Pump), pump: true, ..ReloadStep::default() });
    shells.iter().map(inserted).chain(pumped).collect()
}

pub fn plan(dry: bool, count: u32) -> Plan {
    let shells: Vec<f64> = (0..count).map(|i| SHELL_START + SHELL_TIME * f64::from(i)).collect();
    let loaded = SHELL_START + SHELL_TIME * f64::from(count);
    let duration = loaded + if dry { PUMP_TIME + 0.2 } else { 0.25 };
    let hand: Vec<Key> = [(0.0, ZERO)].into_iter().chain(shells.iter().flat_map(insert_shell)).chain([(loaded + 0.05, ZERO)]).collect();
    Plan::new(duration, steps(dry, &shells, loaded), &gun_keys(dry, &shells, loaded, duration), &hand, MagazineTrack::Shells(shells))
}
