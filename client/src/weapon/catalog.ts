import { kalashnikovReload, magazineReload, pistol, PUMP_TIME, shotgun } from './reload.ts';
import type { Barrel, Caliber, Weapon as Carried } from '../net/protocol.ts';
import type { Reload } from './reload/plan.ts';

export type WeaponName = Exclude<Carried, 'empty'>;

/** ручной затвор: сколько идёт цикл, когда начинается и в какой его доле вылетает гильза и досылается патрон */
export interface BoltCycle {
  time: number;
  delay: number;
  eject: number;
  push: number;
}

/** как ведёт себя оружие; точки и сдвиги в осях оружия, углы в радианах */
export interface Weapon {
  title: string;
  automatic: boolean;
  /** секунд между выстрелами */
  interval: number;
  damage: number;
  range?: number;
  falloff: number[];
  capacity: number;
  reserve: number;
  /** затвор остаётся сзади, когда магазин пуст */
  boltLocks?: boolean;
  pump?: boolean;
  /** дробин в выстреле */
  pellets?: number;
  cycle?: BoltCycle;
  bolt?: { reach: number[]; axis: number[]; turn: number };
  /** место в руках от бедра */
  at: number[];
  turn: number[];
  muzzle: number[];
  slideTravel: number;
  climb: number;
  spread: number;
  flash: number;
  /** откуда вылетает гильза и насколько сильно */
  port: number[];
  toss: number;
  smoke: { heat: number; puffs: number };
  /** толчок предметов и сила, с которой падают люди */
  punch: number;
  force: number;
  hand: number[];
  grip: number[];
  grab: number[];
  reload: Reload;
  /** глушитель */
  quiet?: boolean;
  /** чьим голосом стреляет, если не своим */
  voice?: WeaponName;
  /** чем отличается от найденного: по этому сервер считает урон */
  caliber?: Caliber;
  barrel?: Barrel;
}

/** где держат магазин и куда рука тянется к затвору */
interface Feeding {
  place: number[];
  bolt?: number[];
  tempo?: number;
  byHand?: boolean;
}

export const REST = [0, 0, 0];
const HIDDEN = [-0.08, -0.5, 0.1];

/** Перезарядка оружия с приставным магазином: place, где магазин держат, и bolt, куда рука тянется к затвору. */
export const fedFrom = (grip: number[], { place, bolt, tempo, byHand }: Feeding) => {
  const from = (point?: number[]) => point && point.map((value: number, i: number) => value - grip[i]);
  return { grip, grab: from(place)!, reload: magazineReload({ grab: from(place)!, bolt: from(bolt), tempo, byHand }) };
};

/** Перезарядка Калашникова: handle, рукоятка затвора справа. */
const rockedInto = (grip: number[], { place, handle, tempo }: { place: number[]; handle: number[]; tempo?: number }) => {
  const from = (point: number[]) => point.map((value, i) => value - grip[i]);
  return { grip, grab: from(place), reload: kalashnikovReload({ grab: from(place), handle: from(handle), tempo }) };
};

/**
 * Урон и дальность те же, что на сервере: server/src/weapons.rs.
 * falloff: [полный урон до, дальше уже не падает, какая доля остаётся], в метрах.
 * cycle: после выстрела затвор передёргивают вручную. pump: патроны вставляют по одному.
 */
export const WEAPONS: Record<WeaponName, Weapon> = {
  rifle: {
    title: 'M4A1', automatic: true, interval: 0.085, damage: 18, falloff: [40, 130, 0.5], capacity: 30, reserve: 120, boltLocks: true,
    at: [0.094, -0.09, -0.295], turn: [0.015, 0.05, 0], muzzle: [0, 0, -0.43], slideTravel: 0.06, climb: 0.0078, spread: 0.006, flash: 0.12, port: [0.022, 0.002, 0.03], toss: 1.1, smoke: { heat: 0.16, puffs: 2 }, punch: 8, force: 3,
    hand: REST, ...fedFrom([0, -0.064, -0.17], { place: [-0.004, -0.125, 0], bolt: [-0.03, -0.014, 0.065] }),
  },
  pistol: {
    title: 'Пистолет', automatic: false, interval: 0.17, damage: 22, range: 150, falloff: [14, 45, 0.35], capacity: 15, reserve: 60, boltLocks: true,
    at: [0.07, -0.076, -0.21], turn: [0, 0.03, 0], muzzle: [0, 0.0248, -0.13], slideTravel: 0.03, climb: 0.017, spread: 0.002, flash: 0.075, port: [0.014, 0.03, -0.01], toss: 0.85, smoke: { heat: 0.4, puffs: 3 }, punch: 5, force: 2,
    hand: HIDDEN, grip: [-0.004, -0.1, 0.06], grab: REST, reload: pistol,
  },
  shotgun: {
    title: 'Дробовик', automatic: false, interval: 0.8, damage: 14, capacity: 7, reserve: 28, pellets: 9, range: 50, falloff: [8, 22, 0], pump: true, cycle: { time: PUMP_TIME, delay: 0.24, eject: 0.3, push: 0.5 },
    at: [0.1, -0.108, -0.31], turn: [0, 0.03, 0], muzzle: [0, 0.03, -0.465], slideTravel: 0.055, climb: 0.03, spread: 0.045, flash: 0.17, port: [0.02, 0.028, 0.035], toss: 0.75, smoke: { heat: 0.9, puffs: 9 }, punch: 3, force: 2.6,
    hand: REST, grip: [0, -0.022, -0.17], grab: [0, -0.005, 0.18], reload: shotgun,
  },
  beretta: {
    title: 'Beretta', automatic: false, interval: 0.21, damage: 28, range: 160, falloff: [16, 50, 0.4], capacity: 12, reserve: 48, boltLocks: true,
    at: [0.07, -0.076, -0.21], turn: [0, 0.03, 0], muzzle: [0, 0.0258, -0.14], slideTravel: 0.034, climb: 0.023, spread: 0.002, flash: 0.09, port: [0.014, 0.03, -0.01], toss: 0.9, smoke: { heat: 0.45, puffs: 3 }, punch: 6, force: 2.4,
    hand: HIDDEN, grip: [-0.004, -0.11, 0.06], grab: REST, reload: pistol,
  },
  mp9: {
    title: 'MP9', automatic: true, interval: 0.06, damage: 15, range: 180, falloff: [14, 45, 0.4], capacity: 30, reserve: 120, boltLocks: true,
    at: [0.084, -0.097, -0.25], turn: [0.01, 0.045, 0], muzzle: [0, 0.0127, -0.175], slideTravel: 0.035, climb: 0.0058, spread: 0.009, flash: 0.08, port: [0.014, 0.016, 0.02], toss: 1, smoke: { heat: 0.1, puffs: 3 }, punch: 5, force: 2,
    hand: REST, ...fedFrom([0, -0.04, -0.1], { place: [-0.004, -0.115, 0.02], bolt: [-0.04, 0.02, 0.07], tempo: 0.92 }),
  },
  apc9: {
    title: 'APC9', automatic: true, interval: 0.07, damage: 15, range: 220, falloff: [18, 60, 0.45], capacity: 30, reserve: 120, boltLocks: true,
    at: [0.09, -0.106, -0.28], turn: [0.015, 0.05, 0], muzzle: [0, 0.0175, -0.235], slideTravel: 0.035, climb: 0.0062, spread: 0.007, flash: 0.1, port: [0.021, 0.018, 0], toss: 1, smoke: { heat: 0.13, puffs: 2 }, punch: 6, force: 2.4,
    hand: REST, ...fedFrom([0, -0.041, -0.12], { place: [-0.004, -0.14, -0.035], bolt: [-0.045, 0.045, -0.034] }),
  },
  scar: {
    title: 'SCAR-H', automatic: true, interval: 0.115, damage: 24, range: 450, falloff: [60, 200, 0.6], capacity: 20, reserve: 80, boltLocks: true,
    at: [0.098, -0.12, -0.35], turn: [0.015, 0.05, 0], muzzle: [0, 0.0122, -0.56], slideTravel: 0.045, climb: 0.0135, spread: 0.005, flash: 0.15, port: [0.024, 0.014, -0.01], toss: 1.2, smoke: { heat: 0.22, puffs: 3 }, punch: 11, force: 3.6,
    hand: REST, ...fedFrom([0, -0.051, -0.17], { place: [-0.004, -0.105, -0.008], bolt: [-0.04, 0.035, -0.1], tempo: 1.08 }),
  },
  aa12: {
    title: 'AA-12', automatic: true, interval: 0.22, damage: 9, capacity: 20, reserve: 40, pellets: 8, range: 50, falloff: [8, 22, 0],
    at: [0.108, -0.158, -0.33], turn: [0, 0.03, 0], muzzle: [0, 0.0115, -0.455], slideTravel: 0.05, climb: 0.016, spread: 0.05, flash: 0.17, port: [0.026, 0.02, 0.03], toss: 0.85, smoke: { heat: 0.5, puffs: 5 }, punch: 3, force: 2.4,
    hand: REST, ...fedFrom([0, -0.06, -0.17], { place: [-0.02, -0.17, 0.02], bolt: [-0.02, 0.09, -0.09], tempo: 1.3 }),
  },
  mrad: {
    title: 'MRAD', automatic: false, interval: 1.2, damage: 100, range: 600, falloff: [400, 600, 0.8], capacity: 10, reserve: 30, cycle: { time: 0.95, delay: 0.16, eject: 0.42, push: 0.5 },
    bolt: { reach: [0.05, 0.095, -0.1], axis: [0, 0.0165, 0], turn: 0.9 },
    at: [0.105, -0.127, -0.4], turn: [0.01, 0.045, 0], muzzle: [0, 0.0155, -0.85], slideTravel: 0.09, climb: 0.034, spread: 0.0015, flash: 0.19, port: [0.026, 0.02, 0], toss: 0.7, smoke: { heat: 0.8, puffs: 7 }, punch: 18, force: 6,
    hand: REST, ...fedFrom([0, -0.011, -0.1], { place: [-0.004, -0.08, 0.012], tempo: 1.12, byHand: true }),
  },
  barrett: {
    title: 'Barrett', automatic: false, interval: 0.85, damage: 160, range: 600, falloff: [300, 600, 0.8], capacity: 5, reserve: 15, boltLocks: true,
    at: [0.112, -0.138, -0.5], turn: [0.01, 0.04, 0], muzzle: [0, 0.0176, -0.85], slideTravel: 0.1, climb: 0.055, spread: 0.0015, flash: 0.28, port: [0.04, 0.024, 0.08], toss: 1.15, smoke: { heat: 1, puffs: 12 }, punch: 26, force: 9,
    hand: REST, ...fedFrom([0, -0.011, -0.1], { place: [-0.004, -0.13, 0.1], bolt: [-0.055, 0.02, 0.1], tempo: 1.4 }),
  },
  ak12: {
    title: 'АК-12', automatic: true, interval: 0.092, damage: 20, range: 380, falloff: [45, 140, 0.5], capacity: 30, reserve: 120,
    at: [0.096, -0.101, -0.3], turn: [0.015, 0.05, 0], muzzle: [0, 0.0012, -0.53], slideTravel: 0.065, climb: 0.0086, spread: 0.006, flash: 0.14, port: [0.024, 0.012, 0], toss: 1.5, smoke: { heat: 0.2, puffs: 2 }, punch: 10, force: 3.2,
    hand: REST, ...rockedInto([0, -0.061, -0.157], { place: [-0.004, -0.125, -0.025], handle: [0.043, 0.014, -0.05], tempo: 0.95 }),
  },
  akm: {
    title: 'АКМ', automatic: true, interval: 0.15, damage: 34, range: 350, falloff: [35, 110, 0.5], capacity: 30, reserve: 90,
    at: [0.096, -0.121, -0.33], turn: [0.015, 0.05, 0], muzzle: [0, 0.0175, -0.5], slideTravel: 0.075, climb: 0.019, spread: 0.007, flash: 0.21, port: [0.026, 0.03, 0.01], toss: 1.9, smoke: { heat: 0.36, puffs: 4 }, punch: 16, force: 5,
    hand: REST, ...rockedInto([0, -0.049, -0.157], { place: [-0.004, -0.115, -0.03], handle: [0.04, 0.03, -0.045], tempo: 1.05 }),
  },
  vityaz: {
    title: 'Витязь', automatic: true, interval: 0.09, damage: 20, range: 220, falloff: [20, 65, 0.45], capacity: 30, reserve: 120,
    at: [0.09, -0.112, -0.27], turn: [0.015, 0.05, 0], muzzle: [0, 0.0138, -0.345], slideTravel: 0.055, climb: 0.0052, spread: 0.007, flash: 0.115, port: [0.021, 0.03, 0.01], toss: 1.3, smoke: { heat: 0.12, puffs: 2 }, punch: 7, force: 2.6,
    hand: REST, ...rockedInto([0, -0.051, -0.118], { place: [-0.004, -0.13, -0.055], handle: [0.042, 0.021, -0.05], tempo: 0.95 }),
  },
  pp2000: {
    title: 'ПП-2000', automatic: true, interval: 0.11, damage: 25, range: 170, falloff: [12, 40, 0.35], capacity: 20, reserve: 120, boltLocks: true,
    at: [0.084, -0.105, -0.25], turn: [0.01, 0.045, 0], muzzle: [0, 0.0225, -0.21], slideTravel: 0.045, climb: 0.014, spread: 0.009, flash: 0.115, port: [0.016, 0.026, -0.005], toss: 1.25, smoke: { heat: 0.2, puffs: 3 }, punch: 9, force: 3,
    hand: REST, ...fedFrom([0, -0.045, -0.12], { place: [-0.004, -0.115, 0], bolt: [-0.036, 0.026, -0.02], tempo: 0.9 }),
  },
  saiga: {
    title: 'Сайга-12', automatic: false, interval: 0.34, damage: 13, capacity: 8, reserve: 32, pellets: 8, range: 50, falloff: [9, 24, 0],
    at: [0.1, -0.135, -0.32], turn: [0, 0.03, 0], muzzle: [0, 0.0314, -0.51], slideTravel: 0.08, climb: 0.034, spread: 0.043, flash: 0.25, port: [0.024, 0.034, 0], toss: 1.3, smoke: { heat: 0.9, puffs: 9 }, punch: 4, force: 3.2,
    hand: REST, ...rockedInto([0, -0.031, -0.18], { place: [-0.004, -0.12, -0.025], handle: [0.045, 0.042, -0.062], tempo: 1.1 }),
  },
  svch: {
    title: 'СВЧ', automatic: false, interval: 0.45, damage: 55, range: 600, falloff: [180, 450, 0.7], capacity: 10, reserve: 40, boltLocks: true,
    at: [0.104, -0.122, -0.41], turn: [0.01, 0.045, 0], muzzle: [0, 0.0172, -0.545], slideTravel: 0.08, climb: 0.032, spread: 0.0025, flash: 0.23, port: [0.024, 0.02, 0.03], toss: 1.6, smoke: { heat: 0.7, puffs: 7 }, punch: 18, force: 6,
    hand: REST, ...fedFrom([0, -0.011, -0.165], { place: [-0.004, -0.11, 0.02], bolt: [-0.045, 0.033, -0.017], tempo: 1.15 }),
  },
};
