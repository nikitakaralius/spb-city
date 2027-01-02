/** Снимает отпечатки мелких частей карты, машин на улицах и памятников. Кладёт в crates/shared/tests/map_extras.json. */
import { readFileSync, writeFileSync } from 'node:fs';
import { isPierExcluded, isTroitskyBridge } from '../../client/src/engine/shared/city/bridge-piers.ts';
import { decodeCity } from '../../client/src/engine/shared/city/decode.ts';
import { ROW_SECTION_PLACEMENTS } from '../../client/src/engine/shared/city/district-data.ts';
import { extraJets, getFountains } from '../../client/src/engine/shared/city/fountains.ts';
import { gardenPavedAreas } from '../../client/src/engine/shared/city/garden-plantings.ts';
import { flowerbeds, shrubBeds, treeRows } from '../../client/src/engine/shared/city/tree-rows.ts';
import { hasEmbankmentStairs, railwayBridgeSpan } from '../../client/src/engine/shared/city/water-obstacles.ts';
import { SUMMER_GARDEN_FOUNTAINS, SUMMER_GARDEN_TRELLIS_DATA, decodeDeltaPaths } from '../../client/src/engine/shared/places/summer-garden.ts';
import { roadObstacles } from '../../client/src/engine/shared/driving/road-obstacles.ts';
import { vehicles } from '../../client/src/engine/shared/driving/vehicles.ts';
import { roadMidPoint, usageAround } from '../../client/src/engine/shared/traffic/density.ts';
import { parkingSide } from '../../client/src/engine/shared/traffic/lanes.ts';
import { buildTrafficSignals } from '../../client/src/engine/shared/traffic/signals.ts';
import { packedMetroData } from '../../client/src/engine/page/traffic/metro.ts';
import { decodeDistrictSync } from '../../client/src/engine/worker/tiles/district-helpers.ts';
import { createDice, createDigest } from './lib/digest.ts';

const client = new URL('../../client/', import.meta.url);
const pack = new Uint8Array(Buffer.concat(['data/city.bin', 'data/roads/routes.json'].map((file) => readFileSync(new URL(file, client)))));
const city = decodeCity(pack, true);

const prints: Record<string, string> = {};
type Digest = ReturnType<typeof createDigest>;
const record = (name: string, run: (digest: Digest) => void) => {
  const digest = createDigest();
  run(digest);
  prints[name] = digest.hex;
};
const flag = (value: unknown) => +!!value;

record('fountains', (digest) => {
  for (const { x, y, r, outline, w, basinLength, basinWidth, cosYaw, sinYaw } of getFountains()) {
    digest.numbers([x, y, r]).numbers((outline ?? []).flat());
    digest.numbers(w === undefined ? [] : [basinLength!, basinWidth!, cosYaw!, sinYaw!, w]);
  }
  digest.numbers(extraJets.flat());
});

record('plantings', (digest) => {
  for (const { outline } of gardenPavedAreas) digest.numbers(outline);
  for (const row of treeRows) digest.numbers(row);
  for (const bed of shrubBeds) digest.numbers(bed);
  for (const [kind, ...numbers] of flowerbeds) digest.text(kind).numbers(numbers as number[]);
  for (const path of decodeDeltaPaths(SUMMER_GARDEN_TRELLIS_DATA)) digest.numbers(path);
  digest.numbers(SUMMER_GARDEN_FOUNTAINS.flat());
  digest.numbers(ROW_SECTION_PLACEMENTS.flat());
});

const isWater = (x: number, y: number) => Math.abs(x - 6290) + Math.abs(y + 3780) < 290;
record('banks', (digest) => {
  for (const test of [isWater, () => true, () => false]) {
    const span = railwayBridgeSpan(test);
    digest.numbers([span.startX, span.startY, span.dirX, span.dirY, span.startAlong, span.endAlong, span.spanCount, span.halfWidth]).numbers(span.piers);
  }
  const bridges = city.roads.filter((road) => road.isBridge);
  for (const polygons of city.waterByTile.values()) {
    for (const { outline } of polygons) for (let edge = 0; edge < outline.length / 2; edge++) digest.number(flag(hasEmbankmentStairs(outline, edge, bridges)));
  }
});

record('piers', (digest) => {
  for (const road of city.roads) {
    digest.number(flag(isTroitskyBridge(city, road)));
    for (let i = 0; i < road.points.length; i += 2) digest.number(flag(isPierExcluded(road, road.points[i], road.points[i + 1])));
  }
});

record('metro', (digest) => {
  const { footprints, powerLines, constructionSites, metroCars, railLines } = decodeDistrictSync(packedMetroData);
  const sizes = [footprints, powerLines, constructionSites, metroCars, railLines].map((list) => list.length);
  console.log('район из сжатой строки:', sizes);
  digest.numbers(sizes);
  for (const { kind, x, y, lotLength, w, a, outline } of footprints) digest.numbers([kind, x, y, lotLength, w, a]).numbers(outline);
  for (const { isHighVoltage, path } of powerLines) digest.number(isHighVoltage).numbers(path.flat());
  for (const site of [...constructionSites, ...metroCars, ...railLines]) digest.numbers(site);
});

record('usage', (digest) => {
  for (let x = -15600; x < 18000; x += 170) {
    for (let y = -17600; y < 17000; y += 170) {
      const { pop, home, center, industrial } = usageAround(city, x, y);
      digest.numbers([pop, home, center, industrial]);
    }
  }
  for (const road of city.roads) digest.numbers(roadMidPoint(road)).number(parkingSide(road));
});

const signals = buildTrafficSignals(city);
record('signals', (digest) => {
  for (const road of city.roads) for (const stop of signals.at.get(road) ?? []) digest.number(road.index).numbers(stop);
  for (const post of signals.list) digest.numbers(post);
});
console.log('стоп-линий у дорог:', signals.at.size, 'столбов:', signals.list.length);

record('hulls', (digest) => {
  for (const { hull } of vehicles) for (const circle of hull) digest.numbers(circle);
});

record('props', (digest) => {
  const obstacles = roadObstacles();
  const dice = createDice(900);
  let dropped = 0;
  for (let round = 0; round < 6000; round++) {
    const road = city.roads[dice.below(city.roads.length)];
    const point = dice.below(road.points.length / 2) * 2;
    const [x, y] = [road.points[point] + dice.between(-9, 9), road.points[point + 1] + dice.between(-9, 9)];
    const [east, north] = [Math.floor(x / 500) * 500, Math.floor(y / 500) * 500];
    const { overlaps } = obstacles.corridor([road]);
    const positions = Int16Array.from({ length: 16 }, (_, i) => [(x - east - 250) * 100 + dice.between(-400, 400), 0, (north + 250 - y) * 100 + dice.between(-400, 400), 0][i % 4]);
    const cells = Array.from({ length: 5 }, () => {
      const column = Math.floor((x + dice.between(-4, 4) - east + 10) / 0.2);
      const row = Math.floor((north + 510 - y + dice.between(-4, 4)) / 0.2);
      return (row * 2600 + column) * 2 + dice.below(2);
    });
    const mesh = { vertexCount: 0, positions, indices: { a: new Uint16Array(3), count: 0 } };
    const draw = {
      bins: () => {
        mesh.vertexCount = 4;
        mesh.indices.count = 3;
      },
    } as Record<string, () => void>;
    for (const key of ['chain', 'bikes', 'roadworks', 'kiosk', 'cafe', 'wash', 'rug', 'tyres', 'bed', 'domino', 'shells', 'booth']) draw[key] = () => {};
    obstacles.props(draw as never, mesh, () => cells, overlaps, east, north);
    draw.bins();
    const loose = [dice.below(14), x, y, 0, 0];
    const height = dice.between(0, 1);
    const angle = dice.between(-4, 4);
    const place = [x - east, height, north - y, angle, 0, 0, 0, 0];
    const inst = { stop: [...place], bench: [...place] };
    obstacles.detail(inst, loose, overlaps, east, north);
    dropped += +!mesh.vertexCount;
    digest.numbers([mesh.vertexCount / 4, loose.length / 5, inst.stop.length / 8, inst.bench.length / 8]);
  }
  console.log('убрано предметов с полос:', dropped, 'из 6000');
});

writeFileSync(new URL('../crates/shared/tests/map_extras.json', import.meta.url), `${JSON.stringify(prints, null, 1)}\n`);
