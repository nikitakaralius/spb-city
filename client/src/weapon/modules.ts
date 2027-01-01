import { VIEWS } from './aim.ts';
import { WEAPONS } from './catalog.ts';
import { RACKS } from './modules/catalog.ts';
import { atTempo } from './reload/plan.ts';
import type { AimView } from './aim.ts';
import type { Weapon, WeaponName } from './catalog.ts';
import type { Rack } from './modules/catalog.ts';

export type Factors = typeof PLAIN;

/** что стоит на оружии: место и название модуля */
export type Fitted = Record<string, string>;

/** оружие со всеми его модулями */
interface Assembled {
  factors: Factors;
  weapon: Weapon;
  view: AimView;
  parts: string[];
  riders: string[];
  hand: string;
  magazine: string;
}

export type Modules = ReturnType<typeof createModules>;

/** climb: увод взгляда, kick: толчок оружия, cone: разброс в прицеле, hip: от бедра, sway: качание прицела, pace: скорость бега. */
const PLAIN = { climb: 1, kick: 1, cone: 1, hip: 1, sway: 1, flash: 1, aimTime: 1, reload: 1, pace: 1 };

const optionOf = (rack: Rack, slot: string, name: string) => rack[slot].options.find((option) => option.name === name)!;

const standardOf = (name: WeaponName): Fitted => Object.fromEntries(Object.entries(RACKS[name]).map(([slot, { options }]) => [slot, options[0].name]));

/** Детали модулей, с которыми оружие находят. */
export const standardParts = (name: WeaponName) => Object.values(RACKS[name]).map(({ options: [first] }) => first).filter(({ part, replaces }) => part && !replaces).map(({ part }) => part!);

/** Магазин, с которым оружие находят. */
export const standardMagazine = (name: WeaponName) => RACKS[name].magazine.options[0].replaces ? RACKS[name].magazine.options[0].part! : 'magazine';

const assemble = (name: WeaponName, fitted: Fitted): Assembled => {
  const options = Object.entries(fitted).map(([slot, chosen]) => optionOf(RACKS[name], slot, chosen));
  const factors = { ...PLAIN };
  for (const option of options) for (const [factor, value] of Object.entries(option.factors ?? {})) factors[factor as keyof Factors] *= value;
  const base = WEAPONS[name];
  const weapon = Object.assign({}, base, ...options.map((option) => option.weapon));
  const view = Object.assign({}, VIEWS[name], ...options.map((option) => option.view));
  return {
    factors,
    weapon: {
      ...weapon,
      climb: weapon.climb * factors.climb,
      flash: weapon.flash * factors.flash,
      reload: factors.reload === 1 ? base.reload : (how: { dry: boolean; count: number }) => atTempo(base.reload(how), factors.reload),
    },
    view: { ...view, time: view.time * factors.aimTime },
    parts: options.filter(({ part, replaces }) => part && !replaces).map(({ part }) => part!),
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
    points: (name: WeaponName) => Object.fromEntries(Object.entries(RACKS[name]).map(([slot, { at }]) => [slot, optionOf(RACKS[name], slot, fitted[name][slot]).at ?? at])),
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
    /** Из них те, что ездят с затвором. */
    riders: (name: WeaponName) => now(name).riders,
  };
};
