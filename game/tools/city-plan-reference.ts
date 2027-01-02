/** Снимает отпечатки города, разложенного по плиткам, и основы плиток. Кладёт в crates/city/tests/plan.json. */
import { writeFileSync } from 'node:fs';
import { parkingOccupancy } from '../../client/src/engine/worker/traffic/parking.ts';
import { parkedRailCars } from '../../client/src/engine/worker/traffic/parked-trains.ts';
import { listParkingSpots, isSleepingDistrict } from '../../client/src/engine/worker/tiles/district-helpers.ts';
import * as exclusions from '../../client/src/engine/worker/tiles/exclusions.ts';
import { collectObstacleCells } from '../../client/src/engine/worker/tiles/obstacle-cells.ts';
import { buildingRings, nearestRoad, roadSegmentsAt, SubTileMeshBuilder, TileMeshBuilder } from '../../client/src/engine/worker/tiles/tile-geometry.ts';
import { createDice } from './lib/digest.ts';
import { openWorkerCity } from './lib/worker-city.ts';
import { createPrints } from './lib/prints.ts';

const plan = await openWorkerCity();
const city = plan.workerCity;
const { record, prints } = createPrints();
const TILES = 65 * 67;
const everyTile = (run: (tile: number) => void) => Array.from({ length: TILES }, (_, tile) => run(tile));
const flag = (value: unknown) => +!!value;

record('lots', (digest) => everyTile((tile) => {
  const lots = plan.areasByTile.get(tile) ?? [];
  digest.number(lots.length);
  for (const lot of lots) digest.numbers([lot.kind, lot.x, lot.y, lot.a, lot.lotLength, lot.w, flag(lot.isExtra)]).numbers(lot.outline);
}));
record('parkingSpots', (digest) => everyTile((tile) => (plan.areasByTile.get(tile) ?? []).forEach((lot) => digest.numbers(listParkingSpots(lot).flat()))));
record('powerWires', (digest) => everyTile((tile) => digest.numbers((plan.linesByTile.get(tile) ?? []).flat())));
record('roads', (digest) => everyTile((tile) => digest.numbers((plan.roadsByTileWorkerCity.get(tile) ?? []).map((road) => road.index))));
record('clipsDashes', (digest) => digest.numbers(city.roads.filter((road) => road.clipDashes).map((road) => road.index)));
record('paths', (digest) => everyTile((tile) => (plan.pathsByTile.get(tile) ?? []).forEach((path) => digest.numbers([path.kind, flag(path.isExtra)]).numbers(path.path))));
for (const [name, lists] of [['tram', plan.tramTracksByTile], ['rail', plan.railwaysByTile], ['paintTracks', plan.paintTracks!]] as const)
  record(name, (digest) => everyTile((tile) => (lists.get(tile) ?? []).forEach((line) => digest.numbers(line))));
record('streetNodes', (digest) => everyTile((tile) => (plan.pointsByTile.get(tile) ?? []).forEach((node) => digest.numbers(node))));
record('cityStreetNodes', (digest) => city.streetNodes.forEach((node) => digest.numbers(node)));
record('passages', (digest) => everyTile((tile) => (plan.passagesByTileWorkerCity.get(tile) ?? []).forEach((passage) => digest.number(passage.w).numbers(passage.path))));
record('signalPosts', (digest) => everyTile((tile) => (plan.stairsByTile.get(tile) ?? []).forEach((post) => digest.numbers([post[0], post[1]]))));
record('pointsOfInterest', (digest) => everyTile((tile) => (plan.lampsByTile.get(tile) ?? []).forEach((point) => digest.numbers([point[0], point[1]]).text(point[2]))));
record('groundAreas', (digest) => everyTile((tile) =>
  (plan.squaresByTile.get(tile) ?? []).forEach((area) => digest.numbers([area.layer, area.isHole, flag(area.maskColor)]).numbers(area.outline))));
record('clearSpots', (digest) => plan.extraClearSpots.forEach(([x, y, radius, wireRadius]) => digest.numbers([x, y, radius, wireRadius || 0])));
record('viewCorridors', (digest) => plan.viewCorridors.forEach((corridor) => digest.numbers(corridor.slice(0, 4))));
record('junctions', (digest) => city.roads.forEach((road) => {
  for (let i = 0; i < road.points.length; i += 2) digest.number(flag(plan.isInTunnel(road.points[i], road.points[i + 1])));
}));
record('parkingOccupancy', (digest) => city.roads.forEach((road) => digest.number(parkingOccupancy(city, road))));
record('parkedRailCars', (digest) => parkedRailCars.forEach((car) => digest.numbers(car)));
record('clearings', (digest) => {
  for (const name of ['TREE_CLEARINGS', 'MASK_CLEARINGS', 'YARD_CLEARINGS'] as const) exclusions[name].forEach((spot) => digest.numbers(spot));
});
record('sleepingDistricts', (digest) => {
  const dice = createDice(11);
  for (let i = 0; i < 20000; i++) digest.number(flag(isSleepingDistrict(dice.between(-15000, 17500), dice.between(-17000, 16500))));
});
record('nearestRoad', (digest) => {
  const dice = createDice(12);
  for (let tile = 0; tile < TILES; tile += 7) {
    const segments = roadSegmentsAt(tile);
    digest.numbers(segments);
    const [x, y] = [-15000 + (tile % 65) * 500, -17000 + Math.floor(tile / 65) * 500];
    for (let i = 0; i < 40; i++) digest.numbers(nearestRoad(segments, x + dice.between(0, 500), y + dice.between(0, 500), dice.between(0, 60)) ?? []);
  }
});
record('rings', (digest) => {
  for (let building = 0; building < city.buildings.count; building += 5) for (const ring of buildingRings(building)) digest.numbers(ring);
});

const shake = (mesh: TileMeshBuilder, seed: number) => {
  const dice = createDice(seed);
  const draw = (count: number) => {
    for (let i = 0; i < count; i++) {
      const at = [0, 1, 2].map(() => [dice.between(0, 500), dice.between(0, 9), -dice.between(0, 500)] as const);
      const corners = at.map((spot) => mesh.addVertex(...spot, dice.below(45), dice.between(-1, 1), dice.between(-1, 1), dice.between(-1, 1), dice.between(-40, 300), dice.between(0, 255), 7.6, dice.between(-900, 900), dice.between(-9000, 9000), dice.between(0, 255)));
      if (i % 2) mesh.indices.pushTriangle(corners[0], corners[1], corners[2]);
      else mesh.quad(corners[0], corners[1], corners[2], corners[1]);
    }
  };
  draw(400);
  if (mesh instanceof SubTileMeshBuilder) mesh.fn(() => draw(150));
  draw(60);
};
for (const [name, mesh, seed] of [['tileMesh', new TileMeshBuilder(), 21], ['streetMesh', new SubTileMeshBuilder(), 22]] as const)
  record(name, (digest) => {
    shake(mesh, seed);
    const extra = new TileMeshBuilder();
    if (name == 'tileMesh') {
      shake(extra, 23);
      mesh.join(extra);
    }
    const built = mesh.out([])!;
    digest.numbers(built.positions).numbers(built.normals).numbers(built.colors).numbers(built.uvs).numbers(built.indices);
    if (built.blockStarts) digest.number(built.b!).numbers(built.blockStarts).number(built.top!);
    digest.numbers(collectObstacleCells(built, []));
  });

writeFileSync(new URL('../crates/city/tests/plan.json', import.meta.url), `${JSON.stringify(prints, null, 2)}\n`);
