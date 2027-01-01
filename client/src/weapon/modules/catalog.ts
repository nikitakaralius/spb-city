import { bipods, grips, lasers, magazines, muzzles, shells, sights } from './options.ts';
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
}

export interface ModuleRow {
  title: string;
  side: 'up' | 'down' | 'left' | 'right';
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
    sight: sights('rifle', { native: 'holographic', irons: { sight: [0, 0.0714, 0.1], distance: 0.055, zoom: 0.2, about: { part: 'irons' } }, others: ['holographic', 'collimator', 'magnifier'] }),
    muzzle: muzzles('rifle', { standard: 'Пламегаситель', tip: -0.285 }),
    grip: grips('rifle'),
    magazine: magazines([0, -0.1, -0.01], { standard: 30, long: 45, short: 20 }),
  },
  pistol: {
    sight: sights('pistol', { native: 'reflex', irons: { sight: [0, 0.0425, 0.05], distance: 0.19, zoom: 0.12, about: { icon: { part: 'slide', above: 0.034 } } }, others: ['reflex'], rides: 'slide' }),
    muzzle: muzzles('pistol', { standard: 'Голый ствол', tip: -0.1 }),
    grip: lasers('pistol'),
    magazine: magazines([0, -0.088, 0.04], { standard: 15, long: 24, pistol: true }),
  },
  shotgun: {
    sight: sights('shotgun', { native: 'reflex', irons: { sight: [0, 0.056, 0.08], distance: 0.16, zoom: 0.12, about: { icon: { part: 'frame', above: 0.0435 } } }, others: ['reflex', 'holographic'] }),
    muzzle: muzzles('shotgun', { standard: 'Голый ствол', tip: -0.24, choke: true }),
    magazine: shells,
  },
  beretta: {
    sight: sights('beretta', { native: 'reflex', irons: { sight: [0, 0.0396, 0.04], distance: 0.2, zoom: 0.14, about: { icon: { part: 'slide', above: 0.034 } } }, others: ['reflex'], rides: 'slide' }),
    muzzle: muzzles('beretta', { standard: 'Голый ствол', tip: -0.12 }),
    grip: lasers('beretta'),
    magazine: magazines([0, -0.105, 0.04], { standard: 12, long: 18, pistol: true }),
  },
  mp9: {
    sight: sights('mp9', { native: 'collimator', irons: { sight: [0, 0.0424, 0.075], distance: 0.12, zoom: 0.16, about: { icon: { part: 'frame', above: 0.032 } } }, others: ['collimator', 'holographic'] }),
    muzzle: muzzles('mp9', { standard: 'Голый ствол', tip: -0.145 }),
    grip: grips('mp9'),
    magazine: magazines([0, -0.13, 0.02], { standard: 30, long: 45, short: 20 }),
  },
  apc9: {
    sight: sights('apc9', { native: 'holographic', irons: { sight: [0, 0.0635, 0.12], distance: 0.07, zoom: 0.18, about: { part: 'irons' } }, others: ['holographic', 'collimator', 'magnifier'] }),
    muzzle: muzzles('apc9', { standard: 'Голый ствол', tip: -0.186 }),
    grip: grips('apc9'),
    magazine: magazines([0, -0.13, -0.035], { standard: 30, long: 45, short: 20 }),
  },
  scar: {
    sight: sights('scar', { native: 'magnifier', irons: { sight: [0, 0.0945, 0.12], distance: 0.07, zoom: 0.22, about: { part: 'irons' } }, others: ['holographic', 'collimator', 'magnifier'] }),
    muzzle: muzzles('scar', { standard: 'Пламегаситель', tip: -0.395 }),
    grip: grips('scar'),
    magazine: magazines([0, -0.12, -0.01], { standard: 20, long: 30, short: 10 }),
  },
  aa12: {
    sight: sights('aa12', { native: 'collimator', irons: { sight: [0, 0.1115, 0.16], distance: 0.08, zoom: 0.14, about: { part: 'irons' } }, others: ['collimator', 'holographic'] }),
    muzzle: muzzles('aa12', { standard: 'Голый ствол', tip: -0.28, choke: true }),
    grip: grips('aa12'),
    magazine: magazines([0, -0.12, 0.02], { standard: 20, long: 32, short: 8 }),
  },
  mrad: {
    sight: sights('mrad', { native: 'scope', irons: { sight: [0, 0.0985, 0.12], distance: 0.08, zoom: 0.25, about: { part: 'irons' } }, others: ['scope', 'magnifier', 'holographic'] }),
    muzzle: muzzles('mrad', { standard: 'Дульный тормоз', tip: -0.42, brake: true }),
    grip: bipods('mrad'),
    magazine: magazines([0, -0.08, 0.01], { standard: 10, long: 15 }),
  },
  barrett: {
    sight: sights('barrett', { native: 'heavyScope', irons: { sight: [0, 0.1038, 0.25], distance: 0.08, zoom: 0.25, about: { part: 'irons' } }, others: ['heavyScope', 'magnifier', 'holographic'] }),
    muzzle: muzzles('barrett', { standard: 'Дульный тормоз', tip: -0.42, brake: true }),
    grip: bipods('barrett'),
    magazine: magazines([0, -0.12, 0.1], { standard: 5, long: 10 }),
  },
  ak12: {
    sight: sights('ak12', { native: 'holographic', irons: { sight: [0, 0.0668, 0.12], distance: 0.08, zoom: 0.2, about: { part: 'irons' } }, others: ['holographic', 'collimator', 'magnifier'] }),
    muzzle: muzzles('ak12', { standard: 'Дульный тормоз', tip: -0.275 }),
    grip: grips('ak12'),
    magazine: magazines([0, -0.12, -0.03], { standard: 30, long: 45, short: 20 }),
  },
  akm: {
    sight: sights('akm', { native: 'collimator', irons: { sight: [0, 0.0702, 0.149], distance: 0.08, zoom: 0.18, about: { part: 'irons' } }, others: ['holographic', 'collimator', 'magnifier'] }),
    muzzle: muzzles('akm', { standard: 'Пламегаситель', tip: -0.24 }),
    grip: grips('akm'),
    magazine: magazines([0, -0.115, -0.04], { standard: 30, long: 40, short: 20 }),
  },
  vityaz: {
    sight: sights('vityaz', { native: 'collimator', irons: { sight: [0, 0.0656, 0.109], distance: 0.08, zoom: 0.18, about: { part: 'irons' } }, others: ['holographic', 'collimator', 'magnifier'] }),
    muzzle: muzzles('vityaz', { standard: 'Пламегаситель', tip: -0.187 }),
    grip: grips('vityaz'),
    magazine: magazines([0, -0.125, -0.025], { standard: 30, long: 45, short: 20 }),
  },
  pp2000: {
    sight: sights('pp2000', { native: 'collimator', irons: { sight: [0, 0.0578, 0.128], distance: 0.1, zoom: 0.16, about: { part: 'irons' } }, others: ['collimator', 'holographic'] }),
    muzzle: muzzles('pp2000', { standard: 'Голый ствол', tip: -0.17 }),
    grip: grips('pp2000'),
    magazine: magazines([0, -0.15, 0.008], { standard: 20, long: 44 }),
  },
  saiga: {
    sight: sights('saiga', { native: 'collimator', irons: { sight: [0, 0.0982, 0.125], distance: 0.12, zoom: 0.14, about: { part: 'irons' } }, others: ['collimator', 'holographic'] }),
    muzzle: muzzles('saiga', { standard: 'Голый ствол', tip: -0.264, choke: true }),
    grip: grips('saiga'),
    magazine: magazines([0, -0.12, -0.03], { standard: 8, long: 12, short: 5 }),
  },
  svch: {
    sight: sights('svch', { native: 'scope', irons: { sight: [0, 0.0648, 0.195], distance: 0.08, zoom: 0.25, about: { part: 'irons' } }, others: ['scope', 'magnifier', 'holographic'] }),
    muzzle: muzzles('svch', { standard: 'Дульный тормоз', tip: -0.315, brake: true }),
    grip: bipods('svch'),
    magazine: magazines([0, -0.09, 0.03], { standard: 10, long: 20 }),
  },
};
