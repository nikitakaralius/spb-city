import { add } from '../shared/vectors.ts';
import { VIEWS } from './aim.ts';
import { WEAPONS } from './catalog.ts';
import { RACKS } from './modules/catalog.ts';
import { buildTitle } from './modules/workshop.ts';
import { atTempo } from './reload/plan.ts';
import type { AimView } from './aim.ts';
import type { Weapon, WeaponName } from './catalog.ts';
import type { ModuleOption, Rack } from './modules/catalog.ts';

export type Factors = typeof PLAIN;

/** что стоит на оружии: место и название модуля */
export type Fitted = Record<string, string>;

/** оружие со всеми его модулями */
interface Assembled {
  factors: Factors;
  weapon: Weapon;
  view: AimView;
  parts: string[];
  /** на сколько сдвинуты детали вдоль ствола */
  moved: Record<string, number>;
  /** на сколько ближе обычного левая рука */
  handBack: number;
  points: Record<string, number[]>;
  /** ряды, которые сейчас ни на что не влияют */
  idle: string[];
  riders: string[];
  hand: string;
  magazine: string;
}

export type Modules = ReturnType<typeof createModules>;

/** climb: увод взгляда, kick: толчок оружия, cone: разброс в прицеле, hip: от бедра, sway: качание прицела, pace: скорость бега, reach: дальность полного урона. */
const PLAIN = { climb: 1, kick: 1, cone: 1, hip: 1, sway: 1, flash: 1, aimTime: 1, reload: 1, pace: 1, reach: 1 };

const optionOf = (rack: Rack, slot: string, name: string) => rack[slot].options.find((option) => option.name === name)!;

const standardOf = (name: WeaponName): Fitted => Object.fromEntries(Object.entries(RACKS[name]).map(([slot, { options }]) => [slot, options[0].name]));

/** Детали модулей, с которыми оружие находят. */
export const standardParts = (name: WeaponName) => Object.values(RACKS[name]).map(({ options: [first] }) => first).filter(({ part, replaces }) => part && !replaces).map(({ part }) => part!);

/** Магазин, с которым оружие находят. */
export const standardMagazine = (name: WeaponName) => RACKS[name].magazine.options[0].replaces ? RACKS[name].magazine.options[0].part! : 'magazine';

const assemble = (name: WeaponName, fitted: Fitted): Assembled => {
  const chosen = Object.entries(fitted).map(([slot, option]) => ({ slot, option: optionOf(RACKS[name], slot, option) }));
  const hidden = chosen.flatMap(({ option }) => option.hides ?? []);
  const working = chosen.filter(({ slot }) => !hidden.includes(slot));
  const options = working.map(({ option }) => option);
  const factors = { ...PLAIN };
  for (const option of options) for (const [factor, value] of Object.entries(option.factors ?? {})) factors[factor as keyof Factors] *= value;
  const moves: Record<string, number> = {};
  for (const option of options) for (const [slot, by] of Object.entries(option.moves ?? {})) moves[slot] = (moves[slot] ?? 0) + by;
  const swaps = Object.assign({}, ...options.map((option) => option.swaps)) as NonNullable<ModuleOption['swaps']>;
  const base = WEAPONS[name];
  const weapon: Weapon = Object.assign({}, base, ...options.map((option) => option.weapon));
  const view = Object.assign({}, VIEWS[name], ...options.map((option) => option.view), ...options.map(({ part }) => swaps[part!]?.view));
  const along = (point: number[], by = 0) => add(point, [0, 0, by]);
  const [near, far, least] = weapon.falloff;
  return {
    factors,
    weapon: {
      ...weapon,
      muzzle: along(weapon.muzzle, moves.muzzle),
      falloff: [near * factors.reach, far * factors.reach, least],
      climb: weapon.climb * factors.climb,
      flash: weapon.flash * factors.flash,
      reload: factors.reload === 1 ? weapon.reload : (how: { dry: boolean; count: number }) => atTempo(weapon.reload(how), factors.reload),
    },
    view: { ...view, time: view.time * factors.aimTime },
    parts: options.filter(({ part, replaces }) => part && !replaces).map(({ part }) => swaps[part!]?.part ?? part!),
    moved: Object.fromEntries(working.flatMap(({ slot, option: { part } }) => (part && (moves[slot] || moves[part]) ? [[part, (moves[slot] ?? 0) + (moves[part] ?? 0)]] : []))),
    idle: hidden,
    handBack: moves.grip ?? 0,
    points: Object.fromEntries(chosen.map(({ slot, option }) => [slot, along(option.at ?? RACKS[name][slot].at, moves[slot])])),
    riders: options.filter(({ rides }) => rides).map(({ part }) => part!),
    hand: options.find(({ hand }) => hand)?.hand ?? 'hand',
    magazine: options.find(({ replaces }) => replaces === 'magazine')?.part ?? 'magazine',
  };
};

/** Какие модули стоят на оружии игрока и что от этого меняется. */
export const createModules = () => {
  const fitted = Object.fromEntries(Object.keys(RACKS).map((name) => [name, standardOf(name as WeaponName)])) as Record<WeaponName, Fitted>;
  const built: Partial<Record<WeaponName, Assembled>> = {};

  const now = (name: WeaponName): Assembled => (built[name] ??= assemble(name, fitted[name]));

  return {
    rack: (name: WeaponName) => RACKS[name],
    fitted: (name: WeaponName) => fitted[name],
    /** Где на оружии стоит модуль каждого ряда. */
    points: (name: WeaponName) => now(name).points,
    weapon: (name: WeaponName) => now(name).weapon,
    view: (name: WeaponName) => now(name).view,
    factors: (name: WeaponName) => now(name).factors,
    /** Меняет модуль. false: такой уже стоит. */
    fit(name: WeaponName, slot: string, option: string) {
      if (fitted[name][slot] === option) return false;
      fitted[name][slot] = option;
      delete built[name];
      return true;
    },
    /** Найденное оружие всегда со штатными модулями. */
    reset(name: WeaponName) {
      fitted[name] = standardOf(name);
      delete built[name];
    },
    /** Деталь модели, которая стоит в шахте магазина. */
    magazine: (name: WeaponName) => now(name).magazine,
    /** Деталь левой руки: за рукоять она берётся иначе, чем за цевьё. */
    hand: (name: WeaponName) => now(name).hand,
    /** Детали остальных модулей. */
    parts: (name: WeaponName) => now(name).parts,
    /** Как сдвинуты детали и левая рука, если ствол другой длины. */
    moved: (name: WeaponName) => now(name).moved,
    handBack: (name: WeaponName) => now(name).handBack,
    idle: (name: WeaponName) => now(name).idle,
    /** Как называется то, что собрано. */
    title: (name: WeaponName) => buildTitle(name, fitted[name]),
    /** Из них те, что ездят с затвором. */
    riders: (name: WeaponName) => now(name).riders,
  };
};
