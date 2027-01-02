use shared::js::{cos, sin};
use shared::math::Vec3;

use crate::weapon::catalog::v;
use crate::weapon::names::WeaponName;
use crate::weapon::projection::Placing;

/// Оружие на бегу и в рывке.
#[derive(Clone, Copy)]
struct RunPose {
    run: Placing,
    high: Placing,
}

/// Насколько оружие опущено для бега и поднято для рывка, от 0 до 1.
#[derive(Clone, Copy)]
pub struct Follow {
    pub carry: f64,
    pub raise: f64,
}

const PISTOL: RunPose =
    RunPose { run: Placing::new(v(0.045, -0.08, -0.24), v(0.3, 0.22, 0.12)), high: Placing::new(v(0.15, -0.045, -0.27), v(1.2, 0.2, 0.3)) };
const RIFLE: RunPose = RunPose {
    run: Placing::new(v(0.045, -0.1, -0.34), v(0.14, 0.36, 0.28)),
    high: Placing::new(v(0.23, 0.06, -0.52), v(1.12, 0.28, 0.35)),
};
const SHOTGUN: RunPose =
    RunPose { run: Placing::new(v(0.05, -0.11, -0.39), v(0.14, 0.36, 0.25)), high: Placing::new(v(0.23, 0.08, -0.6), v(1.12, 0.28, 0.35)) };
const RUN_GAIT: Placing = Placing::new(v(0.02, 0.011, 0.012), v(0.035, 0.06, 0.05));
const HIGH_GAIT: Placing = Placing::new(v(0.018, 0.016, 0.02), v(0.06, 0.05, 0.09));
const RUN_LOOK: [f64; 2] = [0.003, 0.006];
const HIGH_LOOK: [f64; 2] = [0.005, 0.012];
const FREE_HAND: Placing = Placing::new(v(-0.2, -0.19, -0.4), v(0.55, -0.15, 0.1));
const FREE_HAND_SWING: Vec3 = v(0.035, 0.06, -0.08);
const FREE_HAND_BEND: f64 = 0.3;

fn deeper(RunPose { mut run, mut high }: RunPose, back: f64) -> RunPose {
    run.shift.z -= back;
    high.shift.z -= back;
    RunPose { run, high }
}

fn run_pose(name: WeaponName) -> RunPose {
    match name {
        WeaponName::Pistol | WeaponName::Beretta => PISTOL,
        WeaponName::Shotgun => SHOTGUN,
        WeaponName::Rifle | WeaponName::Apc9 | WeaponName::Ak12 | WeaponName::Vityaz => RIFLE,
        WeaponName::Mp9 | WeaponName::Pp2000 => deeper(RIFLE, -0.07),
        WeaponName::Scar | WeaponName::Saiga => deeper(RIFLE, 0.04),
        WeaponName::Aa12 | WeaponName::Mrad => deeper(RIFLE, 0.07),
        WeaponName::Barrett => deeper(RIFLE, 0.18),
        WeaponName::Akm => deeper(RIFLE, 0.02),
        WeaponName::Svch => deeper(RIFLE, 0.08),
    }
}

/// Волна вбок и волна шага.
fn waves(phase: f64) -> (f64, f64) {
    (sin(phase), cos(phase * 2.0))
}

impl Follow {
    fn share(self, run: f64, high: f64) -> f64 {
        run * (self.carry - self.raise) + high * self.raise
    }

    fn blend(self, hip: f64, run: f64, high: f64) -> f64 {
        hip + (run - hip) * (self.carry - self.raise) + (high - hip) * self.raise
    }
}

pub fn place_gun(name: WeaponName, hip: Placing, phase: f64, follow: Follow) -> Placing {
    let RunPose { run, high } = run_pose(name);
    let (side, beat) = waves(phase);
    let place = |kind: fn(&Placing) -> Vec3, wave: [f64; 3]| {
        let [hip, run, high, run_gait, high_gait] = [&hip, &run, &high, &RUN_GAIT, &HIGH_GAIT].map(|placing| kind(placing).to_array());
        Vec3::from(std::array::from_fn::<f64, 3, _>(|i| {
            follow.blend(hip[i], run[i], high[i]) + wave[i] * follow.share(run_gait[i], high_gait[i])
        }))
    };
    Placing { shift: place(|placing| placing.shift, [side, beat, side]), turn: place(|placing| placing.turn, [beat, side, side]) }
}

/// Свободная рука на бегу.
pub fn free_hand(phase: f64) -> Placing {
    let (side, _) = waves(phase);
    let Placing { shift, mut turn } = FREE_HAND;
    turn.x += FREE_HAND_BEND * side;
    Placing { shift: shift + FREE_HAND_SWING * side, turn }
}

pub fn look_sway(phase: f64, follow: Follow) -> Vec3 {
    let (side, beat) = waves(phase);
    let reach = |axis: usize| follow.share(RUN_LOOK[axis], HIGH_LOOK[axis]);
    v(beat * reach(0), 0.0, side * reach(1))
}
