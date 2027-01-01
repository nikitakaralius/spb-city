import { clamp } from '../shared/math.ts';
import { armsIn, BATTLE, CITY, keyOf, MEDKIT, MODULE } from './crates/grid.ts';
import { BLUE, createGlow, GREEN, YELLOW } from './crates/glow.ts';
import { createLayer } from './crates/layer.ts';
import { exchange, isEmpty, mainOf, NOTHING } from './pack.ts';
import type { Game } from '../engine/page/boot/startup/game-object.ts';
import type { DrawKit } from '../world/instances.ts';
import type { Pack, Stock, Weapon } from '../net/protocol.ts';
import type { Cell, Crate, CrateKind, PackedCrate } from './crates/grid.ts';

export type Crates = ReturnType<typeof createCrates>;

const COLORS: Record<string, number[]> = { [MEDKIT]: GREEN, [MODULE]: BLUE };
const REMEMBERED = 400;
const GROWTH = 330;

/** around: сколько клеток видно в каждую сторону. visible: дальше этого ящик слишком мал, чтобы рисовать его целиком. */
const RULES = {
  city: { grid: CITY, around: 2, visible: Infinity, glow: false },
  battle: { grid: BATTLE, around: 5, visible: 100, glow: true },
};

/** Есть ли у ящика список вещей: такие только в бою. */
export const isPacked = (crate: Crate): crate is PackedCrate => 'pack' in crate;

/**
 * Ящики с оружием: у каждого своя клетка города. В городе открытый пустует, пока не выйдет срок.
 * В бою что лежит в ящиках, говорит сервер, вещи забирают по одной, и пустой ящик пропадает.
 */
export const createCrates = (game: Game, meshes: Record<string, () => number[]>, { battle = false } = {}) => {
  const { grid, around, visible, glow } = RULES[battle ? 'battle' : 'city'];
  const limit = (around * 2 + 1) ** 2;
  const layers = Object.entries(meshes).map(([weapon, createMesh]) => ({ weapon, ...createLayer(createMesh, limit) }));
  const showGlow = glow && createGlow(limit);
  const known = new Map<string, Crate | null>();
  const emptyUntil = new Map<string, number>();
  const stocks = new Map<string, Stock>();
  let cells: Cell[] = [];
  let center = '';
  let near: Crate[] = [];
  let time = 0;

  const isFull = (cell: Cell) => (battle ? !isEmpty(stocks.get(keyOf(cell))?.pack ?? NOTHING) : (emptyUntil.get(keyOf(cell)) ?? 0) <= time);
  const distance = ({ x, y }: { x: number; y: number }) => Math.hypot(x - game.player.x, y - game.player.y);

  const create = (cell: Cell): Crate | null => {
    const stock = stocks.get(keyOf(cell));
    if (battle && !stock) return null;
    const place = grid.placeCrate(game, cell);
    if (!stock) return place && { ...place, weapon: armsIn(cell) };
    const { number, pack } = stock;
    return place && { ...place, number, pack, weapon: mainOf(pack) } as PackedCrate;
  };

  const at = (cell: Cell) => {
    const key = keyOf(cell);
    if (!known.has(key)) known.set(key, create(cell));
    return known.get(key);
  };

  const stockOf = (number: number) => [...stocks.values()].find((stock) => stock.number === number);

  const sizeOf = (crate: Crate) => clamp((time - (emptyUntil.get(keyOf(crate)) ?? -GROWTH)) / GROWTH, 0.05, 1);

  const lookAround = () => {
    const here = keyOf(grid.cellAt(game.player.x, game.player.y));
    if (here === center) return;
    center = here;
    cells = grid.cellsAround(game.player.x, game.player.y, around);
    if (known.size <= REMEMBERED) return;
    const needed = new Set(cells.map(keyOf));
    for (const key of known.keys()) if (!needed.has(key)) known.delete(key);
  };

  const settle = () => {
    known.clear();
    near = [];
  };

  return {
    /** Поиск места дорогой, поэтому за кадр добавляется не больше одной клетки. */
    step(now: number) {
      time = now;
      lookAround();
      const fresh = cells.find((cell) => !known.has(keyOf(cell)));
      if (fresh) at(fresh);
      near = cells.map((cell) => known.get(keyOf(cell))).filter((crate) => crate && isFull(crate)) as Crate[];
    },
    all: () => near,
    at,
    isFull,
    distance,
    nearest: (suits: (crate: Crate) => boolean = () => true) => near.filter(suits).reduce<Crate | null>((best, crate) => (!best || distance(crate) < distance(best) ? crate : best), null),
    open(cell: Cell, wait: number) {
      emptyUntil.set(keyOf(cell), time + wait);
      near = near.filter(isFull);
    },
    /** Что где лежит в этом бою. */
    fill(list: readonly Stock[]) {
      stocks.clear();
      for (const stock of list) stocks.set(keyOf(stock.cell), { ...stock });
      settle();
    },
    /** Ящик боя с этим номером, если в нём ещё что-то есть и он рядом. */
    get: (number: number) => near.filter(isPacked).find((crate) => crate.number === number),
    /** Из ящика боя забрали got и оставили в нём оружие left. false: такого ящика нет. */
    lift(number: number, got: Pack, left: Weapon = 'empty') {
      const stock = stockOf(number);
      if (!stock) return false;
      stock.pack = exchange(stock.pack, got, left);
      const crate = known.get(keyOf(stock.cell));
      if (crate) Object.assign(crate, { pack: stock.pack, weapon: mainOf(stock.pack) });
      near = near.filter(isFull);
      return true;
    },
    /** Искать места заново: дома дальних кварталов грузятся не сразу, а стоять ящики должны у всех одинаково. */
    settle,
    /** Все ящики города снова полны, ящиков боя ещё нет. */
    reset() {
      emptyUntil.clear();
      stocks.clear();
      settle();
    },
    /** shown false: ящиков пока нет, например идёт сбор, и их сетки готовятся по одной за кадр, чтобы полёт не дёргался. usefulIn: что в ящике нужно игроку, таким цветом он и светится. */
    draw(kit: DrawKit, { shown = true, usefulIn = ({ weapon }) => weapon }: { shown?: boolean; usefulIn?: (crate: Crate) => CrateKind | null } = {}) {
      if (battle && !shown) layers.some(({ prepare }) => prepare(kit));
      const seen = shown ? near : [];
      const sized = seen.filter((crate) => distance(crate) < visible).map((crate) => ({ ...crate, size: sizeOf(crate) }));
      for (const { weapon, show } of layers) show(kit, sized.filter((crate) => crate.weapon === weapon));
      if (!showGlow) return;
      showGlow(kit, seen.flatMap((crate) => {
        const kind = usefulIn(crate);
        return kind ? [{ ...crate, color: COLORS[kind] ?? YELLOW }] : [];
      }));
    },
  };
};
