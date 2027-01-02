/** Снимает отпечатки моделей предметов, башен и тумб. Кладёт в crates/world/tests/prop_models.json. */
import { writeFileSync } from 'node:fs';
import { buildPropGeometry } from '../../client/src/engine/page/props/build-shape.ts';
import * as balconies from '../../client/src/engine/page/props/prop-catalog/balconies.ts';
import * as courtyard from '../../client/src/engine/page/props/prop-catalog/courtyard-furniture.ts';
import * as metro from '../../client/src/engine/page/props/prop-catalog/metro-entrances.ts';
import * as monuments from '../../client/src/engine/page/props/prop-catalog/monuments.ts';
import * as road from '../../client/src/engine/page/props/prop-catalog/road-furniture.ts';
import * as roof from '../../client/src/engine/page/props/prop-catalog/roof-details.ts';
import * as lamps from '../../client/src/engine/page/props/prop-catalog/street-lamps.ts';
import { drawTourBoat } from '../../client/src/engine/page/props/prop-catalog/tour-boat.ts';
import { buildParapetPost, buildParapetPostFar, placeParapetPosts } from '../../client/src/engine/page/props/parapet-posts.ts';
import { createTowerLods, playgroundBuilders, powerPylonBuilder, towerCraneBuilder } from '../../client/src/engine/page/props/structures.ts';
import { installRoadSigns, roadArrow } from '../../client/src/engine/shared/driving/road-render-signs.ts';
import { facadeTrimBuilders } from '../../client/src/engine/shared/geometry/facade-trim.ts';
import { createDice, createDigest } from './lib/digest.ts';

const digest = (values: ArrayLike<number>) => createDigest().numbers(values).hex;

/** число вершин, число индексов, отпечатки мест, нормалей, цветов и индексов */
const print = (geometry: any) => {
  const arrays = [geometry.attributes.position.array, geometry.attributes.normal.array, geometry.attributes.color.array, geometry.index.array];
  return [arrays[0].length / 3, arrays[3].length, ...arrays.map(digest)];
};

const models: any = {
  post: buildPropGeometry(buildParapetPost),
  postLo: buildPropGeometry(buildParapetPostFar),
  lampNev: buildPropGeometry(lamps.drawNevskyLamp),
  lampNvL: buildPropGeometry(lamps.drawNevskyLampFar),
  lampLo: buildPropGeometry(lamps.drawOldLampFar),
  lampOld: buildPropGeometry(lamps.drawOldLamp),
  lampNew: buildPropGeometry(lamps.drawModernLamp),
  dorm: buildPropGeometry(roof.drawDormer),
  antenna: buildPropGeometry(roof.drawAntenna),
  chim: buildPropGeometry(roof.drawChimney),
  ironBalconyLo: buildPropGeometry(balconies.drawIronBalconyFar),
  ironBalcony: buildPropGeometry(balconies.drawIronBalcony),
  panelBalcony: buildPropGeometry(balconies.drawPanelBalcony),
  glazedBalcony: buildPropGeometry(balconies.drawGlazedBalcony),
  panelBalconyLo: buildPropGeometry(balconies.drawPanelBalconyFar),
  glazedBalconyLo: buildPropGeometry(balconies.drawGlazedBalconyFar),
  trafficLight: buildPropGeometry(road.drawTrafficLight),
  crossingSign: buildPropGeometry(road.drawCrossingSign),
  stop: buildPropGeometry(road.drawBusStop),
  mdoor: buildPropGeometry(metro.drawMetroDoors),
  metroStairs: buildPropGeometry(metro.drawMetroStairs),
  metro: buildPropGeometry(metro.drawMetroSign),
  stat: buildPropGeometry(monuments.drawStatue),
  bust: buildPropGeometry(monuments.drawBust),
  porch: buildPropGeometry(courtyard.drawPorch),
  bench: buildPropGeometry(courtyard.drawBench),
  boat: buildPropGeometry(drawTourBoat),
};
for (const builders of [facadeTrimBuilders, playgroundBuilders]) {
  for (const kind in builders) models[kind] = buildPropGeometry(builders[kind]);
}
installRoadSigns(models, buildPropGeometry, roadArrow);

const towers: any = {};
for (const isLow of [false, true]) {
  towers[`pylon ${isLow}`] = buildPropGeometry(powerPylonBuilder(isLow));
  towers[`crane ${isLow}`] = buildPropGeometry(towerCraneBuilder(isLow));
}

/** парапеты и плитки наугад: высота у трети не та */
const dice = createDice(41);
const walls: number[] = [];
for (let i = 0; i < 300; i++) {
  const angle = dice.between(0, 7);
  walls.push(dice.between(-9000, 9000), dice.between(-9000, 9000));
  walls.push(walls.at(-2)! + Math.cos(angle) * dice.between(0.1, 90), walls.at(-1)! + Math.sin(angle) * dice.between(0.1, 90));
  walls.push(dice.between(0.3, 0.8), i % 3 ? 1.2 : 0.9, Math.cos(angle), Math.sin(angle));
}
const posts = placeParapetPosts({ originX: -1500, originY: 2500 }, new Float32Array(walls));

/** где стоят башни вокруг трёх точек в трёх качествах */
const spots = Array.from({ length: 200 }, () => [dice.between(-6000, 6000), dice.between(-6000, 6000), dice.between(-4, 4), dice.between(0.5, 1.5)]);
const meshes: any[] = [];
const mesh = (geometry: any, capacity: number) => {
  const attribute = () => {
    const array = new Float32Array(capacity * 4);
    return { array, setXYZW: (i: number, ...numbers: number[]) => array.set(numbers, i * 4) };
  };
  meshes.push({ userData: {}, geometry: { attributes: { iA: attribute(), iB: attribute() }, instanceCount: 0 } });
  return meshes.at(-1);
};
const steps = createTowerLods({ proto: (() => 0) as any, mesh } as any, spots, powerPylonBuilder, [[300, 2000], [700, 4000], [1500, 9000]]);
let step = steps.next();
while (!step.done) step = steps.next();
const splits = [[0, 0, 0], [3000, -2000, 1], [-4000, 500, 2]].map(([x, y, quality]) => {
  (step.value as any)(x, y, quality);
  return meshes.map(({ geometry }) => {
    const size = geometry.instanceCount * 4;
    return [geometry.instanceCount, digest(geometry.attributes.iA.array.slice(0, size)), digest(geometry.attributes.iB.array.slice(0, size))];
  });
});

const prints = {
  models: Object.fromEntries(Object.entries(models).map(([name, geometry]) => [name, print(geometry)])),
  towers: Object.fromEntries(Object.entries(towers).map(([name, geometry]) => [name, print(geometry)])),
  posts: [posts[0].length / 4, ...posts.map(digest)],
  splits,
};
writeFileSync(new URL('../crates/world/tests/prop_models.json', import.meta.url), `${JSON.stringify(prints, null, 1)}\n`);
console.log(Object.keys(prints.models).length, posts[0].length / 4, JSON.stringify(splits));
