/** Снимает отпечатки обмеренных фасадов: кто чем владеет, сетки, мелочи улицы, места для лепнины. Кладёт в crates/city/tests/facades.json. */
import { readFileSync, writeFileSync } from 'node:fs';
import { voFit, voLayer } from '../../client/src/engine/worker/facades/layer.ts';
import { TileMeshBuilder, buildingRings } from '../../client/src/engine/worker/tiles/tile-geometry.ts';
import { createDice } from './lib/digest.ts';
import { createPrints } from './lib/prints.ts';
import type { Digest } from './lib/prints.ts';
import { openWorkerCity } from './lib/worker-city.ts';

const { buildings } = (await openWorkerCity()).workerCity;
const { record, prints } = createPrints();
const source = new URL('../../client/src/engine/worker/facades/', import.meta.url);
const rows: { host: number; tile: number; returns?: unknown; extra?: unknown }[] = JSON.parse(readFileSync(new URL('island.json', source)).toString());
const corners: { host: { id: number; tile: number }; low: { id: number; tile: number } | null; cap?: { id: number; tile: number } }[] =
  JSON.parse(readFileSync(new URL('center.json', source)).toString());
const tileOf = new Map(rows.map((row) => [row.host, row.tile]));
for (const row of corners) for (const wall of [row.host, row.low, row.cap]) if (wall) tileOf.set(wall.id, wall.tile);
const houses = [...tileOf.keys()].sort((a, b) => a - b);
const originOf = (tile: number) => [-15000 + (tile % 65) * 500, -17000 + Math.floor(tile / 65) * 500] as const;
const topOf = (house: number) => buildings.heightQuarters[house] / 4;

const printMesh = (digest: Digest, mesh: TileMeshBuilder) => {
  digest.numbers(mesh.voLod ?? []);
  const built = mesh.out([]);
  digest.number(+!!built);
  if (built) digest.numbers(built.positions).numbers(built.normals).numbers(built.colors).numbers(built.uvs).numbers(built.indices);
};
const printOwner = (digest: Digest, table: typeof buildings, house: number) => {
  const ring = buildingRings(house)[0];
  const whole = voLayer.owner(table, house, ring);
  digest.number(+!!whole).number(+!!whole?.house.stockRise);
  for (let edge = 0; edge < ring.length; edge += 2) {
    const part = voLayer.owner(table, house, ring, edge);
    digest.number(+!!whole?.edges.includes(edge)).number(+!!part).number(+!!part?.house.fit);
  }
};
const drawHouse = (mesh: TileMeshBuilder, house: number, seen = (_edge: number, _top: number) => {}) => {
  const ring = buildingRings(house)[0];
  const facade = voLayer.owner(buildings, house, ring);
  const [x, y] = originOf(tileOf.get(house)!);
  for (let edge = 0; facade && edge < ring.length; edge += 2) {
    const face = !facade.edges.includes(edge) ? null : facade.starts ? facade.starts.get(edge) : edge === facade.edges[0] ? facade : null;
    if (face) seen(edge / 2, voLayer.add(mesh, x, y, topOf(house), face));
  }
};

for (const house of houses)
  record(`house ${house}`, (digest) => {
    printOwner(digest, buildings, house);
    const mesh = new TileMeshBuilder();
    drawHouse(mesh, house, (edge, top) => digest.number(edge).number(top));
    printMesh(digest, mesh);
  });

record('strangers', (digest) => {
  for (let house = 0; house < buildings.count; house += 7) if (!tileOf.has(house)) printOwner(digest, buildings, house);
});

const detailed = [...new Set(rows.filter((row) => row.returns || row.extra).map((row) => row.tile))].sort((a, b) => a - b);
for (const tile of detailed)
  record(`close ${tile}`, (digest) => {
    const mesh = new TileMeshBuilder();
    voLayer.append(tile, buildings, mesh, ...originOf(tile));
    printMesh(digest, mesh);
  });

for (const tile of [...new Set(tileOf.values())].sort((a, b) => a - b).filter((_, i) => i % 5 == 0))
  record(`compact ${tile}`, (digest) => {
    const mesh = new TileMeshBuilder();
    const own = houses.filter((house) => tileOf.get(house) == tile);
    for (let i = 0; i < 40 && mesh.vertexCount <= 64500; i++) for (const house of own) drawHouse(mesh, house);
    voLayer.compact(tile, mesh);
    printMesh(digest, mesh);
  });

const KINDS = ['ironBalcony', 'straightPediment', 'triangularPediment', 'curvedPediment', 'windowSill', 'keystone', 'mascaron'];
record('trim', (digest) => {
  const dice = createDice(53);
  const busy = new Set<string>();
  for (const house of houses) {
    const ring = buildingRings(house)[0];
    for (let edge = 0; edge < ring.length; edge += 2) {
      const run = voLayer.owner(buildings, house, ring, edge);
      if (!run?.house.fit) continue;
      for (let i = 0; i < 60; i++) {
        const along = dice.between(-2, run.width + 2);
        const [floor, kind, width] = [dice.below(8) - 1, dice.below(7), dice.between(0.3, 3)];
        digest.number(busy.size);
        voFit(busy, run, [ring[edge], ring[edge + 1]], along, floor, KINDS[kind], width, (...place) => digest.numbers(place));
      }
    }
  }
});

// карта могла измениться: фасады с общей стеной должны пропасть вместе
const changes: [keyof typeof buildings, number, number][] = [
  ['heightQuarters', 64331, 1], ['heightQuarters', 64332, 1], ['flags', 64331, 1], ['style', 64332, 1],
  ['flags', 64469, 1], ['baseHeightQuarters', 64470, 1], ['style', 64470, 1], ['heightQuarters', 64471, 1], ['baseHeightQuarters', 64471, 1], ['flags', 64533, 2],
];
changes.forEach(([field, changed, step], i) =>
  record(`changed ${i}`, (digest) => {
    const column = (buildings[field] as Uint16Array).slice();
    column[changed] += step;
    const table = { ...buildings, [field]: column } as typeof buildings;
    for (const house of houses.filter((house) => house > 64320 && house < 64540)) printOwner(digest, table, house);
  }));

writeFileSync(new URL('../crates/city/tests/facades.json', import.meta.url), JSON.stringify(prints, null, 1) + '\n');
console.log(`домов: ${houses.length}, отпечатков: ${Object.keys(prints).length}`);
