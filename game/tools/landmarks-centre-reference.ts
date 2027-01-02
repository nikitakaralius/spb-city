/** Снимает отпечатки памятников центра. Кладёт в crates/city/tests/landmarks_centre.json. */
import { readFileSync, writeFileSync } from 'node:fs';
import { MeshBuilder } from '../../client/src/engine/shared/geometry/mesh-builder.ts';
import { vectorLength } from '../../client/src/engine/shared/math/vector-length.ts';
import { bakeAmbientOcclusion, makeHeightProfile } from '../../client/src/engine/worker/geometry/mesh-processing.ts';
import { addPortico } from '../../client/src/engine/worker/landmarks/facade-kit.ts';
import { buildFacade } from '../../client/src/engine/worker/landmarks/facade-kit/build-facade.ts';
import { buildWinterPalaceFacades } from '../../client/src/engine/worker/landmarks/facade-kit/build-winter-palace-facades.ts';
import * as kit from '../../client/src/engine/worker/landmarks/facade-kit/kit.ts';
import { addClockFace, addFlatRoof, alignToEdge } from '../../client/src/engine/worker/landmarks/famous-buildings/kit.ts';
import { createCellCollector } from '../../client/src/engine/worker/tiles/worker-pipeline/create-cell-collector.ts';
import { createDice, createDigest } from './lib/digest.ts';
import { printLandmark } from './lib/landmark-prints.ts';
import type { Dice, Mesh } from './lib/landmark-prints.ts';

const CENTRE = [300, 300, 900];
const prints: Record<string, string> = {};
const record = (name: string, build: (mesh: Mesh) => unknown, near = CENTRE) => {
  prints[name] = printLandmark(build, near);
};

const request = JSON.parse(readFileSync(new URL('../../client/tests/engine/requests/landmarks.json', import.meta.url), 'utf8'));
const colorOf = (dice: Dice) => [dice.below(256), dice.below(256), dice.below(256)];
const flag = (dice: Dice) => dice.below(2) == 1;

const placed = (seed: number, rounds: number, draw: (mesh: Mesh, dice: Dice) => void) => (mesh: Mesh) => {
  const dice = createDice(seed);
  for (let round = 0; round < rounds; round++) {
    mesh.at(dice.between(-900, 900), dice.between(-900, 900), dice.between(-360, 360));
    draw(mesh, dice);
  }
};

record('parts', placed(1, 150, (mesh, dice) => {
  const color = colorOf(dice);
  const [x, y, z] = [dice.between(-20, 20), dice.between(0, 20), dice.between(-5, 5)];
  kit.addPediment(mesh, x, y, dice.between(1, 12), dice.between(0.4, 4), z - 1, z + 1, color, flag(dice));
  kit.addWindow(mesh, x, y, dice.between(0.5, 3), dice.between(1, 5), z);
  kit.addWindow(mesh, x, y, dice.between(0.5, 3), dice.between(3, 5), z, { r: dice.between(0.2, 1.4), uv: [3, 5], frameWidth: 0.34, frameColor: color, depth: 0.2, segments: 7, sill: 1 });
  kit.addColumn(mesh, x, y, z, dice.between(0.2, 1), dice.between(5, 12));
  kit.addColumn(mesh, x, y, z, dice.between(0.2, 1), dice.between(5, 12), color, color, 8);
  kit.addColumn(mesh, x, y, z, dice.between(0.2, 1), dice.between(5, 12), color, [1, 2, 3], 7);
  const from = dice.between(-20, 0);
  kit.addBalustrade(mesh, from, from + dice.between(0.3, 9), y, z, color, dice.between(0.8, 1.3), dice.between(0.3, 0.8));
}));

record('porticoes', placed(2, 60, (mesh, dice) => {
  const color = colorOf(dice);
  const [x, width, count] = [dice.between(-20, 20), dice.between(5, 30), 2 + dice.below(8)];
  addPortico(mesh, x, width, count, dice.between(0, 5), dice.between(5, 12), dice.between(0.3, 0.8));
  addPortico(mesh, x, width, count, dice.between(0, 5), dice.between(5, 12), dice.between(0.3, 0.8), {
    z: dice.between(0, 1),
    out: dice.between(1, 4),
    tympanumColor: color,
    trimColor: colorOf(dice),
    entablatureHeight: dice.between(1, 3),
    g: flag(dice) ? 0 : dice.between(1, 5),
    hasRelief: flag(dice),
    step: flag(dice),
    relief: color,
    cap: color,
    back: dice.between(0, 6),
  });
}));

record('facades', (mesh) => {
  const dice = createDice(3);
  const ornaments = [0, 't', 'a', 'x', 'b', 'k', 's'];
  for (let round = 0; round < 60; round++) {
    const line = [[dice.between(-900, 900), dice.between(-900, 900)]];
    let heading = dice.between(-3, 3);
    for (let i = 1 + dice.below(5); i > 0; i--) {
      const [x, y] = line.at(-1)!;
      const length = dice.between(3, 40);
      line.push([x + Math.cos(heading) * length, y + Math.sin(heading) * length]);
      heading += dice.between(-0.8, 0.8);
    }
    const wallHeight = dice.between(8, 20);
    const facade = buildFacade(mesh, line, {
      wallHeight,
      depth: dice.between(0.2, 0.6),
      wallColor: colorOf(dice),
      bayWidth: dice.between(2.5, 6),
      w: colorOf(dice),
      floorRows: [0, 1, 2].map((floor) => [1 + floor * 4, dice.between(0.8, 2), dice.between(1.5, 3.5), flag(dice) ? 0.4 : 0, ornaments[dice.below(7)]] as never),
      belt: [[4, 0.3, 0.2], [8, 0.4, 0.5, colorOf(dice), 1]],
      startMargin: dice.between(0, 2),
      endMargin: dice.between(0, 2),
      skip: flag(dice) ? (offset, index, count) => offset > 30 || index == count - 2 : undefined,
      back: [0, 6, 9][round % 3],
      roof: flag(dice) ? colorOf(dice) : undefined,
      slope: round % 3 == 2 ? { z: wallHeight + 5, a: flag(dice) ? [line[0][0] + 3, line[0][1] + 9] : undefined, b: flag(dice) ? [line[0][0] + 30, line[0][1] + 9] : undefined } : undefined,
      plinth: flag(dice) ? [0.8, colorOf(dice)] : undefined,
      windowSegments: flag(dice) ? 6 : undefined,
      windowFrameWidth: flag(dice) ? 0.3 : undefined,
      uv: flag(dice) ? [3, 6] : undefined,
      cols: flag(dice) ? [0.5, 20.5, 5, 7, 0.4, 2.2] : undefined,
      hasBalustrade: flag(dice),
    });
    for (const offset of facade.at) {
      facade.go(offset);
      mesh.box(0, 1, 0, 2, 2, 2, 15, [facade.totalLength, 0, 0]);
    }
    facade.strip(0.2, 0.9, 3, 4, [9, 9, 9], 2, 4);
  }
});

record('kit', (mesh) => {
  const dice = createDice(4);
  for (let round = 0; round < 40; round++) {
    const [x, y] = [dice.between(-900, 900), dice.between(-900, 900)];
    const length = alignToEdge(mesh, [x, y], [x + dice.between(-50, 50), y + dice.between(-50, 50)], flag(dice) ? dice.between(-5, 5) : 0);
    addClockFace(mesh, 0, length / 4, 1, dice.between(0.5, 3));
    const corners = 3 + dice.below(9);
    const outline = Array.from({ length: corners }, (_, i) => {
      const radius = dice.between(5, 30);
      return [x + Math.cos((i / corners) * 6.2832) * radius, y + Math.sin((i / corners) * 6.2832) * radius];
    });
    addFlatRoof(mesh, outline, 12, 3, colorOf(dice));
  }
});

record('winter-palace', (mesh) => buildWinterPalaceFacades(mesh, request.win), [-150, 100, 120]);

const meshViews = (mesh: Mesh) => ({
  positions: mesh.positions.subarray(0, mesh.vertexCount * 4),
  normals: mesh.normals.subarray(0, mesh.vertexCount * 4),
  colors: mesh.colors.subarray(0, mesh.vertexCount * 4),
  uvs: mesh.uvs.subarray(0, mesh.vertexCount * 2),
  indices: mesh.indices.a.subarray(0, mesh.indices.length),
  farIndices: mesh.indices.farIndices && mesh.indices.farIndices.a.subarray(0, mesh.indices.farIndices.length),
});

/** большая сетка: дворец и россыпь плоскостей, у части рисунок далеко от нуля */
const bigMesh = () => {
  MeshBuilder.farDetailFactor = 1;
  const mesh = new MeshBuilder();
  buildWinterPalaceFacades(mesh, request.win);
  const dice = createDice(5);
  for (let i = 0; i < 9000; i++) {
    mesh.at(dice.between(-400, 400), dice.between(-400, 400), dice.between(-360, 360));
    const [width, height] = [dice.between(0.05, 9), dice.between(0.05, 9)];
    const shift = i % 3 ? 0 : dice.between(-900, 900);
    const vertex = (x: number, y: number) => mesh.addVertex(x, y, 0, dice.between(-1, 1), 0.3, 1, 15 + (i % 3), [i, i, i], x + shift, y - shift);
    const corners = [vertex(0, 0), vertex(width, 0), vertex(width, height), vertex(0, height)] as const;
    mesh.addQuad(...corners);
  }
  MeshBuilder.farDetailFactor = false;
  return mesh;
};

for (const filter of ['all', 'wanted', 'near']) {
  const collector = createCellCollector(0);
  if (filter == 'wanted') collector.wantedCells = new Set([-1 * 4096 - 1, -2 * 4096 - 1, 2]);
  if (filter == 'near') collector.near = (cell, level) => vectorLength(cell.x + 100, cell.z + 100) < [200, 420][level];
  // отбор клеток портит список вершин, поэтому сетка каждый раз новая
  for (let i = 0; i < 2; i++) collector.addMesh(meshViews(bigMesh()));
  const digest = createDigest();
  for (const [key, cell] of collector.cells) {
    digest.number(key).number(cell.indexCount).number(cell.x).number(cell.z).numbers(cell.b);
    for (const parts of cell.partsByLevel) {
      digest.number(Math.min(1, parts.length));
      for (const key of ['positions', 'normals', 'colors', 'uvs'] as const) for (const part of parts) for (const number of part[key]) digest.number(number);
      for (let set = 0; set < (parts[0]?.indices.length ?? 0); set++) {
        let first = 0;
        for (const part of parts) {
          for (const index of part.indices[set]) digest.number(index + first);
          first += part.normals.length / 4;
        }
      }
    }
  }
  prints[`cells-${filter}`] = digest.hex;
}

{
  const digest = createDigest();
  const views = meshViews(bigMesh());
  const occlusion = bakeAmbientOcclusion(views.positions, views.normals, views.indices, 18);
  digest.numbers(occlusion.filter((_, i) => i % 4 == 0));
  prints.occlusion = digest.hex;
}

{
  const digest = createDigest();
  for (const profile of [[], [[0, 1], [0.3, 6], [0.8, 5], [1, 2]]]) {
    const height = makeHeightProfile(profile);
    for (let t = -0.2; t < 1.3; t += 0.01) digest.number(height(t));
  }
  prints.heights = digest.hex;
}

writeFileSync(new URL('../crates/city/tests/landmarks_centre.json', import.meta.url), `${JSON.stringify(prints, null, 2)}\n`);
console.log(prints);
