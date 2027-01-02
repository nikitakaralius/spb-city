/** Снимает отпечатки мелочей вокруг мест, стен и расчисток. Кладёт в crates/world/tests/sights/details.json. */
import { mkdirSync, writeFileSync } from 'node:fs';
import { MeshBuilder } from '../../client/src/engine/shared/geometry/mesh-builder.ts';
import { austrianSquareDetail } from '../../client/src/engine/page/landmarks/austrian-square.ts';
import { buildDatsanYard, buildLatticePanel } from '../../client/src/engine/page/landmarks/datsan-yard.ts';
import { fortressDetails } from '../../client/src/engine/page/landmarks/fortress-details.ts';
import { detailClearings, detailColliders } from '../../client/src/engine/page/landmarks/local-details.ts';
import { bridgeWallSegments } from '../../client/src/engine/page/landmarks/nevsky-bridge.ts';
import { embankmentDetails } from '../../client/src/engine/page/landmarks/park-300-embankment.ts';
import { southernDetails } from '../../client/src/engine/page/landmarks/southern-details.ts';
import { elaginDetails } from '../../client/src/engine/shared/landmarks/elagin-palace.ts';
import { createDigest } from './lib/digest.ts';

const prints: Record<string, string> = {};
const record = (name: string, run: (digest: ReturnType<typeof createDigest>) => void) => {
  const digest = createDigest();
  run(digest);
  prints[name] = digest.hex;
};

const datsan = { x: -3335, y: 4945, r: 45, see: [150, 230, 300], build: buildDatsanYard };
const details = [datsan, ...fortressDetails, ...elaginDetails, ...embankmentDetails, ...southernDetails, austrianSquareDetail];
details.forEach((detail, index) =>
  record(`detail ${index}`, (digest) => {
    digest.numbers([detail.x, detail.y, detail.r, ...detail.see]);
    const mesh = new MeshBuilder();
    mesh.buildLatticePanel = buildLatticePanel;
    for (const _ of detail.build(mesh));
    const { positions, normals, colors, uvs, indices } = mesh.packGeometry('subarray');
    for (const numbers of [positions, normals, colors, uvs, indices]) digest.numbers(numbers);
    console.log(index, 'вершин:', mesh.vertexCount);
  }),
);
record('clearings', (digest) => {
  for (const [x, y, radius, wires] of detailClearings) digest.numbers([x, y, radius, wires ?? -1]);
});
record('walls', (digest) => {
  for (const wall of detailColliders()) digest.numbers(wall);
});
record('bridge walls', (digest) => {
  for (const [x0, y0, x1, y1, top, bottom] of bridgeWallSegments()) {
    digest.numbers([x0, y0, x1, y1, top ?? Infinity, bottom ?? -Infinity]);
  }
});

const folder = new URL('../crates/world/tests/sights/', import.meta.url);
mkdirSync(folder, { recursive: true });
writeFileSync(new URL('details.json', folder), `${JSON.stringify(prints, null, 2)}\n`);
