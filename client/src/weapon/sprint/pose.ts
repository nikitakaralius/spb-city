import { add } from '../../shared/vectors.ts';
import type { WeaponName } from '../catalog.ts';
import type { Carried } from '../lean.ts';

/** оружие на бегу и в рывке */
interface RunPose {
  run: Carried;
  high: Carried;
}

/** насколько оружие опущено для бега и поднято для рывка, от 0 до 1 */
interface Follow {
  carry: number;
  raise: number;
}

const deeper = ({ run, high }: RunPose, back: number) => ({ run: { ...run, at: add(run.at, [0, 0, -back]) }, high: { ...high, at: add(high.at, [0, 0, -back]) } });

const BASIC = {
  pistol: {
    run: { at: [0.045, -0.08, -0.24], turn: [0.3, 0.22, 0.12] },
    high: { at: [0.15, -0.045, -0.27], turn: [1.2, 0.2, 0.3] },
  },
  rifle: {
    run: { at: [0.045, -0.1, -0.34], turn: [0.14, 0.36, 0.28] },
    high: { at: [0.23, 0.06, -0.52], turn: [1.12, 0.28, 0.35] },
  },
  shotgun: {
    run: { at: [0.05, -0.11, -0.39], turn: [0.14, 0.36, 0.25] },
    high: { at: [0.23, 0.08, -0.6], turn: [1.12, 0.28, 0.35] },
  },
};
const POSES: Record<WeaponName, RunPose> = {
  ...BASIC,
  beretta: BASIC.pistol,
  mp9: deeper(BASIC.rifle, -0.07),
  apc9: BASIC.rifle,
  scar: deeper(BASIC.rifle, 0.04),
  aa12: deeper(BASIC.rifle, 0.07),
  mrad: deeper(BASIC.rifle, 0.07),
  barrett: deeper(BASIC.rifle, 0.18),
  ak12: BASIC.rifle,
  akm: deeper(BASIC.rifle, 0.02),
  vityaz: BASIC.rifle,
  pp2000: deeper(BASIC.rifle, -0.07),
  saiga: deeper(BASIC.rifle, 0.04),
  svch: deeper(BASIC.rifle, 0.08),
};
const GAIT = {
  run: { shift: [0.02, 0.011, 0.012], turn: [0.035, 0.06, 0.05] },
  high: { shift: [0.018, 0.016, 0.02], turn: [0.06, 0.05, 0.09] },
};
const LOOK = { run: [0.003, 0.006], high: [0.005, 0.012] };
const FREE_HAND = { at: [-0.2, -0.19, -0.4], turn: [0.55, -0.15, 0.1], swing: [0.035, 0.06, -0.08], bend: 0.3 };

const waves = (phase: number) => ({ side: Math.sin(phase), beat: Math.cos(phase * 2) });
const share = (run: number, high: number, { carry, raise }: Follow) => run * (carry - raise) + high * raise;

const blend = (hip: number[], run: number[], high: number[], { carry, raise }: Follow) =>
  hip.map((value: number, i: number) => value + (run[i] - value) * (carry - raise) + (high[i] - value) * raise);

export const placeGun = (name: WeaponName, hip: Carried, phase: number, follow: Follow) => {
  const { run, high } = POSES[name];
  const { side, beat } = waves(phase);
  const sway = (kind: 'shift' | 'turn', wave: number[], i: number) => wave[i] * share(GAIT.run[kind][i], GAIT.high[kind][i], follow);
  return {
    at: blend(hip.at, run.at, high.at, follow).map((value: number, i: number) => value + sway('shift', [side, beat, side], i)),
    turn: blend(hip.turn, run.turn, high.turn, follow).map((value: number, i: number) => value + sway('turn', [beat, side, side], i)),
  };
};

export const placeFreeHand = (phase: number) => {
  const { side } = waves(phase);
  const { at, turn, swing, bend } = FREE_HAND;
  return { at: at.map((value, i) => value + swing[i] * side), turn: [turn[0] + bend * side, turn[1], turn[2]] };
};

export const lookSway = (phase: number, follow: Follow) => {
  const { side, beat } = waves(phase);
  const reach = (axis: number) => share(LOOK.run[axis], LOOK.high[axis], follow);
  return [beat * reach(0), 0, side * reach(1)];
};
