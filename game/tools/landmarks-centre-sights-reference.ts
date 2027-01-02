/** Снимает отпечатки дворцов, соборов и кораблей центра. Кладёт в crates/city/tests/landmarks_centre_sights.json. */
import { writeFileSync } from 'node:fs';
import { MeshBuilder } from '../../client/src/engine/shared/geometry/mesh-builder.ts';
import * as buildings from '../../client/src/engine/worker/landmarks/central-buildings.ts';
import { addAlexanderColumn } from '../../client/src/engine/worker/landmarks/central-buildings/add-alexander-column.ts';
import { addCircus } from '../../client/src/engine/worker/landmarks/central-buildings/add-circus.ts';
import { addKunstkamera } from '../../client/src/engine/worker/landmarks/central-buildings/add-kunstkamera.ts';
import { addMariinskyPalace } from '../../client/src/engine/worker/landmarks/central-buildings/add-mariinsky-palace.ts';
import { addMikhailovskyPalace } from '../../client/src/engine/worker/landmarks/central-buildings/add-mikhailovsky-palace.ts';
import { addPeterPaulFortress } from '../../client/src/engine/worker/landmarks/central-buildings/add-peter-paul-fortress.ts';
import { addTrinityBridge } from '../../client/src/engine/worker/landmarks/central-buildings/add-trinity-bridge.ts';
import { addVladimirCathedral } from '../../client/src/engine/worker/landmarks/central-buildings/add-vladimir-cathedral.ts';
import { addSmolnyCathedral, addTrinityCathedral, addNavalCathedral } from '../../client/src/engine/worker/landmarks/cathedrals.ts';
import { buildShipsAndSovietHouse } from '../../client/src/engine/worker/landmarks/ships.ts';
import { addStockExchange } from '../../client/src/engine/worker/landmarks/stock-exchange.ts';
import { buildAlexandrinskyTheatre } from '../../client/src/engine/worker/landmarks/central-sights/build-alexandrinsky-theatre.ts';
import { buildEliseyevEmporium } from '../../client/src/engine/worker/landmarks/central-sights/build-eliseyev-emporium.ts';
import { buildKazanCathedral } from '../../client/src/engine/worker/landmarks/central-sights/build-kazan-cathedral.ts';
import { buildPeterAndPaulCathedral } from '../../client/src/engine/worker/landmarks/central-sights/build-peter-and-paul-cathedral.ts';
import { buildRostralColumns } from '../../client/src/engine/worker/landmarks/central-sights/build-rostral-columns.ts';
import { buildSaviorOnBlood } from '../../client/src/engine/worker/landmarks/central-sights/build-savior-on-blood.ts';
import {
  avoidTreeVariant,
  buildBronzeHorseman,
  buildGardenFountains,
  buildGardenHedges,
  buildGardenSculptures,
  drawSummerGardenMask,
  getStatuePrototypes,
  isInSummerGarden,
  isNearHedgeOrFountain,
  overlapsSummerGarden,
  placeGardenBenches,
} from '../../client/src/engine/worker/landmarks/central-sights.ts';
import { buildNarvaGate, buildMoscowTriumphalGate, buildCatherineMonument } from '../../client/src/engine/worker/landmarks/arches-and-bank.ts';
import { createChariotBuilder } from '../../client/src/engine/worker/landmarks/city-landmarks/add-city-landmarks/chariot.ts';
import { buildBridgeApproach, capHeightNearBridge } from '../../client/src/engine/worker/landmarks/nevsky-bridge.ts';
import { addBox } from '../../client/src/engine/worker/geometry/facades.ts';
import { TileMeshBuilder } from '../../client/src/engine/worker/tiles/tile-geometry.ts';
import { createDice, createDigest } from './lib/digest.ts';
import { printLandmark } from './lib/landmark-prints.ts';
import type { Mesh } from './lib/landmark-prints.ts';

const sights: Record<string, (mesh: Mesh) => unknown> = {
  'central-buildings': buildings.addCentralLandmarks,
  'alexander-column': addAlexanderColumn,
  circus: addCircus,
  kunstkamera: addKunstkamera,
  'mariinsky-palace': addMariinskyPalace,
  'mikhailovsky-palace': addMikhailovskyPalace,
  'peter-paul-fortress': addPeterPaulFortress,
  'trinity-bridge': addTrinityBridge,
  'vladimir-cathedral': (mesh) => addVladimirCathedral(mesh, undefined as never),
  'smolny-cathedral': addSmolnyCathedral,
  'trinity-cathedral': addTrinityCathedral,
  'naval-cathedral': addNavalCathedral,
  'ships': buildShipsAndSovietHouse,
  'stock-exchange': addStockExchange,
  'alexandrinsky-theatre': buildAlexandrinskyTheatre,
  'eliseyev-emporium': buildEliseyevEmporium,
  'kazan-cathedral': buildKazanCathedral,
  'peter-and-paul-cathedral': buildPeterAndPaulCathedral,
  'rostral-columns': buildRostralColumns,
  'savior-on-blood': buildSaviorOnBlood,
  'garden-fountains': buildGardenFountains,
  'garden-sculptures': buildGardenSculptures,
  'bronze-horseman': (mesh) => buildBronzeHorseman(mesh, -100, -200),
  'narva-gate': (mesh) => buildNarvaGate(mesh, createChariotBuilder(mesh as never), [96, 130, 116], [142, 120, 110], [214, 170, 70]),
  'moscow-gate': (mesh) => buildMoscowTriumphalGate(mesh, [142, 120, 110], [214, 170, 70]),
  'catherine-monument': (mesh) => buildCatherineMonument(mesh, [70, 80, 74], [214, 170, 70]),
};

/** круг вокруг первой вершины: внутри него памятник виден не весь */
const circleAround = (build: (mesh: Mesh) => unknown) => {
  const mesh = new MeshBuilder();
  build(mesh);
  return [Math.round(mesh.positions[0]), Math.round(-mesh.positions[2]), 30];
};

const prints: Record<string, { near: number[]; print: string } | string> = {};
for (const [name, build] of Object.entries(sights)) {
  const near = circleAround(build);
  prints[name] = { near, print: printLandmark(build, near) };
}

const spots = createDigest();
const dice = createDice(7);
for (let i = 0; i < 20000; i++) {
  const x = dice.between(880, 1270);
  const y = dice.between(280, 1000);
  const size = dice.between(1, 300);
  spots.number(isInSummerGarden(x, y) ? 1 : 0).number(overlapsSummerGarden(x - 300, y, size) ? 1 : 0);
  spots.number(isNearHedgeOrFountain(x, y, size / 60) ? 1 : 0).number(avoidTreeVariant(dice.unit()));
}
prints['garden-spots'] = spots.hex;

const layers = createDigest();
const canvas = { set fillStyle(style: string) { layers.numbers(style.match(/\d+/g)!.map(Number)); }, beginPath() {}, closePath() {}, fill() {} };
drawSummerGardenMask(canvas as never, (path) => layers.numbers(path));
prints['garden-mask'] = layers.hex;

const hedges = createDigest();
const noteBox = (_: unknown, ...[x, y, baseY, angle, length, width, height, color, material]: [number, number, number, number, number, number, number, number[], number]) =>
  hedges.numbers([x, y, baseY, angle, length, width, height, ...color, material]);
for (let originX = 800; originX < 1300; originX += 250) {
  for (let originY = 250; originY < 1000; originY += 250) {
    buildGardenHedges(undefined as never, noteBox as never, { originX, originY, tileSize: 250 });
  }
}
prints['garden-hedges'] = hedges.hex;

const benches = createDigest();
placeGardenBenches(((_: string, x: number, y: number, _z: number, turn: number, _a: number, _b: number, _c: number, noise: number) => benches.numbers([x, y, turn, noise])) as never, (x) => x > 1020);
prints['garden-benches'] = benches.hex;

const models = createDigest();
const { stat, bust } = getStatuePrototypes(MeshBuilder);
for (const model of [stat, bust]) {
  for (const numbers of [model.positions, model.normals, model.colors, model.indices]) models.numbers(numbers);
}
prints['statue-models'] = models.hex;

const approach = createDigest();
for (const originX of [4500, 5000]) {
  for (const originY of [-1500, -1000]) {
    const mesh = new TileMeshBuilder();
    buildBridgeApproach(mesh, addBox, originX, originY, 500);
    const built = mesh.out([]);
    if (built) approach.numbers(built.positions).numbers(built.normals).numbers(built.colors).numbers(built.uvs).numbers(built.indices);
  }
}
prints['bridge-approach'] = approach.hex;

const heights = createDigest();
const heightDice = createDice(8);
for (let i = 0; i < 20000; i++) {
  heights.number(capHeightNearBridge(heightDice.between(4550, 5050), heightDice.between(-1520, -1180), heightDice.between(3, 8)));
}
prints['bridge-height-cap'] = heights.hex;

writeFileSync(new URL('../crates/city/tests/landmarks_centre_sights.json', import.meta.url), `${JSON.stringify(prints, null, 2)}\n`);
console.log(prints);
