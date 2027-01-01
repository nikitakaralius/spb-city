import { createCurve } from './curve.ts';
import type { CurveKey } from './curve.ts';
import type { GunAxis, ViewAxis } from '../recoil/profiles.ts';

/** толчок оружия по осям и вместе с ним взгляда */
export type Nudge = Partial<Record<GunAxis, number>> & { view?: Partial<Record<ViewAxis, number>> };

/** магазин стоит на месте, его держит рука или его не видно */
export type MagazinePlace = 'fitted' | 'held' | 'none';

export interface Placing {
  shift: number[];
  turn: number[];
}

/** как держат оружие и левую руку в этот миг перезарядки */
export interface ReloadPose {
  gun: Placing;
  hand: Placing;
  magazine: MagazinePlace;
  /** насколько рука отвела затвор, от 0 до 1 */
  slide?: number;
}

/** с какой скоростью и вращением падает старый магазин */
export interface Fling {
  velocity: number[];
  spin: number[];
}

/** что происходит на секунде at */
export interface ReloadStep {
  at: number;
  sound?: string;
  nudge?: Nudge;
  drop?: Fling;
  /** патроны в магазине */
  load?: boolean;
  unlock?: boolean;
  pump?: boolean;
}

export interface Plan {
  duration: number;
  steps: ReloadStep[];
  pose: (now: number) => ReloadPose;
}

/** перезарядка: dry, магазин пуст, count: сколько патронов войдёт */
export type Reload = (how: { dry: boolean; count: number }) => Plan;

interface PlanSpec {
  duration: number;
  steps: ReloadStep[];
  gun: CurveKey[];
  hand: CurveKey[];
  magazine: (now: number) => MagazinePlace;
  slide?: (now: number) => number;
}

export const ZERO = [0, 0, 0];

export const FREE_FALL = { velocity: [-0.05, -0.55, 0.05], spin: [0.8, 0.3, 0.6] };
export const FLUNG = { velocity: [-1.15, -0.15, -0.1], spin: [1.5, 1, 7] };
export const SEAT: Nudge = { lift: 0.012, pitch: 0.045, roll: 0.03, view: { pitch: 0.004, roll: 0.003 } };
export const RELEASE: Nudge = { lift: -0.004, pitch: 0.012, roll: -0.03 };

const toPose = (values: number[]) => ({ shift: values.slice(0, 3), turn: values.slice(3, 6) });

export const createPlan = ({ gun, hand, magazine, slide, steps, duration }: PlanSpec): Plan => {
  const [gunAt, handAt] = [createCurve(gun), createCurve(hand)];
  return { duration, steps, pose: (now: number) => ({ gun: toPose(gunAt(now)), hand: toPose(handAt(now)), magazine: magazine(now), ...(slide && { slide: slide(now) }) }) };
};

export const atTempo = ({ duration, steps, pose }: Plan, tempo: number): Plan => ({
  duration: duration * tempo,
  steps: steps.map((step) => ({ ...step, at: step.at * tempo })),
  pose: (now: number) => pose(now / tempo),
});

export const swapMagazine = ({ removed, taken, fitted }: { removed: number; taken: number; fitted: number }) => (now: number): MagazinePlace => {
  if (now < removed) return 'fitted';
  if (now < taken) return 'none';
  return now < fitted ? 'held' : 'fitted';
};
