import type { WeaponName } from '../catalog.ts';

/** магазин растягивают или сжимают: from, ниже этой высоты, by, куда уходит дно, wide, во сколько раз он толще */
export interface Stretch {
  from: number;
  by: number[];
  wide?: number;
}

/**
 * Куда на оружии встают модули, в его осях, метры.
 * rail: планка под прицел, bore: где на ствол надевают насадку, girth: во сколько раз она толще обычной,
 * grip: планка под рукоять или сошки, laser: планка под лазер, angled: место угловой рукояти, если цевьё для неё коротко.
 * away: насколько дальше обычного держать оружие при осмотре, чтобы оно влезло между плитками.
 * paint: два цвета модулей, яркий для мелких деталей прицела и тёмный для глушителя и рукояти.
 */
export interface Mount {
  rail: number[];
  bore: number[];
  girth: number;
  grip?: number[];
  laser?: number[];
  angled?: number[];
  paint: number[][];
  away?: number;
  /** где кончается трубка с патронами под стволом */
  tube?: number;
  long?: Stretch;
  short?: Stretch;
}

const COYOTE = [0.5, 0.27, 0.095];
const COYOTE_DARK = [0.25, 0.135, 0.05];
const GRAPHITE = [0.06, 0.063, 0.07];
const SAND_DARK = [0.22, 0.155, 0.08];
const ORANGE = [0.62, 0.17, 0.035];

export const MOUNTS: Record<WeaponName, Mount> = {
  rifle: {
    rail: [0, 0.03, 0.05], bore: [0, 0, -0.365], girth: 1, away: 0.27, grip: [0, -0.028, -0.17], laser: [0, -0.028, -0.225], paint: [COYOTE, COYOTE_DARK],
  },
  pistol: {
    rail: [0, 0.035, 0.026], bore: [0, 0.0248, -0.117], girth: 0.8, away: -0.1, laser: [0, -0.002, -0.08], paint: [COYOTE, GRAPHITE],
    long: { from: -0.09, by: [0, -0.045, 0.006] },
  },
  beretta: {
    rail: [0, 0.035, 0.02], bore: [0, 0.0258, -0.128], girth: 0.8, away: -0.08, laser: [0, -0.005, -0.082], paint: [COYOTE, GRAPHITE],
    long: { from: -0.09, by: [0, -0.045, 0.006] },
  },
  shotgun: {
    rail: [0, 0.045, 0.08], bore: [0, 0.03, -0.453], girth: 1.2, away: 0.27, tube: -0.303, paint: [ORANGE, GRAPHITE],
  },
  mp9: {
    rail: [0, 0.037, 0], bore: [0, 0.0127, -0.16], girth: 1, away: 0.1, grip: [0, -0.005, -0.1], laser: [0, -0.005, -0.1], angled: [0, -0.005, -0.09], paint: [COYOTE, COYOTE_DARK],
    long: { from: -0.085, by: [0, -0.05, 0] }, short: { from: -0.085, by: [0, 0.03, 0] },
  },
  apc9: {
    rail: [0, 0.062, 0.03], bore: [0, 0.0175, -0.22], girth: 0.95, away: 0.16, grip: [0, -0.007, -0.12], laser: [0, -0.007, -0.15], paint: [COYOTE, GRAPHITE],
    long: { from: -0.06, by: [0, -0.055, -0.005] }, short: { from: -0.06, by: [0, 0.05, 0.005] },
  },
  scar: {
    rail: [0, 0.06, 0.021], bore: [0, 0.0122, -0.459], girth: 1.05, away: 0.3, grip: [0, -0.016, -0.17], laser: [0, -0.016, -0.22], paint: [COYOTE, COYOTE_DARK],
    long: { from: -0.075, by: [0, -0.05, -0.002] }, short: { from: -0.075, by: [0, 0.04, 0.002] },
  },
  aa12: {
    rail: [0, 0.068, 0.05], bore: [0, 0.0115, -0.438], girth: 1.25, away: 0.36, grip: [0, -0.02, -0.17], laser: [0, -0.018, -0.21], paint: [GRAPHITE, GRAPHITE],
    long: { from: -0.05, by: [0, -0.045, 0.003] },
  },
  mrad: {
    rail: [0, 0.047, 0.05], bore: [0, 0.0155, -0.765], girth: 1.2, away: 0.42, grip: [0, -0.012, -0.335], paint: [COYOTE, COYOTE_DARK],
    long: { from: -0.05, by: [0, -0.04, -0.002] },
  },
  barrett: {
    rail: [0, 0.059, 0.13], bore: [0, 0.0176, -0.737], girth: 1.8, away: 0.34, grip: [0, -0.011, -0.25], paint: [ORANGE, SAND_DARK],
    long: { from: -0.05, by: [0, -0.06, -0.003] },
  },
  ak12: {
    rail: [0, 0.0441, 0.02], bore: [0, 0.0012, -0.45], girth: 1.05, away: 0.26, grip: [0, -0.0265, -0.157], laser: [0, -0.0265, -0.2], paint: [ORANGE, GRAPHITE],
    short: { from: -0.07, by: [0, 0.055, 0.026] },
  },
  akm: {
    rail: [0, 0.0585, 0.03], bore: [0, 0.0175, -0.463], girth: 1.05, away: 0.28, grip: [0, -0.009, -0.157], laser: [0, -0.009, -0.2], paint: [ORANGE, GRAPHITE],
    short: { from: -0.07, by: [0, 0.055, 0.034] },
  },
  vityaz: {
    rail: [0, 0.054, 0.02], bore: [0, 0.0138, -0.295], girth: 0.95, away: 0.14, grip: [0, -0.016, -0.118], laser: [0, -0.016, -0.15], paint: [ORANGE, GRAPHITE],
    long: { from: -0.1, by: [0, -0.05, -0.016] }, short: { from: -0.1, by: [0, 0.06, 0.018] },
  },
  pp2000: {
    rail: [0, 0.057, 0.04], bore: [0, 0.0225, -0.197], girth: 0.95, away: 0.1, laser: [0, 0.012, -0.16], paint: [ORANGE, GRAPHITE],
    long: { from: -0.1, by: [0, -0.075, 0] },
  },
  saiga: {
    rail: [0, 0.073, 0.045], bore: [0, 0.0314, -0.497], girth: 1.25, away: 0.3, grip: [0, 0.002, -0.18], laser: [0, 0.002, -0.225], paint: [ORANGE, GRAPHITE],
    long: { from: -0.05, by: [0, -0.045, -0.022] }, short: { from: -0.05, by: [0, 0.05, 0.022] },
  },
  svch: {
    rail: [0, 0.053, 0.06], bore: [0, 0.0172, -0.468], girth: 1.15, away: 0.34, grip: [0, -0.011, -0.27], paint: [GRAPHITE, GRAPHITE],
    long: { from: -0.055, by: [0, -0.055, -0.004] },
  },
};
