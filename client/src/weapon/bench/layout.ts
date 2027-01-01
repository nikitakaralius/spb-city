import type { Rack } from '../modules/catalog.ts';
import type { Size } from '../projection.ts';

/** плитка модуля на крестовине */
export interface Tile {
  slot: string;
  option: string;
  x: number;
  y: number;
}

const TILE = { width: 128, height: 76 };
const GAP = 8;
const SPREAD = { across: 0.38, up: 0.34 };
const FARTHEST = { across: 560, up: 300 };
/** Ближе к середине ничего не выбрано: можно отвести курсор и передумать. */
const DEAD_ZONE = 60;

export { TILE };

/** На маленьком экране плитки меньше. */
export const scaleFor = ({ width, height }: Size) => Math.min(1, width / 1000, height / 640);

/** Крестовина вокруг оружия: вверху и внизу модули в ряд, по бокам столбиком, ещё один ряд в нижнем левом углу. Точки считаются от середины экрана. */
export const layOut = (rack: Rack, screen: Size): Tile[] => {
  const scale = scaleFor(screen);
  const across = Math.min(screen.width * SPREAD.across, FARTHEST.across);
  const up = Math.min(screen.height * SPREAD.up, FARTHEST.up);
  const arms = { up: [0, -up], down: [0, up], left: [-across, 0], right: [across, 0], corner: [-across, up] };
  return Object.entries(rack).flatMap(([slot, { side, options }]) => {
    const [x, y] = arms[side];
    const row = side !== 'left' && side !== 'right';
    return options.map(({ name }, i: number) => {
      const step = (side === 'corner' ? i : i - (options.length - 1) / 2) * ((row ? TILE.width : TILE.height) + GAP) * scale;
      return { slot, option: name, x: x + (row ? step : 0), y: y + (row ? 0 : step) };
    });
  });
};

/** Плитка, к которой ближе всего курсор. */
export const nearestTile = <One extends Tile>(tiles: One[], [x, y]: number[]) => {
  if (Math.hypot(x, y) < DEAD_ZONE) return null;
  const away = (tile: One) => Math.hypot(tile.x - x, tile.y - y);
  return tiles.reduce<One | null>((best, tile) => (!best || away(tile) < away(best) ? tile : best), null);
};
