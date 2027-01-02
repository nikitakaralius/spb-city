/** Снимает отпечатки всего разобранного города по частям. Кладёт в crates/shared/tests/city.json. */
import { readFileSync, writeFileSync } from 'node:fs';
import { decodeCity } from '../../client/src/engine/shared/city/decode.ts';
import type { Road } from '../../client/src/engine/shared/city/decode/roads-and-water.ts';
import { patchDistrictBuilding } from '../../client/src/engine/shared/city/district-data.ts';
import { flattenWrongBuildings } from '../../client/src/engine/shared/city/flattened-buildings.ts';
import { tileIndexAt } from '../../client/src/engine/shared/city/grid.ts';
import { createDice, createDigest } from './lib/digest.ts';

const client = new URL('../../client/', import.meta.url);
const pack = new Uint8Array(Buffer.concat(['data/city.bin', 'data/roads/routes.json'].map((file) => readFileSync(new URL(file, client)))));

const city = decodeCity(pack, true);
const paged = decodeCity(pack, false);
city.buildings.name = paged.buildings.name;

const prints: Record<string, string> = {};
type Digest = ReturnType<typeof createDigest>;
const record = (name: string, run: (digest: Digest) => void) => {
  const digest = createDigest();
  run(digest);
  prints[name] = digest.hex;
};
const flag = (value: unknown) => +!!value;
const optional = (value: number | null | undefined) => (value == null ? [] : [value]);

const recordBuildings = (suffix: string) => {
  const b = city.buildings;
  const columns = {
    heightQuarters: b.heightQuarters, baseHeightQuarters: b.baseHeightQuarters, style: b.style, wallColor: b.wallColorIndex, roofColor: b.roofColorIndex,
    roofShape: b.roofShape, roofHeightQuarters: b.roofHeightQuarters, flags: b.flags, pointX: b.pointX, pointY: b.pointY, firstRing: b.firstRing, ring: b.ring,
    noShops: b.noShops, street: b.street, houseNumber: b.houseNumberIndex, seed: b.seed,
  };
  for (const [name, column] of Object.entries(columns)) record(`buildings.${name}${suffix}`, (digest) => digest.numbers(column));
  if (suffix) return;
  record('buildings.tiles', (digest) => b.firstInTile.forEach((first, tile) => digest.numbers(b.countInTile[tile] ? [first, first + b.countInTile[tile]] : [0, 0])));
  record('buildings.arches', (digest) => b.arch.forEach((arches, building) => digest.number(building).numbers(arches.flat())));
  record('buildings.name', (digest) => b.name!.forEach((name, building) => digest.numbers([building, name])));
};

const describeRoad = (digest: Digest, road: Road) => {
  digest.numbers([road.index, road.roadClass, flag(road.isBridge), flag(road.isOneWay), flag(road.isOverWater), road.w, road.laneCount, road.nameIndex]);
  digest.numbers(road.points).numbers(road.z ?? []);
  digest.numbers([road.peakHeight ?? 0, road.trackLift ?? 0, road.maxSidewalkOffset ?? 0, flag(road.dry), flag(road.own), road.in ?? 0, flag(road.wide), flag(road.isShortNetwork)]);
  digest.numbers((road.bord ?? []).flat());
  const last = road.points.length / 2 - 1;
  for (const key of Object.keys(road.joins ?? {})) if (+key !== 0 && +key !== last) throw new Error(`стык не на конце: дорога ${road.index}`);
  digest.numbers(road.joins?.[0] ?? []).numbers(road.joins?.[last] ?? []);
};

const describeRules = (digest: Digest, { rules, controls }: Road) => {
  digest.number(flag(rules));
  if (rules) {
    digest.number(rules.id).numbers(optional(rules.direction)).numbers(rules.forward == null ? [] : [rules.forward, rules.backward!]);
    digest.text(rules.turnForward ?? '').text(rules.turnBackward ?? '');
    digest.numbers([rules.psvForward, rules.psvBackward, flag(rules.allowForward), flag(rules.allowBackward)]);
    for (const node of rules.nodes) {
      digest.numbers([node.x, node.y, node.id, node.oneWay, node.noEntry]).numbers(optional(node.setback));
      for (const { d, restriction, to } of node.restrictions) digest.number(d).text(restriction).numbers(optional(to));
    }
    const lines = rules.lines;
    digest.number(flag(lines));
    if (lines) {
      digest.numbers(lines.f ?? [-1]).numbers(lines.b ?? [-1]).text(lines.center ?? '');
      digest.numbers([flag(lines.unmarked), flag(lines.approach), flag(lines.innerEdge), flag(lines.partialPair)]).numbers(optional(lines.inset));
      digest.numbers(Object.entries(lines.gaps ?? {}).sort((a, b) => +a[0] - +b[0]).flatMap(([node, gap]) => [+node, gap]));
      digest.numbers((lines.seams ?? []).flat().map(Number));
    }
  }
  digest.numbers((controls?.crossings ?? []).flat()).numbers((controls?.signals ?? []).flat());
  for (const [id, x, y, z, angle, key, space] of controls?.signs ?? []) digest.numbers([id, x, y, z, angle, space]).text(key);
};

record('palette', (digest) => city.palette.forEach((color) => digest.numbers(color)));
recordBuildings('');
record('passages', (digest) => {
  for (const { w, path, g } of city.passages) {
    digest.number(w).numbers(path);
    for (const arch of g!) digest.numbers(arch ?? []);
  }
});
record('archAt', (digest) => {
  const dice = createDice(7);
  for (let i = 0; i < 20000; i++) {
    const end = city.passages[dice.below(city.passages.length)].path;
    const angle = dice.between(0, 6.3);
    digest.numbers(city.archAt(end[0] + dice.between(-6, 6), end[1] + dice.between(-6, 6), Math.cos(angle), Math.sin(angle)) ?? []);
  }
});
for (let start = 0; start < city.roads.length; start += 4000)
  record(`roads.${start}`, (digest) => city.roads.slice(start, start + 4000).forEach((road) => describeRoad(digest, road)));
record('rules', (digest) => city.roads.forEach((road) => describeRules(digest, road)));
record('tram', (digest) => city.tram.forEach((line) => digest.numbers(line)));
record('rail', (digest) => city.rail.forEach((line) => digest.numbers(line)));
record('water', (digest) =>
  city.waterByTile.forEach((polygons, tile) => {
    digest.numbers([tile, polygons.length]);
    for (const { hole, outline, bankKinds } of polygons) digest.number(hole).numbers(outline).numbers(bankKinds);
  }),
);
record('waterLines', (digest) => city.waterLines.forEach((line) => digest.number(line.nameIndex).numbers(line.points)));
record('streetNodes', (digest) => city.streetNodes.forEach((node) => digest.numbers(node)));
record('pointsOfInterest', (digest) => city.pointsOfInterest.forEach(([x, y, name]) => digest.numbers([x, y]).text(name)));
record('greens', (digest) =>
  city.greensByTile.forEach((polygons, tile) => {
    digest.numbers([tile, polygons.length]);
    for (const { kind, hole, outline } of polygons) digest.numbers([kind, flag(hole)]).numbers(outline);
  }),
);
record('paths', (digest) => {
  const { count, types, a, coordinates } = city.paths;
  for (let i = 0; i < count; i++) digest.number(types[i]).numbers(coordinates.subarray(a[i], a[i + 1]));
});
record('names', (digest) => city.names.forEach((name) => digest.text(name)));
record('houseNumbers', (digest) => city.nums.forEach((name) => digest.text(name)));

patchDistrictBuilding(city, (x, y) => tileIndexAt(x, y));
flattenWrongBuildings(city, tileIndexAt);
recordBuildings('.opened');

const counts = {
  buildings: city.buildings.count, roads: city.roads.length, passages: city.passages.length, water: city.waterByTile.size,
  streetNodes: city.streetNodes.length, pointsOfInterest: city.pointsOfInterest.length, paths: city.paths.count, names: city.names.length,
};
writeFileSync(new URL('../crates/shared/tests/city.json', import.meta.url), `${JSON.stringify({ counts, prints }, null, 2)}\n`);
