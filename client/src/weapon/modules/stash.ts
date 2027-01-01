import { RACKS } from './catalog.ts';
import type { WeaponName } from '../catalog.ts';
import type { Module } from '../../net/protocol.ts';

/** options: какие модули крестовины открывает находка, на разном оружии они называются по-разному. title: подпись */
interface FindKind {
  title: string;
  options: string[];
}

export const FINDS = {
  dot: { title: 'Коллиматор', options: ['collimator', 'reflex'] },
  holographic: { title: 'Голографический', options: ['holographic'] },
  magnifier: { title: 'Оптика ×3', options: ['magnifier'] },
  scope: { title: 'Снайперский', options: ['scope', 'heavyScope'] },
  suppressor: { title: 'Глушитель', options: ['suppressor'] },
  compensator: { title: 'Компенсатор', options: ['compensator', 'choke'] },
  vertical: { title: 'Рукоять', options: ['vertical', 'bipod'] },
  angled: { title: 'Угловая рукоять', options: ['angled'] },
  pointer: { title: 'Лазер', options: ['pointer'] },
  standard: { title: 'Средний магазин', options: ['standard', 'carrier'] },
  long: { title: 'Большой магазин', options: ['long'] },
  light: { title: 'Лёгкое цевьё', options: ['light'] },
  compact: { title: 'Набор ПП', options: ['compact', 'pdw', 'bare', 'small', 'auto'] },
  marksman: { title: 'Набор снайпера', options: ['marksman', 'steady', 'heavy', 'slug'] },
  drum: { title: 'Барабан', options: ['drum'] },
} satisfies Record<Module, FindKind>;

export type FindName = Module;

export type Stash = ReturnType<typeof createStash>;

/** Меняют характер оружия, поэтому сами не встают. */
const CHOSEN = new Set<FindName | undefined>(['long', 'compact', 'marksman', 'drum']);

const NAMES = Object.keys(FINDS) as FindName[];

const findOf = (option: string) => NAMES.find((find) => (FINDS[find].options as string[]).includes(option));

const suits = (name: WeaponName, find: FindName) => Object.values(RACKS[name]).some(({ options: [, ...others] }) => others.some((option) => findOf(option.name) === find));

/**
 * Найденные модули. Находка остаётся до конца боя и годится на любое оружие, даже если его пока нет.
 * all: искать ничего не надо, доступно всё.
 */
export const createStash = ({ all = false } = {}) => {
  const found = new Set<FindName>();
  const fresh = new Set<FindName>();

  const add = (find: FindName) => [found, fresh].forEach((finds) => finds.add(find));

  const has = (name: WeaponName, slot: string, option: string) => {
    if (all || RACKS[name][slot].options[0].name === option) return true;
    const find = findOf(option);
    return find !== undefined && found.has(find);
  };

  return {
    has,
    add,
    /** Всё найденное. */
    found: () => [...found],
    /** Есть ли для оружия находка, которую игрок ещё не видел в крестовине. */
    hasNews: (name: WeaponName) => [...fresh].some((find) => suits(name, find)),
    look(name: WeaponName) {
      for (const find of fresh) if (suits(name, find)) fresh.delete(find);
    },
    /** Чем занять пустые места оружия: место и модуль. Большой магазин сам не встаёт: за него платят скоростью, а снять его с телефона нечем. */
    spare: (name: WeaponName, fitted: Record<string, string>) =>
      Object.entries(RACKS[name]).flatMap(([slot, { options: [standard, ...others] }]) => {
        const option = fitted[slot] === standard.name && others.find((other) => !CHOSEN.has(findOf(other.name)) && has(name, slot, other.name));
        return option ? [[slot, option.name]] : [];
      }),
    reset() {
      found.clear();
      fresh.clear();
    },
  };
};
