/** Снимает отпечатки домов всего города: цвета, стены, навесы, входы, крыши. Кладёт в crates/city/tests/houses.json. */
import { writeFileSync } from 'node:fs';
import { hash01 } from '../../client/src/engine/shared/city/grid.ts';
import { encodeBuildingStyle, pickBuildingStyle } from '../../client/src/engine/worker/geometry/building-style.ts';
import { appendRoofCaps, cornerTurretCenter, findTurretCorner, isEdgeBlocked, makeNeighbourHeightProbe, shopfrontKind, splitEdgeByCover, streetFrontKind } from '../../client/src/engine/worker/geometry/buildings.ts';
import { addBuildingRoof, facadeKindOf, ringOrientedBox } from '../../client/src/engine/worker/geometry/buildings/add-building-roof.ts';
import { buildingSeed, buildingsState } from '../../client/src/engine/worker/geometry/buildings/kit.ts';
import * as facades from '../../client/src/engine/worker/geometry/facades.ts';
import * as wallColors from '../../client/src/engine/worker/geometry/wall-colors.ts';
import { TileMeshBuilder, buildingRings, roadSegmentsAt } from '../../client/src/engine/worker/tiles/tile-geometry.ts';
import { vectorLength } from '../../client/src/engine/shared/math/vector-length.ts';
import { createDice } from './lib/digest.ts';
import type { createDigest } from './lib/digest.ts';
import { createPrints } from './lib/prints.ts';
import { openWorkerCity } from './lib/worker-city.ts';

type Digest = ReturnType<typeof createDigest>;
const plan = await openWorkerCity();
const buildings = plan.workerCity.buildings;
const { record, prints } = createPrints();

const everyRow = (name: string, run: (digest: Digest, tile: number, x: number, y: number, houses: number[]) => void) => {
  for (let row = 0; row < 67; row++)
    record(`${name} ${row}`, (digest) => {
      for (let tile = row * 65; tile < row * 65 + 65; tile++) {
        const first = buildings.firstInTile[tile];
        const houses = first < 0 ? [] : Array.from({ length: buildings.countInTile[tile] }, (_, i) => first + i);
        run(digest, tile, -15000 + (tile % 65) * 500, -17000 + row * 500, houses);
      }
    });
};
const printMesh = (digest: Digest, mesh: TileMeshBuilder) => {
  const built = mesh.out([]);
  digest.number(+!!built);
  if (built) digest.numbers(built.positions).numbers(built.normals).numbers(built.colors).numbers(built.uvs).numbers(built.indices);
};
const baseOf = (house: number) => buildings.baseHeightQuarters[house] / 4;
const topOf = (house: number) => buildings.heightQuarters[house] / 4;
const edgesOf = (ring: number[]) => Array.from({ length: ring.length / 2 }, (_, i) => i * 2);
const lengthAt = (ring: number[], i: number) => vectorLength(ring[(i + 2) % ring.length] - ring[i], ring[(i + 3) % ring.length] - ring[i + 1]);

record('palettes', (digest) => {
  const colors = wallColors as unknown as Record<string, number[][]>;
  for (const name of ['warmWallColors', 'mutedWallColors', 'lightWallColors', 'mixedWallColors', 'brickWallColors', 'roofColors']) digest.numbers(colors[name].flat());
  for (let style = 0; style < 12; style++) for (let variant = 0; variant < 9; variant++) digest.numbers((facades.VARIANT_PALETTES[style * 10 + variant] ?? []).flat());
});
record('balconies', (digest) => {
  const dice = createDice(41);
  for (let i = 0; i < 40000; i++) {
    const [width, height, style, roll, kind] = [dice.between(3, 90), dice.between(3, 60), dice.below(12), dice.unit(), dice.below(8)];
    const grid = facades.facadeGrid(width, height, style, roll, kind);
    const [isMain, ends] = [!!dice.below(2), dice.below(4)];
    digest.numbers(facades.balconyColumns(kind, isMain, grid, roll, ends).flat()).number(+facades.isBalconyBay(i, isMain, grid.bayCount));
    digest.number(+facades.isRareFacade(style, height, roll));
  }
});
everyRow('houses', (digest, _tile, x, y, houses) => {
  for (const house of houses) {
    const rings = buildingRings(house);
    const [style, kind] = [buildings.style[house], facadeKindOf(house)];
    const metrics = facades.ringMetrics(rings[0]);
    digest.number(buildingSeed(house)).number(kind).number(pickBuildingStyle(house)).number(encodeBuildingStyle(house));
    digest.numbers(Object.values(metrics)).numbers(ringOrientedBox(rings[0]));
    for (const isNew of [0, 1] as const) {
      digest.numbers(facades.wallColorOf(house, style, hash01(buildingSeed(house), 1), isNew));
      digest.number(facades.pickStyleVariant(style, metrics, topOf(house) - baseOf(house), hash01(buildingSeed(house), 1), vectorLength(x, y), isNew));
    }
  }
});
everyRow('walls', (digest, tile, _x, _y, houses) => {
  const roads = roadSegmentsAt(tile);
  for (const house of houses) {
    const [ring] = buildingRings(house);
    const [style, height] = [buildings.style[house], topOf(house) - baseOf(house)];
    digest.number(facades.pickMainFacadeEdge(house, ring, roads) / 2).numbers(facades.facadeEntranceSpots(house, roads).flat());
    if (style > 1 && style != 6) continue;
    const probe = makeNeighbourHeightProbe(house);
    const turret = findTurretCorner(house, ring, height, roads, probe);
    digest.number(turret < 0 ? -1 : turret / 2).numbers(turret < 0 ? [] : cornerTurretCenter(ring, turret));
    for (const i of edgesOf(ring)) {
      const front = streetFrontKind(ring, i, roads);
      const width = lengthAt(ring, i);
      digest.numbers([front, shopfrontKind(house, style, front), +facades.isStreetFacade(ring, i, roads), +isEdgeBlocked(probe, ring, i)]);
      digest.numbers(splitEdgeByCover(probe, ring, i).flat().map(Number)).numbers(facades.pickBayWindows(house, i, width, height, style, ring, probe).flat());
      digest.number(+facades.hasPortico(house, style, width, facades.facadeGrid(width, height, style, 0.5)));
    }
  }
});
everyRow('sheds', (digest, tile, x, y, houses) => {
  const roads = roadSegmentsAt(tile);
  const context = facades.outbuildingContext(tile);
  const mesh = new TileMeshBuilder();
  const dice = createDice(tile);
  for (const house of houses) {
    const rings = buildingRings(house);
    const [style, height] = [buildings.style[house], topOf(house) - baseOf(house)];
    const [px, py] = [rings[0][0] + dice.between(-9, 9), rings[0][1] + dice.between(-9, 9)];
    digest.number(+facades.isInsideNeighbour(tile, house, px, py, dice.between(0, 20), dice.between(0, 20)));
    if (![4, 5, 7, 9].includes(style)) continue;
    const metrics = facades.ringMetrics(rings[0]);
    const variant = style == 7 ? facades.pickOutbuildingVariant(house, rings[0], metrics, height, roads, context, vectorLength(x, y)) : 2;
    digest.number(variant).numbers([...facades.pickEntranceEdges(house, style, variant, rings[0], metrics, roads, context)].map((edge) => edge / 2));
    if (!(buildings.flags[house] & 2)) continue;
    const canopy = facades.describeCanopy(house, rings, tile, metrics);
    digest.numbers([canopy.kind, canopy.bottomY, canopy.topY, canopy.wallStyle ?? -1, canopy.postHalfWidth, canopy.postSpacing, canopy.in]).numbers(canopy.color).numbers(canopy.obstacleSegments);
    facades.addCanopySupports(mesh, rings, canopy, metrics, x, y);
  }
  printMesh(digest, mesh);
});
everyRow('roofs', (digest, _tile, x, y, houses) => {
  buildingsState.roofCapture = [];
  const mesh = new TileMeshBuilder();
  mesh.wallData = [] as never;
  const [items, dormers]: number[][] = [[], []];
  for (const house of houses) {
    const rings = buildingRings(house);
    let [splitRings, flags]: [number[][], boolean[][] | null] = [rings, null];
    if ([0, 1, 6, 10].includes(buildings.style[house]) && !(buildings.flags[house] & 3) && baseOf(house) < 3) {
      const probe = makeNeighbourHeightProbe(house);
      const split = rings.map((ring) => edgesOf(ring).flatMap((i) => splitEdgeByCover(probe, ring, i).map(([from, , isCovered]) => [i, from, isCovered] as const)));
      splitRings = split.map((spans, r) => spans.flatMap(([i, from]) => [0, 1].map((axis) => rings[r][i + axis] + (rings[r][((i + 2) % rings[r].length) + axis] - rings[r][i + axis]) * from)));
      flags = split.map((spans) => spans.map((span) => span[2]));
    }
    addBuildingRoof(mesh, rings, house, splitRings, topOf(house), x, y, items, dormers, flags as never, [166, 144, 126]);
  }
  if (houses.length) appendRoofCaps(mesh, x, y);
  buildingsState.roofCapture = null;
  digest.numbers(items).numbers(dormers).numbers(mesh.wallData as never);
  printMesh(digest, mesh);
});
writeFileSync(new URL('../crates/city/tests/houses.json', import.meta.url), `${JSON.stringify(prints, null, 1)}\n`);
