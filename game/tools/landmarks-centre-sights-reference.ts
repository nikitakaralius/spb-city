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
};

/** круг вокруг первой вершины: внутри него памятник виден не весь */
const circleAround = (build: (mesh: Mesh) => unknown) => {
  const mesh = new MeshBuilder();
  build(mesh);
  return [Math.round(mesh.positions[0]), Math.round(-mesh.positions[2]), 30];
};

const prints: Record<string, { near: number[]; print: string }> = {};
for (const [name, build] of Object.entries(sights)) {
  const near = circleAround(build);
  prints[name] = { near, print: printLandmark(build, near) };
}
writeFileSync(new URL('../crates/city/tests/landmarks_centre_sights.json', import.meta.url), `${JSON.stringify(prints, null, 2)}\n`);
console.log(prints);
