/** Снимает отпечатки деревьев, кустов и посадок: node --import ./client/scripts/wgsl-hook.ts game/tools/greenery-reference.ts */
import { readFileSync, writeFileSync } from 'node:fs';
import { buildTreeGeometry, pickTreeSpecies } from '../../client/src/engine/page/props/trees.ts';
import { buildPlantGeometry, scatterPlants } from '../../client/src/engine/page/props/plants.ts';
import { forEachTrellisSection } from '../../client/src/engine/page/places/summer-garden.ts';
import { decodeCity } from '../../client/src/engine/shared/city/decode.ts';
import { CITY_MIN_X, CITY_MIN_Y, TILE_COLUMNS, TILE_SIZE } from '../../client/src/engine/shared/city/grid.ts';
import { createDice, createDigest } from './lib/digest.ts';

const client = new URL('../../client/', import.meta.url);
const pack = new Uint8Array(Buffer.concat(['data/city.bin', 'data/roads/routes.json'].map((file) => readFileSync(new URL(file, client)))));
const city = decodeCity(pack, false);
const digest = (values: ArrayLike<number>) => createDigest().numbers(values).hex;

/** число вершин, отпечатки мест, нормалей, цветов, сдвигов и обоих списков индексов */
const print = (full: any, lite?: any) => {
  const { position, normal, color, aX } = full.attributes;
  return [position.count, ...[position, normal, color, aX].map(({ array }: any) => digest(array)), digest(full.index.array), digest(lite?.index.array ?? [])];
};

const trees = [0, 1, 2, 3, 4, 5].map((species) => {
  const { g, boundingSphere, branches } = buildTreeGeometry(species);
  const branchNumbers = branches.flatMap(({ points, r }) => [...points.flatMap(({ x, y, z }) => [x, y, z]), r]);
  return { mesh: print(g[0], g[1]), sphere: boundingSphere, branches: [branches.length, digest(branchNumbers)] };
});
const plants = [6, 7, 8, 9].map((kind) => print(buildPlantGeometry(kind)));

const dice = createDice(7);
const picks = Array.from({ length: 5000 }, () =>
  pickTreeSpecies(dice.between(0, 20), dice.unit(), dice.between(-9000, 9000), dice.between(-9000, 9000)));

const sections: number[] = [];
forEachTrellisSection((...numbers) => sections.push(...numbers));

/** газоны полосами наискосок: есть и края, и середины */
const isLawn = (x: number, y: number) => (Math.floor((x + y * 0.3) / 23) + Math.floor((y - x * 0.2) / 31)) % 3 ? 1 : 0;
const scattered: Record<string, unknown> = {};
for (const [x, y] of [[0, 0], [1000, 700], [-700, 300], [1500, -600], [2400, -900], [600, -1700], [4200, 900], [300, -9700], [-4300, 800]]) {
  const tileIndex = Math.floor((x - CITY_MIN_X) / TILE_SIZE) + Math.floor((y - CITY_MIN_Y) / TILE_SIZE) * TILE_COLUMNS;
  const originX = CITY_MIN_X + (tileIndex % TILE_COLUMNS) * TILE_SIZE;
  const originY = CITY_MIN_Y + Math.floor(tileIndex / TILE_COLUMNS) * TILE_SIZE;
  const treeCount = 300;
  const placements = new Float32Array(Array.from({ length: treeCount }, () => [dice.between(0, 500), 0.02, dice.between(-500, 0), 0]).flat());
  const vases = new Float32Array(Array.from({ length: 5 }, () => [dice.between(0, 500), dice.between(-500, 0), dice.between(0.5, 1), 0.4, dice.unit()]).flat());
  const list = scatterPlants({ city, tileIndex, originX, originY, tileSize: TILE_SIZE, lawn: isLawn, trees: placements, vases });
  const counts = [6, 7, 8, 9].map((kind) => list.filter((_, i) => i % 6 == 0 && list[i] == kind).length);
  scattered[tileIndex] = [counts, digest(list)];
}

const result = { trees, plants, picks: digest(picks), sections: [sections.length / 4, digest(sections)], scattered };
writeFileSync(new URL('../crates/world/tests/greenery.json', import.meta.url), `${JSON.stringify(result, null, 1)}\n`);
console.log(JSON.stringify(result));
