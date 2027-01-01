import { clamp } from '../shared/math.ts';
import { nearestTile } from './bench/layout.ts';
import { createBenchMotion, HAND } from './bench/motion.ts';
import { createBenchScreen } from './bench/screen.ts';
import { lensFor, pointOn } from './projection.ts';
import type { WeaponName } from './catalog.ts';
import type { MeshParts } from './models/unpack.ts';
import type { Modules } from './modules.ts';
import type { Held } from './projection.ts';

interface BenchParts {
  modules: Pick<Modules, 'rack' | 'points' | 'fitted' | 'title' | 'idle'>;
  meshes: (name: WeaponName) => MeshParts;
  /** найден ли модуль */
  has: (name: WeaponName, slot: string, option: string) => boolean;
  onOpen: (name: WeaponName) => void;
  onFit: (name: WeaponName, slot: string, option: string) => void;
}

export type Bench = ReturnType<typeof createBench>;

const HOLD = 260;

/**
 * Осмотр оружия: игрок держит клавишу, оружие поворачивается вполоборота, вокруг крестовина с модулями.
 * Мышь водит курсор, нажатие ставит модуль. Короткое нажатие клавиши оставляет крестовину открытой.
 * onFit(name, slot, option) ставит модуль и отвечает, поставлен ли он.
 */
export const createBench = ({ modules, meshes, has, onOpen, onFit }: BenchParts) => {
  const screen = createBenchScreen(meshes);
  const motion = createBenchMotion();
  let [name, pointer, pressedAt]: [WeaponName | null, number[], number] = [null, [0, 0], 0];

  const near = () => nearestTile(screen.tiles, pointer);

  const close = () => {
    if (!name) return;
    name = null;
    screen.close();
  };

  const open = (weapon: WeaponName) => {
    [name, pointer] = [weapon, [0, 0]];
    screen.open(weapon, modules.rack(weapon), (slot, option) => has(weapon, slot, option));
    onOpen(weapon);
  };

  addEventListener('pointermove', ({ movementX, movementY }) => {
    if (!name) return;
    const [across, up] = [innerWidth / 2, innerHeight / 2];
    pointer = [clamp(pointer[0] + movementX, -across, across), clamp(pointer[1] + movementY, -up, up)];
  });

  /** Точка оружия на экране, от его середины. */
  const seen = (held: Held, point: number[]) => {
    const lens = lensFor({ width: innerWidth, height: innerHeight });
    const [x, y, z] = pointOn(held, point);
    return [((x * lens[0]) / -z) * (innerWidth / 2), ((-y * lens[1]) / -z) * (innerHeight / 2)];
  };

  return {
    get open() {
      return Boolean(name);
    },
    close,
    press(weapon: WeaponName, now: number) {
      pressedAt = now;
      if (name) close();
      else open(weapon);
    },
    /** Клавишу держали: отпустили и осмотр закончен. */
    lift: (now: number) => now - pressedAt > HOLD && close(),
    /** Ставит модуль под курсором. */
    choose() {
      const tile = near();
      if (tile) onFit(name!, tile.slot, tile.option);
    },
    step: (dt: number) => motion.step(dt, Boolean(name), [pointer[0] / (innerWidth / 2), pointer[1] / (innerHeight / 2)]),
    /** Место оружия: carried, пока его не осматривают. */
    place: motion.place,
    hand: HAND,
    show(held: Held) {
      if (!name) return;
      const points = Object.fromEntries(Object.entries(modules.points(name)).map(([slot, at]) => [slot, seen(held, at)]));
      screen.show({ pointer, near: near(), fitted: modules.fitted(name), points, title: modules.title(name), idle: modules.idle(name) });
    },
  };
};
