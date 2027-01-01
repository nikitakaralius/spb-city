import { bipods, grips, lasers, magazines, muzzles, shells, sights } from './options.ts';
import { barrels, drum, pistolStocks, rifleBarrels, ROUNDS, stocks, withMore } from './workshop.ts';
import type { AimView } from '../aim.ts';
import type { Weapon, WeaponName } from '../catalog.ts';
import type { Factors } from '../modules.ts';

export interface ModuleOption {
  name: string;
  title: string;
  part?: string | null;
  hand?: string;
  tip?: number;
  behind?: boolean;
  at?: number[];
  /** деталь самого оружия для значка, above: только то, что выше */
  icon?: { part: string; above: number };
  /** какую деталь оружия заменяет */
  replaces?: string;
  /** ездит вместе с затвором */
  rides?: 'slide';
  good: string[];
  bad: string[];
  view?: Partial<AimView>;
  weapon?: Partial<Weapon>;
  factors?: Partial<Factors>;
  /** на сколько метров сдвигает вдоль ствола модули других рядов или отдельные детали */
  moves?: Record<string, number>;
  /** ряды, которые с ним не работают */
  hides?: string[];
  /** вместо какой детали рисовать другую и как тогда целиться */
  swaps?: Record<string, { part: string; view: Partial<AimView> }>;
}

export interface ModuleRow {
  title: string;
  side: 'up' | 'down' | 'left' | 'right' | 'corner';
  at: number[];
  options: ModuleOption[];
}

/** ряды модулей одного оружия по названию места */
export type Rack = Record<string, ModuleRow>;

/**
 * Сменные модули. Первый в каждом ряду стоит с самого начала: оружие находят голым.
 * Сами модули и что они меняют в options.ts и sights.ts, места на оружии в mounts.ts.
 * part: деталь модели из src/weapon/models/modules.ts, null: модуля нет, не указана: он часть самого оружия.
 * hand: какой деталью нарисована левая рука. at у модуля: стоит не там, где остальные.
 * Значок: tip, только то, что впереди этой точки; behind, вид сзади, а не сбоку.
 * view: что меняется в прицеливании (src/weapon/aim.ts), weapon: в самом оружии (catalog.ts).
 * factors: во сколько раз больше или меньше, список в modules.ts. good и bad: что об этом написать игроку.
 * at: место модуля на оружии, side: рука крестовины.
 */
export const RACKS: Record<WeaponName, Rack> = {
  rifle: {
    sight: sights('rifle', { native: 'holographic', irons: { sight: [0, 0.063, 0.125], distance: 0.055, zoom: 0.2, about: { part: 'irons' } }, others: ['holographic', 'collimator', 'magnifier', 'scope'] }),
    guard: rifleBarrels,
    muzzle: muzzles('rifle', { standard: 'Пламегаситель', own: { hider: 'hider', suppressor: 'ownSuppressor', tip: -0.545 } }),
    grip: grips('rifle'),
    magazine: withMore(magazines([0, -0.1, 0.015], { standard: 30, long: 45, short: 20 }), drum(60), ...ROUNDS.rifle),
    stock: stocks('rifle', { bare: 'noStock', pdw: 'pdwStock', steady: 'steadyStock' }),
  },
  pistol: {
    sight: sights('pistol', { native: 'reflex', irons: { sight: [0, 0.0398, 0.06], distance: 0.19, zoom: 0.12, about: { icon: { part: 'slide', above: 0.034 } } }, others: ['reflex'], rides: 'slide' }),
    guard: barrels('pistol', { long: 0.045, at: -0.1 }),
    muzzle: muzzles('pistol', { standard: 'Голый ствол', tip: -0.085 }),
    grip: lasers('pistol'),
    magazine: withMore(magazines([0, -0.088, 0.04], { standard: 15, long: 24, pistol: true }), ...ROUNDS.pistol),
    stock: pistolStocks,
  },
  shotgun: {
    sight: sights('shotgun', { native: 'reflex', irons: { sight: [0, 0.05, 0.08], distance: 0.16, zoom: 0.12, about: { part: 'bead', icon: { part: 'frame', above: 0.041 } } }, others: ['reflex', 'holographic'] }),
    guard: barrels('shotgun', { short: 0.14, long: 0.12, rides: 'bead' }),
    muzzle: muzzles('shotgun', { standard: 'Голый ствол', tip: -0.32, choke: true }),
    magazine: withMore(shells, ...ROUNDS.shotgun),
    stock: stocks('shotgun', { bare: 'noStock', steady: 'steadyStock' }),
  },
  beretta: {
    sight: sights('beretta', { native: 'reflex', irons: { sight: [0, 0.0388, 0.045], distance: 0.2, zoom: 0.14, about: { icon: { part: 'slide', above: 0.034 } } }, others: ['reflex'], rides: 'slide' }),
    guard: barrels('beretta', { long: 0.06, at: -0.1 }),
    muzzle: muzzles('beretta', { standard: 'Голый ствол', tip: -0.095 }),
    grip: lasers('beretta'),
    magazine: withMore(magazines([0, -0.105, 0.04], { standard: 12, long: 18, pistol: true }), ...ROUNDS.beretta),
    stock: pistolStocks,
  },
  mp9: {
    sight: sights('mp9', { native: 'collimator', irons: { sight: [0, 0.041, 0.09], distance: 0.12, zoom: 0.16, about: { part: 'irons' } }, others: ['collimator', 'holographic'] }),
    guard: barrels('mp9', { long: 0.1, at: -0.13 }),
    muzzle: muzzles('mp9', { standard: 'Голый ствол', tip: -0.115 }),
    grip: grips('mp9'),
    magazine: withMore(magazines([0, -0.13, 0.02], { standard: 30, long: 45, short: 20 }), drum(50)),
    stock: stocks('mp9', { bare: null, steady: 'steadyStock' }),
  },
  apc9: {
    sight: sights('apc9', { native: 'holographic', irons: { sight: [0, 0.0825, 0.12], distance: 0.07, zoom: 0.18, about: { part: 'irons' } }, others: ['holographic', 'collimator', 'magnifier'] }),
    guard: barrels('apc9', { short: 0.052, long: 0.13, at: -0.13 }),
    muzzle: muzzles('apc9', { standard: 'Голый ствол', tip: -0.18 }),
    grip: grips('apc9'),
    magazine: withMore(magazines([0, -0.14, -0.035], { standard: 30, long: 45, short: 20 }), drum(50), ...ROUNDS.apc9),
    stock: stocks('apc9', { bare: null, pdw: 'pdwStock', steady: 'steadyStock' }),
  },
  scar: {
    sight: sights('scar', { native: 'magnifier', irons: { sight: [0, 0.0943, 0.155], distance: 0.07, zoom: 0.22, about: { part: 'irons' } }, others: ['holographic', 'collimator', 'magnifier'] }),
    guard: barrels('scar', { short: 0.11, long: 0.12 }),
    muzzle: muzzles('scar', { standard: 'Пламегаситель', own: { hider: 'hider', suppressor: 'ownSuppressor', tip: -0.69 } }),
    grip: grips('scar'),
    magazine: withMore(magazines([0, -0.12, -0.01], { standard: 20, long: 30, short: 10 }), drum(50), ...ROUNDS.scar),
    stock: stocks('scar', { bare: 'noStock', pdw: 'pdwStock', steady: 'steadyStock' }),
  },
  aa12: {
    sight: sights('aa12', { native: 'collimator', irons: { sight: [0, 0.1415, 0.19], distance: 0.08, zoom: 0.14, about: { part: 'irons' } }, others: ['collimator', 'holographic'] }),
    guard: barrels('aa12', { short: 0.06, long: 0.14, at: -0.36 }),
    muzzle: muzzles('aa12', { standard: 'Голый ствол', tip: -0.35, choke: true }),
    grip: grips('aa12'),
    magazine: withMore(magazines([0, -0.12, 0.02], { standard: 20, long: 32, short: 8 }), drum(40), ...ROUNDS.aa12),
    stock: stocks('aa12', { bare: null, pdw: 'pdwStock' }),
  },
  mrad: {
    sight: sights('mrad', { native: 'scope', irons: { sight: [0, 0.08, 0.12], distance: 0.08, zoom: 0.25, about: { part: 'irons' } }, others: ['scope', 'magnifier', 'holographic'] }),
    guard: barrels('mrad', { short: 0.22, long: 0.12, at: -0.4 }),
    muzzle: muzzles('mrad', { standard: 'Дульный тормоз', own: { hider: 'hider' }, brake: true }),
    grip: bipods('mrad'),
    magazine: withMore(magazines([0, -0.08, 0.01], { standard: 10, long: 15 }), ...ROUNDS.mrad),
    stock: stocks('mrad', { bare: null, pdw: 'pdwStock' }),
  },
  barrett: {
    sight: sights('barrett', { native: 'heavyScope', irons: { sight: [0, 0.091, 0.17], distance: 0.08, zoom: 0.25, about: { part: 'irons' } }, others: ['heavyScope', 'magnifier', 'holographic'] }),
    guard: barrels('barrett', { short: 0.2, long: 0.13, at: -0.4 }),
    muzzle: muzzles('barrett', { standard: 'Дульный тормоз', own: { hider: 'hider' }, brake: true }),
    grip: bipods('barrett'),
    magazine: magazines([0, -0.12, 0.1], { standard: 5, long: 10 }),
  },
  ak12: {
    sight: sights('ak12', { native: 'holographic', irons: { sight: [0, 0.0585, 0.12], distance: 0.08, zoom: 0.2, about: { part: 'irons' } }, others: ['holographic', 'collimator', 'magnifier'] }),
    guard: barrels('ak12', { short: 0.215, long: 0.14, light: 'Соты' }),
    muzzle: muzzles('ak12', { standard: 'Дульный тормоз', own: { hider: 'brake', suppressor: 'ownSuppressor', tip: -0.617 } }),
    grip: grips('ak12'),
    magazine: withMore(magazines([0, -0.12, -0.03], { standard: 30, long: 45, short: 20 }), drum(95), ...ROUNDS.ak12),
    stock: stocks('ak12', { bare: null, pdw: 'pdwStock', steady: 'steadyStock' }),
  },
  akm: {
    sight: sights('akm', { native: 'collimator', irons: { sight: [0, 0.072, -0.05], distance: 0.22, zoom: 0.18, about: { part: 'irons' } }, others: ['holographic', 'collimator', 'magnifier'] }),
    guard: barrels('akm', { short: 0.225, long: 0.18, light: 'Соты' }),
    muzzle: muzzles('akm', { standard: 'Пламегаситель', own: { hider: 'brake', suppressor: 'ownSuppressor', tip: -0.632 } }),
    grip: grips('akm'),
    magazine: withMore(magazines([0, -0.115, -0.04], { standard: 30, long: 40, short: 20 }), drum(75), ...ROUNDS.akm),
    stock: stocks('akm', { bare: null, pdw: 'pdwStock', steady: 'steadyStock' }),
  },
  vityaz: {
    sight: sights('vityaz', { native: 'collimator', irons: { sight: [0, 0.0665, -0.07], distance: 0.22, zoom: 0.18, about: { part: 'irons' } }, others: ['holographic', 'collimator', 'magnifier'] }),
    guard: barrels('vityaz', { long: 0.13, light: 'Соты', at: -0.17 }),
    muzzle: muzzles('vityaz', { standard: 'Пламегаситель', own: { hider: 'brake', suppressor: 'ownSuppressor', tip: -0.469 } }),
    grip: grips('vityaz'),
    magazine: withMore(magazines([0, -0.125, -0.06], { standard: 30, long: 45, short: 20 }), drum(64, 'Шнек')),
    stock: stocks('vityaz', { bare: null, steady: 'steadyStock' }),
  },
  pp2000: {
    sight: sights('pp2000', { native: 'collimator', irons: { sight: [0, 0.0575, 0], distance: 0.22, zoom: 0.16, about: { part: 'irons' } }, others: ['collimator', 'holographic'] }),
    guard: barrels('pp2000', { long: 0.11, at: -0.16 }),
    muzzle: muzzles('pp2000', { standard: 'Голый ствол', tip: -0.165 }),
    grip: lasers('pp2000'),
    magazine: magazines([0, -0.11, 0], { standard: 20, long: 44 }),
    stock: stocks('pp2000', { bare: null, steady: 'steadyStock' }),
  },
  saiga: {
    sight: sights('saiga', { native: 'collimator', irons: { sight: [0, 0.085, -0.07], distance: 0.26, zoom: 0.14, about: { part: 'irons' } }, others: ['collimator', 'holographic'] }),
    guard: barrels('saiga', { short: 0.13, long: 0.13 }),
    muzzle: muzzles('saiga', { standard: 'Голый ствол', tip: -0.32, choke: true }),
    grip: grips('saiga'),
    magazine: withMore(magazines([0, -0.12, -0.03], { standard: 8, long: 12, short: 5 }), drum(20), ...ROUNDS.saiga),
    stock: stocks('saiga', { bare: null, pdw: 'pdwStock', steady: 'steadyStock' }),
  },
  svch: {
    sight: sights('svch', { native: 'scope', irons: { sight: [0, 0.0965, 0.175], distance: 0.08, zoom: 0.25, about: { part: 'irons' } }, others: ['scope', 'magnifier', 'holographic'] }),
    guard: barrels('svch', { short: 0.075, long: 0.15 }),
    muzzle: muzzles('svch', { standard: 'Дульный тормоз', own: { hider: 'hider' }, brake: true }),
    grip: bipods('svch'),
    magazine: withMore(magazines([0, -0.09, 0.03], { standard: 10, long: 20 }), ...ROUNDS.svch),
    stock: stocks('svch', { bare: null, pdw: 'pdwStock', steady: 'steadyStock' }),
  },
};
