/** Снимает отпечатки сеток машин, автобусов, трамваев и судов. Кладёт в crates/world/tests/traffic_models.json. */
import { writeFileSync } from 'node:fs';
import { buildPropGeometry } from '../../client/src/engine/page/props/build-shape.ts';
import { buildCarModels } from '../../client/src/engine/page/traffic/car-paint.ts';
import { registerServiceCars } from '../../client/src/engine/page/traffic/car-models.ts';
import { registerShips } from '../../client/src/engine/page/traffic/ships.ts';
import { addTramModels, registerTransit } from '../../client/src/engine/page/traffic/transit-models.ts';
import { createDigest } from './lib/digest.ts';

const models: any = {};
buildCarModels(models, buildPropGeometry);
registerServiceCars(models, buildPropGeometry);
registerTransit(models, buildPropGeometry);
registerShips(models, buildPropGeometry);
addTramModels(models, buildPropGeometry);

/** число вершин, число индексов, отпечатки мест, нормалей, цветов и индексов */
const print = (geometry: any) => {
  const arrays = [geometry.attributes.position.array, geometry.attributes.normal.array, geometry.attributes.color.array, geometry.index.array];
  return [arrays[0].length / 3, arrays[3].length, ...arrays.map((values) => createDigest().numbers(values).hex)];
};

const prints: Record<string, unknown> = {};
for (const [name, geometry] of Object.entries({ farCar: models.carFar, door: models.door, salon: models.salon, gull: models.gull })) {
  prints[name] = print(geometry);
}
for (let kind = 0; kind < models.kinds.length; kind++) {
  prints[`${kind} medium`] = print(models.kinds[kind]);
  prints[`${kind} low`] = print(models.kindsLo[kind]);
  if (models.hero[kind]) prints[`${kind} full`] = print(models.hero[kind]());
}
writeFileSync(new URL('../crates/world/tests/traffic_models.json', import.meta.url), `${JSON.stringify(prints, null, 1)}\n`);
console.log(Object.keys(prints).length);
