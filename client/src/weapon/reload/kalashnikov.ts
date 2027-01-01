import { add } from '../../shared/vectors.ts';
import { clamp } from '../../shared/math.ts';
import { smooth } from '../../shared/smoothing.ts';
import { atTempo, createPlan, FLUNG, ZERO } from './plan.ts';
import type { CurveKey } from './curve.ts';
import type { MagazinePlace, ReloadStep } from './plan.ts';

/** куда от цевья тянется левая рука: к магазину и к рукоятке затвора справа */
interface Reach {
  grab: number[];
  handle: number[];
}

const POUCH = [[-0.1, -0.5, 0.15], [0.4, 0, 0.3]];
/** Магазин заводят передним зацепом, низом вперёд, и рывком на себя ставят на защёлку. */
const TILTED = 0.5;
const GRASPED = 0.3;
const FREED = { dry: 0.44, tactical: 0.66 };
const TAKEN = 0.8;
const HOOKED = 1.24;
const SEATED = 1.36;
const RACK = { grasp: 1.98, pulled: 2.12, let: 2.15, closed: 2.19 };
const END = { dry: 2.75, tactical: 2 };
const TRAVEL = 0.075;
/** Чтобы взвести затвор, оружие заваливают налево, а рука тянется к рукоятке под цевьём. */
const RACKING = { gun: [[-0.02, 0.078, -0.07], [0.1, 0.08, 0.6]], near: [[-0.03, -0.1, 0.06], [0, 0, 0.3]], grip: [0, 0, 0.55], away: [[-0.03, -0.08, 0.06], [0, 0, 0.25]] };

const ROCK = { lift: 0.014, back: 0.012, pitch: 0.06, roll: 0.05, view: { pitch: 0.0055, roll: 0.005 } };
const UNHOOK = { lift: -0.005, pitch: -0.025, roll: -0.03, view: { roll: -0.002 } };
const PULL = { back: 0.014, yaw: -0.02, roll: -0.04, view: { yaw: -0.002 } };
const SLAM = { back: -0.022, lift: 0.005, pitch: -0.035, roll: 0.06, view: { pitch: -0.004, roll: 0.005 } };

const gunKeys = (dry: boolean, end: number) => [
  [0, ZERO, ZERO],
  [0.26, [0, 0.055, -0.06], [0.14, 0.2, -0.3]],
  [0.5, [0.012, 0.09, -0.1], [0.24, 0.34, -0.5]],
  [HOOKED, [0.01, 0.088, -0.1], [0.24, 0.36, -0.44]],
  [SEATED + 0.06, [0.012, 0.094, -0.09], [0.2, 0.32, -0.36]],
  ...(dry
    ? [[RACK.grasp - 0.08, ...RACKING.gun], [RACK.closed + 0.04, ...RACKING.gun], [RACK.closed + 0.3, [0, 0.008, 0.004], [-0.03, -0.01, 0.06]]]
    : [[SEATED + 0.32, [0, 0.004, 0.008], [-0.035, -0.02, 0.06]]]),
  [end, ZERO, ZERO],
] as CurveKey[];

const handKeys = ({ grab, handle }: Reach, dry: boolean, end: number) => {
  const { near, grip, away } = RACKING;
  const pulled = add(handle, [0, 0, TRAVEL]);
  return [
    [0, ZERO, ZERO],
    [0.14, add(grab, [-0.03, -0.03, -0.02]), [0.1, 0, 0.1]],
    [GRASPED, grab, ZERO],
    [0.42, add(grab, [0, -0.012, -0.012]), [TILTED * 0.8, 0, 0]],
    [0.7, ...POUCH],
    [0.86, ...POUCH],
    [1.1, add(grab, [-0.03, -0.12, -0.02]), [TILTED, 0, 0.14]],
    [HOOKED, add(grab, [0, -0.02, -0.014]), [TILTED, 0, 0]],
    [SEATED, grab, ZERO],
    [SEATED + 0.1, grab, ZERO],
    ...(dry
      ? [
          [RACK.grasp - 0.2, add(handle, near[0]), near[1]],
          [RACK.grasp, handle, grip],
          [RACK.pulled, pulled, grip],
          [RACK.let, add(pulled, [0, -0.004, 0.012]), grip],
          [RACK.closed + 0.16, add(handle, away[0]), away[1]],
        ]
      : [[SEATED + 0.26, [-0.03, -0.05, 0.05], [0, 0, 0.12]]]),
    [end - 0.08, ZERO, ZERO],
  ] as CurveKey[];
};

const magazineAt = (freed: number) => (now: number): MagazinePlace => {
  if (now < GRASPED || now >= SEATED) return 'fitted';
  if (now < freed) return 'held';
  return now < TAKEN ? 'none' : 'held';
};

const ramp = (now: number, from: number, to: number) => smooth(clamp((now - from) / (to - from), 0, 1));

/** Затвор идёт назад за рукой, вперёд его бросает пружина. */
const slideAt = (now: number) => ramp(now, RACK.grasp, RACK.pulled) * (1 - clamp((now - RACK.let) / (RACK.closed - RACK.let), 0, 1));

const steps = (dry: boolean): ReloadStep[] => [
  { at: 0.36, sound: 'magazineOut', nudge: UNHOOK },
  ...(dry ? [{ at: FREED.dry, drop: FLUNG }] : []),
  { at: SEATED - 0.05, sound: 'magazineIn' },
  { at: SEATED, nudge: ROCK, load: true },
  ...(dry ? [{ at: RACK.grasp + 0.02, sound: 'bolt', nudge: PULL }, { at: RACK.closed, nudge: SLAM }] : []),
];

/** Перезарядка Калашникова: магазин снимают и ставят с поворотом, после пустого затвор взводят рукой. */
export const kalashnikovReload = ({ tempo = 1, ...reach }: Reach & { tempo?: number }) => ({ dry }: { dry: boolean }) => {
  const duration = dry ? END.dry : END.tactical;
  return atTempo(createPlan({
    duration,
    gun: gunKeys(dry, duration),
    hand: handKeys(reach, dry, duration),
    magazine: magazineAt(dry ? FREED.dry : FREED.tactical),
    steps: steps(dry),
    ...(dry && { slide: slideAt }),
  }), tempo);
};
