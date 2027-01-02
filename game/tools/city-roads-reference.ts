/** Снимает отпечатки мостов, эстакад и рельсов по плиткам. Кладёт в crates/city/tests/roads.json. */
import { writeFileSync } from 'node:fs';
import { addRoad, collectNearbySegments, isNearPath, liftLinesOntoBridges, probeCrossingRoads } from '../../client/src/engine/worker/geometry/roads.ts';
import { railingStyleAt } from '../../client/src/engine/worker/props/street-lamps.ts';
import { TileMeshBuilder } from '../../client/src/engine/worker/tiles/tile-geometry.ts';
import { createDice } from './lib/digest.ts';
import { createPrints } from './lib/prints.ts';
import { openWorkerCity } from './lib/worker-city.ts';

const plan = await openWorkerCity();
const { record, prints } = createPrints();
const TILES = 65 * 67;
const everyTile = (run: (tile: number, x: number, y: number) => void, step = 1) => {
  for (let tile = 0; tile < TILES; tile += step) run(tile, -15000 + (tile % 65) * 500, -17000 + Math.floor(tile / 65) * 500);
};
const roadsIn = (tile: number) => plan.roadsByTileWorkerCity.get(tile) ?? [];

everyTile((tile, x, y) => {
  const mesh = new TileMeshBuilder();
  for (const road of roadsIn(tile)) addRoad(mesh, road, x, y, tile);
  const built = mesh.out([]);
  if (built) record(`roads ${tile}`, (digest) => digest.numbers(built.positions).numbers(built.normals).numbers(built.colors).numbers(built.uvs).numbers(built.indices));
});
for (const [name, source] of [['tram', plan.tramTracksByTile], ['paint', plan.paintTracks!]] as const)
  record(`raised ${name}`, (digest) => everyTile((tile) => {
    for (const [points, heights] of liftLinesOntoBridges(tile, roadsIn(tile), source)) {
      digest.number(+!!heights).number(points.length / 2);
      for (let i = 0; i < points.length / 2; i++) digest.numbers([points[i * 2], points[i * 2 + 1], heights?.[i] ?? 0]);
    }
  }));
record('nearTrack', (digest) => {
  const dice = createDice(31);
  everyTile((tile, x, y) => {
    for (let i = 0; i < 20; i++) digest.number(+isNearPath(tile, x + dice.between(0, 500), y + dice.between(0, 500), dice.between(1, 60)));
  });
});
record('crossings', (digest) => {
  const dice = createDice(32);
  everyTile((tile) => {
    for (const road of roadsIn(tile)) {
      const [x, y] = [road.points[0], road.points[1]];
      const segments = collectNearbySegments(tile, road, x - 40, y - 40, x + 40, y + 40);
      digest.numbers(segments.map((segment) => segment[5]));
      for (let i = 0; i < 4; i++) {
        const turn = dice.between(0, 6);
        const numbers = [x + dice.between(-9, 9), y + dice.between(-9, 9), road.z ? road.z[0] : 0, Math.sin(turn), Math.cos(turn), Math.cos(turn), -Math.sin(turn)] as const;
        digest.numbers(probeCrossingRoads(road, segments, ...numbers).map(Number));
      }
    }
  }, 5);
});
record('railings', (digest) => {
  const dice = createDice(33);
  for (let i = 0; i < 9000; i++) {
    const [color, pattern] = railingStyleAt(dice.between(-500, 1600), dice.between(-900, 200));
    digest.numbers(color).number(pattern);
  }
});
writeFileSync(new URL('../crates/city/tests/roads.json', import.meta.url), `${JSON.stringify(prints, null, 1)}\n`);
