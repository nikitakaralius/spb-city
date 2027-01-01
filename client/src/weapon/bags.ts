import { createGlow, ORANGE } from './crates/glow.ts';
import { createLayer } from './crates/layer.ts';
import { buildBag } from './models/bag.ts';
import { exchange, isEmpty } from './pack.ts';
import type { DrawKit } from '../world/instances.ts';
import type { Pack, Weapon } from '../net/protocol.ts';

/** рюкзак погибшего и что в нём осталось */
export interface LyingBag {
  number: number;
  pack: Pack;
  x: number;
  y: number;
  height: number;
}

export type Bags = ReturnType<typeof createBags>;

const LIMIT = 40;
const TURN = 2.4;

/** Рюкзаки погибших, в которых ещё что-то есть. */
export const createBags = () => {
  const lying = new Map<number, LyingBag>();
  const { show: showClosed } = createLayer(() => buildBag(), LIMIT);
  const { show: showOpen } = createLayer(() => buildBag({ open: true }), 1);
  const showGlow = createGlow(LIMIT);
  return {
    all: () => [...lying.values()],
    /** Знакомый рюкзак остаётся на месте, меняется только то, что в нём. */
    add(bag: LyingBag) {
      const known = lying.get(bag.number);
      if (isEmpty(bag.pack)) lying.delete(bag.number);
      else if (known) known.pack = bag.pack;
      else lying.set(bag.number, bag);
    },
    get: (number: number) => lying.get(number),
    /** Из рюкзака забрали got и оставили в нём оружие left. Пустой исчезает. */
    lift(number: number, got: Pack, left: Weapon = 'empty') {
      const bag = lying.get(number);
      if (!bag) return;
      const pack = exchange(bag.pack, got, left);
      if (isEmpty(pack)) lying.delete(number);
      else lying.set(number, Object.assign(bag, { pack }));
    },
    reset: () => lying.clear(),
    /** opened: какой рюкзак обыскивают, isUseful: светится ли он, то есть есть ли в нём нужное игроку. */
    draw(kit: DrawKit, { opened = null, isUseful = () => true }: { opened?: LyingBag | null; isUseful?: (bag: LyingBag) => boolean } = {}) {
      const bags = [...lying.values()].slice(-LIMIT);
      const laid = (some: LyingBag[]) => some.map((bag) => ({ ...bag, yaw: bag.number * TURN, size: 1 }));
      showClosed(kit, laid(bags.filter((bag) => bag !== opened)));
      showOpen(kit, laid(bags.filter((bag) => bag === opened)));
      showGlow(kit, bags.filter(isUseful).map((bag) => ({ ...bag, color: ORANGE })));
    },
  };
};
