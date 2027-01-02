/** Снимает отпечатки действий с многоугольниками: clipper-lib и earcut старой игры на случайных контурах и на домах и улицах города. Кладёт в crates/city/tests/polygons.json. */
import { writeFileSync } from 'node:fs';
import { clipPaths, clipToPolygons, offsetPaths, toClipperPath, triangulatePolygon } from '../../client/src/engine/worker/geometry/polygon-clipping.ts';
import { triangulate } from '../../client/src/engine/worker/geometry/triangulation.ts';
import { buildingRings, TileMeshBuilder } from '../../client/src/engine/worker/tiles/tile-geometry.ts';
import { createDice } from './lib/digest.ts';
import { createPrints, type Digest } from './lib/prints.ts';
import { openWorkerCity } from './lib/worker-city.ts';

type Path = { X: number; Y: number }[];
type Dice = ReturnType<typeof createDice>;
const city = (await openWorkerCity()).workerCity;
const { record, prints } = createPrints();

const printPath = (digest: Digest, path: Path) => digest.numbers(path.flatMap((point) => [point.X + 0, point.Y + 0]));
const printPaths = (digest: Digest, paths: Path[]) => {
  digest.number(paths.length);
  paths.forEach((path) => printPath(digest, path));
};
const printPolygons = (digest: Digest, polygons: { outer: Path; holes: Path[] }[]) => {
  digest.number(polygons.length);
  for (const polygon of polygons) {
    printPath(digest, polygon.outer);
    printPaths(digest, polygon.holes);
  }
};

/** Чем крупнее шаг сетки, тем больше совпавших точек и рёбер. */
const scatter = (dice: Dice, count: number, size: number, step: number): Path =>
  Array.from({ length: count }, () => ({ X: dice.below(size) * step, Y: dice.below(size) * step }));
const boxes = (dice: Dice, count: number, size: number, step: number): Path[] =>
  Array.from({ length: count }, () => {
    const [x, y, w, h] = [dice.below(size) * step, dice.below(size) * step, (1 + dice.below(size)) * step, (1 + dice.below(size)) * step];
    const box = [{ X: x, Y: y }, { X: x + w, Y: y }, { X: x + w, Y: y + h }, { X: x, Y: y + h }];
    return dice.below(3) ? box : box.reverse();
  });
let failures = 0;
const attempt = (digest: Digest, run: () => void) => {
  try {
    run();
  } catch (error) {
    failures++;
    console.log(String(error));
  }
};

const sizes: [number, number][] = [[6, 100], [12, 37], [60, 11], [4000, 1]];
for (const [kind, [size, step]] of sizes.entries()) {
  for (let batch = 0; batch < 20; batch++) {
    const shapes = (dice: Dice) => [
      [scatter(dice, 3 + dice.below(9), size, step), ...boxes(dice, dice.below(4), size, step)],
      dice.below(4) ? [...boxes(dice, dice.below(4), size, step), scatter(dice, 3 + dice.below(5), size, step)] : [],
    ];
    record(`clip ${kind} ${batch}`, (digest) => {
      const dice = createDice(1000 * kind + batch);
      for (let i = 0; i < 100; i++) {
        const [subjects, clips] = shapes(dice);
        for (const operation of [0, 1, 2]) attempt(digest, () => printPaths(digest, clipPaths(operation, subjects, clips)));
      }
    });
    record(`polygons ${kind} ${batch}`, (digest) => {
      const dice = createDice(1000 * kind + batch + 500);
      for (let i = 0; i < 100; i++) {
        const [subjects, clips] = shapes(dice);
        for (const operation of [0, 1, 2]) attempt(digest, () => printPolygons(digest, clipToPolygons(operation, subjects, clips)));
      }
    });
    record(`offset ${kind} ${batch}`, (digest) => {
      const dice = createDice(1000 * kind + batch + 700);
      for (let i = 0; i < 100; i++) {
        const [subjects] = shapes(dice);
        const distance = dice.between(-3, 6);
        for (const ends of [0, 1, 2]) for (const joins of [1, 2]) attempt(digest, () => printPaths(digest, offsetPaths(subjects, distance, ends, joins)));
      }
    });
    record(`triangles ${kind} ${batch}`, (digest) => {
      const dice = createDice(1000 * kind + batch + 900);
      for (let i = 0; i < 100; i++) {
        const counts = Array.from({ length: 1 + dice.below(5) }, (_, ring) => (ring ? 1 + dice.below(6) : 3 + dice.below(120)));
        const holes: number[] = [];
        const points: number[] = [];
        for (const count of counts) {
          holes.push(points.length / 2);
          for (const point of scatter(dice, count, size, step)) points.push(point.X / 100, point.Y / 100);
        }
        digest.numbers(triangulate(points, holes.slice(1)));
      }
    });
  }
}

/** По сотням домов: контур со всеми дворами целиком, сужен, раздут и залит. */
for (let batch = 0; batch * 4000 < city.buildings.count; batch++)
  record(`buildings ${batch}`, (digest) => {
    for (let building = batch * 4000; building < Math.min(city.buildings.count, batch * 4000 + 4000); building += 9) {
      const rings = buildingRings(building);
      const paths = rings.map((ring) => toClipperPath(ring, rings[0][0] - 50, rings[0][1] - 50));
      for (const [distance, joins] of [[-1.5, 2], [0.6, 2], [-0.4, 1]]) attempt(digest, () => printPaths(digest, offsetPaths(paths, distance, 0, joins)));
      attempt(digest, () => {
        const mesh = new TileMeshBuilder();
        for (const polygon of clipToPolygons(1, paths, [])) {
          printPolygons(digest, [polygon]);
          triangulatePolygon(mesh, polygon, (x, y) => mesh.addVertex(x, 1, -y, 9, 0, 1, 0, 1, 2, 3));
        }
        digest.numbers(mesh.out([])?.indices ?? []);
      });
    }
  });

/** Кварталы вокруг дорог: самая тяжёлая работа плиток. */
for (let batch = 0; batch < 20; batch++)
  record(`streets ${batch}`, (digest) => {
    const dice = createDice(5000 + batch);
    for (let i = 0; i < 15; i++) {
      const center = city.roads[dice.below(city.roads.length)].points;
      const [x, y] = [Math.floor(center[0] / 250) * 250, Math.floor(center[1] / 250) * 250];
      const near = city.roads.filter((road) => road.points.some((_, k) => k % 2 == 0 && Math.abs(road.points[k] - x - 125) < 150 && Math.abs(road.points[k + 1] - y - 125) < 150));
      const roads = near.flatMap((road) => offsetPaths([toClipperPath(road.points, x, y)], road.w / 2, 1) as Path[]);
      const frame = [[{ X: -1500, Y: -1500 }, { X: 26500, Y: -1500 }, { X: 26500, Y: 26500 }, { X: -1500, Y: 26500 }]];
      attempt(digest, () => {
        const blocks = clipPaths(2, frame, clipPaths(1, roads, []));
        printPaths(digest, blocks);
        const smooth = offsetPaths(offsetPaths(blocks, -1.6, 0), 1.6, 0);
        printPaths(digest, smooth);
        const mesh = new TileMeshBuilder();
        for (const polygon of clipToPolygons(2, smooth, roads.slice(0, 2))) {
          printPolygons(digest, [polygon]);
          triangulatePolygon(mesh, polygon, (px, py) => mesh.addVertex(px, 1, -py, 9, 0, 1, 0, 1, 2, 3));
        }
        digest.numbers(mesh.out([])?.indices ?? []);
      });
    }
  });

writeFileSync(new URL('../crates/city/tests/polygons.json', import.meta.url), JSON.stringify(prints, null, 1) + '\n');
if (failures) throw new Error(`старая игра сама не справилась: ${failures}`);
