/** записи одного звука: из files берут случайную */
export interface GunClip {
  files: string[];
  level: number;
  rate?: number;
}

const BRASS = ['casing-1', 'casing-2', 'casing-3', 'casing-4'];

/** Щелчки приставного магазина и затвора: у каждого оружия те же записи звучат на своей высоте. */
const handling = (name: string, rate: number, heft = 1): Record<string, GunClip> => ({
  [`${name}-magazineOut`]: { files: ['rifle-magazineOut'], level: 0.32 * heft, rate },
  [`${name}-magazineIn`]: { files: ['rifle-magazineIn'], level: 0.45 * heft, rate },
  [`${name}-bolt`]: { files: ['rifle-bolt'], level: 0.45 * heft, rate },
  [`${name}-raise`]: { files: ['rifle-magazineOut'], level: 0.13 * heft, rate: rate * 0.9 },
});

/** Выстрел с глушителем сделан из выстрела самого оружия: тише и глуше, но лязг затвора остаётся. */
const suppressed = (name: string, count: number, level: number): Record<string, GunClip> => ({
  [`${name}-quiet`]: { files: Array.from({ length: count }, (_, i) => `${name}-quiet-${i + 1}`), level },
});

/** Звонкое железо: магазин щёлкает зацепом и защёлкой. Ниже 0.9 записи не замедлять, иначе лязг глохнет. */
const clanking = (name: string, rate: number, bolt: 'ak-bolt' | 'ak-slam' = 'ak-slam'): Record<string, GunClip> => ({
  [`${name}-magazineOut`]: { files: ['ak-magazineOut'], level: 0.42, rate },
  [`${name}-magazineIn`]: { files: ['ak-magazineIn'], level: 0.5, rate },
  [`${name}-bolt`]: { files: [bolt], level: 0.5, rate },
  [`${name}-raise`]: { files: ['ak-magazineOut'], level: 0.14, rate },
});

export const SOUNDS: Record<string, GunClip> = {
  'pistol-shot': { files: ['pistol-shot-1', 'pistol-shot-2'], level: 0.9 },
  'rifle-shot': { files: ['rifle-shot-1', 'rifle-shot-2'], level: 0.85 },
  ...suppressed('rifle', 2, 0.4),
  ...suppressed('pistol', 2, 0.32),
  ...suppressed('beretta', 2, 0.35),
  ...suppressed('mp9', 2, 0.21),
  ...suppressed('apc9', 3, 0.27),
  ...suppressed('scar', 2, 0.48),
  ...suppressed('shotgun', 3, 0.45),
  ...suppressed('aa12', 2, 0.44),
  ...suppressed('mrad', 2, 0.85),
  ...suppressed('barrett', 2, 0.58),
  ...suppressed('ak12', 2, 0.4),
  ...suppressed('akm', 2, 0.47),
  ...suppressed('vityaz', 2, 0.26),
  ...suppressed('pp2000', 2, 0.24),
  ...suppressed('saiga', 2, 0.44),
  ...suppressed('svch', 2, 0.7),
  kill: { files: ['kill-ring'], level: 1.2 },
  'shotgun-shot': { files: ['shotgun-shot-1', 'shotgun-shot-2', 'shotgun-shot-3'], level: 1.4 },
  'pistol-magazineOut': { files: ['pistol-magazineOut'], level: 0.4 },
  'pistol-magazineIn': { files: ['pistol-magazineIn'], level: 0.35 },
  'pistol-bolt': { files: ['pistol-bolt'], level: 0.28 },
  'rifle-magazineOut': { files: ['rifle-magazineOut'], level: 0.32 },
  'rifle-magazineIn': { files: ['rifle-magazineIn'], level: 0.45 },
  'rifle-bolt': { files: ['rifle-bolt'], level: 0.45 },
  'shotgun-shell': { files: ['shotgun-shell-1', 'shotgun-shell-2'], level: 0.28 },
  'shotgun-pump': { files: ['shotgun-pump'], level: 0.26 },
  'pistol-raise': { files: ['pistol-magazineOut'], level: 0.25, rate: 0.85 },
  'rifle-raise': { files: ['rifle-magazineOut'], level: 0.13, rate: 0.9 },
  'shotgun-raise': { files: ['rifle-magazineOut'], level: 0.13, rate: 0.75 },
  'pistol-casing': { files: BRASS, level: 0.3, rate: 1.08 },
  'rifle-casing': { files: BRASS, level: 0.3, rate: 0.92 },
  'shotgun-casing': { files: ['shotgun-casing-1', 'shotgun-casing-2'], level: 0.3 },
  'beretta-shot': { files: ['beretta-shot-1', 'beretta-shot-2'], level: 1 },
  'beretta-magazineOut': { files: ['pistol-magazineOut'], level: 0.4, rate: 0.9 },
  'beretta-magazineIn': { files: ['pistol-magazineIn'], level: 0.38, rate: 0.9 },
  'beretta-bolt': { files: ['pistol-bolt'], level: 0.32, rate: 0.88 },
  'beretta-raise': { files: ['pistol-magazineOut'], level: 0.25, rate: 0.78 },
  'beretta-casing': { files: BRASS, level: 0.3, rate: 1.04 },
  'mp9-shot': { files: ['mp9-shot-1', 'mp9-shot-2'], level: 0.42 },
  ...handling('mp9', 1.15, 0.9),
  'mp9-casing': { files: BRASS, level: 0.3, rate: 1.12 },
  'apc9-shot': { files: ['apc9-shot-1', 'apc9-shot-2', 'apc9-shot-3'], level: 0.75 },
  ...handling('apc9', 1.07),
  'apc9-casing': { files: BRASS, level: 0.3, rate: 1.1 },
  'scar-shot': { files: ['scar-shot-1', 'scar-shot-2'], level: 1.05 },
  ...clanking('scar', 0.96),
  'scar-casing': { files: BRASS, level: 0.32, rate: 0.86 },
  'aa12-shot': { files: ['aa12-shot-1', 'aa12-shot-2'], level: 1.15 },
  ...clanking('aa12', 0.91),
  'aa12-casing': { files: ['shotgun-casing-1', 'shotgun-casing-2'], level: 0.3 },
  'mrad-shot': { files: ['mrad-shot-1', 'mrad-shot-2'], level: 1.35 },
  ...clanking('mrad', 0.98),
  'mrad-pump': { files: ['mrad-bolt'], level: 0.42 },
  'mrad-casing': { files: BRASS, level: 0.34, rate: 0.78 },
  'barrett-shot': { files: ['barrett-shot-1', 'barrett-shot-2'], level: 1.6 },
  ...clanking('barrett', 0.9),
  'barrett-casing': { files: BRASS, level: 0.42, rate: 0.64 },
  'ak12-shot': { files: ['ak12-shot-1', 'ak12-shot-2', 'ak12-shot-3'], level: 0.92 },
  ...clanking('ak12', 1.03, 'ak-bolt'),
  'ak12-casing': { files: BRASS, level: 0.3, rate: 0.95 },
  'akm-shot': { files: ['akm-shot-1', 'akm-shot-2', 'akm-shot-3'], level: 1.25 },
  ...clanking('akm', 0.97, 'ak-bolt'),
  'akm-casing': { files: BRASS, level: 0.31, rate: 0.93 },
  'vityaz-shot': { files: ['vityaz-shot-1', 'vityaz-shot-2', 'vityaz-shot-3'], level: 0.8 },
  ...clanking('vityaz', 1.08, 'ak-bolt'),
  'vityaz-casing': { files: BRASS, level: 0.3, rate: 1.1 },
  'pp2000-shot': { files: ['pp2000-shot-1', 'pp2000-shot-2', 'pp2000-shot-3'], level: 0.8 },
  ...clanking('pp2000', 1.1),
  'pp2000-casing': { files: BRASS, level: 0.3, rate: 1.12 },
  'saiga-shot': { files: ['saiga-shot-1', 'saiga-shot-2', 'saiga-shot-3'], level: 1.45 },
  ...clanking('saiga', 0.92, 'ak-bolt'),
  'saiga-casing': { files: ['shotgun-casing-1', 'shotgun-casing-2'], level: 0.3 },
  'svch-shot': { files: ['svch-shot-1', 'svch-shot-2', 'svch-shot-3'], level: 1.45 },
  ...clanking('svch', 0.94),
  'svch-casing': { files: BRASS, level: 0.33, rate: 0.82 },
  dry: { files: ['pistol-magazineOut'], level: 0.4, rate: 1.5 },
  pickup: { files: ['shotgun-shell-2'], level: 0.3, rate: 0.9 },
};
