import { RACKS } from './catalog.ts';
import type { WeaponName } from '../catalog.ts';
import type { Module } from '../../net/protocol.ts';

/** options: какой модуль крестовины открывает находка: на одном оружии всегда один, на разном они называются по-разному. title: подпись */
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
  compact: { title: 'Короткий ствол', options: ['compact'] },
  marksman: { title: 'Длинный ствол', options: ['marksman'] },
  silent: { title: 'Тихий ствол M4', options: ['silent'] },
  folding: { title: 'Складной приклад', options: ['pdw'] },
  steady: { title: 'Тяжёлый приклад', options: ['steady'] },
  drum: { title: 'Барабан', options: ['drum'] },
  small: { title: 'Лёгкий патрон', options: ['small', 'auto'] },
  heavy: { title: 'Тяжёлый патрон', options: ['heavy', 'slug'] },
} satisfies Record<Module, FindKind>;

export type FindName = Module;

export type Stash = ReturnType<typeof createStash>;

/** Меняют характер оружия, поэтому сами не встают. */
const CHOSEN = new Set<FindName | undefined>(['long', 'compact', 'marksman', 'silent', 'folding', 'steady', 'drum', 'small', 'heavy']);

/** Снять лишнее можно и без находок. */
const FREE = 'bare';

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
    if (all || option === FREE || RACKS[name][slot].options[0].name === option) return true;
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
        const option = fitted[slot] === standard.name && others.find((other) => other.name !== FREE && !CHOSEN.has(findOf(other.name)) && has(name, slot, other.name));
        return option ? [[slot, option.name]] : [];
      }),
    reset() {
      found.clear();
      fresh.clear();
    },
  };
};
