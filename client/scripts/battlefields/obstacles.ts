import { readFileSync } from 'node:fs';

import { packedMetroData } from '../../src/engine/page/traffic/metro.ts';
import { TILE_SIZE, tileIndexAt } from '../../src/engine/shared/city/grid.ts';
import { startWorker } from '../worker-in-node.ts';
import type { Arena } from './arenas.ts';

/** Преграды, которые в браузере строит воркер: в карте города их нет. */
export interface Obstacles {
  outlines: number[][];
  walls: number[][];
  tiles: ObstacleTile[];
}

export interface ObstacleTile {
  tile: number;
  origin: number[];
  /** по пять чисел: два конца и верх */
  fences: number[];
  /** по четыре числа: место от угла плитки, поворот и вид машины */
  cars: number[];
}

/** Просьбы страницы к воркеру: их же проверяют тесты движка. */
const REQUESTS = 'tests/engine/requests/';
const FAR_SOURCES = [2, 3, 4, 5];
/** Боты ходят и немного за краем поля боя. */
const SPARE = 100;

const root = new URL('../../', import.meta.url);
const read = (path: string) => readFileSync(new URL(path, root));
const request = (name: string) => JSON.parse(read(`${REQUESTS}${name}.json`).toString('utf8'));
const round = (value: number) => Math.round(value * 100) / 100;

const openWorker = async () => {
  const worker = await startWorker(root);
  const raw = new Uint8Array(Buffer.concat([read('data/city.bin'), read('data/roads/routes.json')])).buffer;
  worker.send({ ...request('city'), raw, sub: packedMetroData });
  await worker.settle((answers) => answers.length > 0);
  return worker;
};

/** Плитки города, на которые попадает хотя бы одно из этих мест. */
export const tilesUnder = (arenas: Arena[]) => {
  const tiles = new Set<number>();
  for (const { x, y, radius } of arenas) {
    const reach = radius + SPARE;
    for (let dx = -reach; dx < reach + TILE_SIZE; dx += TILE_SIZE)
      for (let dy = -reach; dy < reach + TILE_SIZE; dy += TILE_SIZE)
        tiles.add(tileIndexAt(x + Math.min(dx, reach), y + Math.min(dy, reach)));
  }
  return [...tiles].filter((tile) => tile >= 0).sort((a, b) => a - b);
};

/** Заборы и машины у тротуара на этих плитках. */
export const bakeTiles = async (indexes: number[]): Promise<ObstacleTile[]> => {
  const worker = await openWorker();
  const tiles: ObstacleTile[] = [];
  for (const tileIndex of indexes) {
    for (const kind of [0, 1]) worker.send({ tileIndex, kind });
    const answers = await worker.settle((all) => all.length === 2);
    const [far, near] = [0, 1].map((kind) => answers.find((answer) => answer.kind === kind)!);
    tiles.push({
      tile: tileIndex,
      origin: [near.originX as number, near.originY as number],
      fences: Array.from(far.fences as Float32Array, round),
      cars: Array.from(near.park as Float32Array, (value, i) => (i % 4 === 2 ? Math.round(value * 1e4) / 1e4 : round(value))),
    });
  }
  return tiles;
};

/** Стены памятников. outlines: замкнутые, по ним видно, что точка внутри. */
export const bakeLandmarks = async (): Promise<Omit<Obstacles, 'tiles'>> => {
  const worker = await openWorker();
  const about = { ...request('landmarks'), sub: packedMetroData };
  const walls: number[][] = [];
  let outlines: number[][] = [];
  for (const far of [0, ...FAR_SOURCES]) {
    worker.send({ landmarkRequest: far ? { ...about, far } : about });
    for (const { solids, landmarkSegments } of await worker.settle((all) => all.some((answer) => 'end' in answer || 'near' in answer))) {
      if (solids) {
        const [first, ...others] = solids as number[][][];
        outlines = first;
        walls.push(...first, ...others.flatMap((list) => list ?? []));
      }
      if (landmarkSegments) walls.push(...(landmarkSegments as number[][]));
    }
  }
  const tidy = (list: number[][]) => list.map((wall) => wall.map(round));
  return { outlines: tidy(outlines), walls: tidy(walls) };
};
