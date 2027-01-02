/** Снимает отпечатки статуй, колонн и мелких памятников. Кладёт в crates/shared/tests/landmarks.json. */
import { writeFileSync } from 'node:fs';
import { MeshBuilder } from '../../client/src/engine/shared/geometry/mesh-builder.ts';
import { buildLatticePanel } from '../../client/src/engine/page/landmarks/datsan-yard.ts';
import { strelnaPavedAreas } from '../../client/src/engine/shared/landmarks/datsan-yard.ts';
import * as elagin from '../../client/src/engine/shared/landmarks/elagin-palace.ts';
import { extrudeOutline } from '../../client/src/engine/shared/landmarks/fortress-details.ts';
import { chainLines, embankmentPavedAreas } from '../../client/src/engine/shared/landmarks/park-300-embankment.ts';
import { heavyPoles, lightPoles, mastWarningLights, southernClearings } from '../../client/src/engine/shared/landmarks/southern-details.ts';
import * as statues from '../../client/src/engine/shared/landmarks/statues.ts';
import { createLandmarkTops, createTopsCollector } from '../../client/src/engine/shared/landmarks/tops.ts';
import { createDice, createDigest } from './lib/digest.ts';
import type { StatueOptions } from '../../client/src/engine/shared/landmarks/statues/kit.ts';

type Dice = ReturnType<typeof createDice>;
type Digest = ReturnType<typeof createDigest>;
type Mesh = InstanceType<typeof MeshBuilder>;
type Spot = [x: number, y: number, z: number];

/** как строить: без дальней сетки, с ней, с грубой и только рядом */
const SETTINGS = [
  { near: null, far: false },
  { near: null, far: 1 },
  { near: [0, 0, 600], far: 3 },
] as const;
const ROUNDS = 60;
const prints: Record<string, string> = {};
let seed = 700;

const digestMesh = (digest: Digest, mesh: Mesh) => {
  const { positions, normals, colors, uvs, indices } = mesh.packGeometry('subarray');
  for (const numbers of [positions, normals, colors, uvs, indices]) digest.numbers(numbers);
  const far = mesh.indices.farIndices;
  if (far) digest.numbers(far.a.subarray(0, far.length));
};

const record = (name: string, run: (digest: Digest) => void) => {
  const digest = createDigest();
  run(digest);
  prints[name] = digest.hex;
};

const withSettings = (run: () => void) => {
  for (const { near, far } of SETTINGS) {
    MeshBuilder.near = near && [...near];
    MeshBuilder.farDetailFactor = far;
    run();
  }
  MeshBuilder.near = null;
  MeshBuilder.farDetailFactor = false;
};

interface Cast {
  spot: Spot;
  scale: number;
  turn: number;
  material: number;
  color: number[];
}

const MATERIALS = [23, 15, 34, 16, 35];
const recordModel = (name: string, draw: (mesh: Mesh, cast: Cast, dice: Dice) => void) => {
  seed++;
  const ownSeed = seed;
  let vertices = 0;
  record(name, (digest) =>
    withSettings(() => {
      const dice = createDice(ownSeed);
      const mesh = new MeshBuilder();
      for (let round = 0; round < ROUNDS; round++) {
        const [mapX, mapY, degrees] = [dice.between(-500, 500), dice.between(-500, 500), dice.between(-360, 360)];
        mesh.at(mapX, mapY, degrees);
        const spot: Spot = [dice.between(-20, 20), dice.between(0, 24), dice.between(-20, 20)];
        const [scale, turn] = [dice.between(0.3, 3), dice.between(-4, 4)];
        const material = MATERIALS[dice.below(5)];
        const color = [dice.below(256), dice.below(256), dice.below(256)];
        draw(mesh, { spot, scale, turn, material, color }, dice);
      }
      vertices += mesh.vertexCount;
      digestMesh(digest, mesh);
    }),
  );
  console.log(name, 'вершин:', vertices);
};

const flag = (dice: Dice) => dice.below(2) as 0 | 1;
const detail = (dice: Dice) => [undefined, 0, 1][dice.below(3)] as StatueOptions['isLowDetail'];
const arm = (dice: Dice) => [0, 1, 'up'][dice.below(3)] as StatueOptions['arm'];

recordModel('statue', (mesh, { spot, scale, turn, material, color }, dice) => {
  const options: StatueOptions = { isLowDetail: detail(dice), arm: arm(dice), arm2: arm(dice), beard: flag(dice), wreath: flag(dice), wing: flag(dice) };
  Object.assign(options, { cloak: flag(dice), cloth: flag(dice), robe: flag(dice), nude: [undefined, 0, 1][dice.below(3)], seat: flag(dice), stride: flag(dice) });
  options.isAtlant = +(dice.below(5) == 0) as 0 | 1;
  statues.addStatue(mesh, ...spot, scale, turn, material, color, options);
});
recordModel('horse', (mesh, { spot, scale, material, color }, dice) => {
  const rearAngle = dice.below(2) ? dice.between(-0.3, 0.9) : 0;
  const options: StatueOptions = { isLowDetail: detail(dice), step: flag(dice), saddle: flag(dice), tack: flag(dice) };
  if (dice.below(2)) options.rein = [dice.between(-0.2, 0.6), dice.between(1.6, 2.4), dice.between(-0.2, 0.2)];
  statues.addHorse(mesh, ...spot, scale, rearAngle, material, color, options);
});
recordModel('lion', (mesh, { spot, scale, turn, material, color }, dice) => {
  const pose = ['sit', 'lie', 'walk'][dice.below(3)];
  statues.addLion(mesh, ...spot, scale, turn, material, color, { pose, ball: flag(dice), wing: flag(dice) });
});
recordModel('sphinx', (mesh, { spot, scale, turn, material, color }) => statues.addSphinx(mesh, ...spot, scale, turn, material, color));
recordModel('bust', (mesh, { spot, scale, turn, material, color }, dice) => {
  statues.withFarBox(statues.addStatueBust)(mesh, ...spot, scale, turn, material, color, { beard: flag(dice), wreath: flag(dice) });
});
recordModel('roofFigure', (mesh, { spot, scale, material, color }, dice) => {
  const variant = dice.below(4);
  const options: StatueOptions = { isLowDetail: detail(dice), wing: flag(dice), arm: flag(dice) };
  statues.addRoofFigure(mesh, ...spot, scale, material, color, variant as 0, options);
});
recordModel('glory', (mesh, { spot, scale, material, color }, dice) => {
  statues.withFarBox(statues.addWingedGlory)(mesh, ...spot, scale, dice.below(2) ? 1 : -1, material, color);
});
recordModel('eagle', (mesh, { spot, scale, material, color }) => {
  statues.withFarBox(statues.addDoubleEagle)(mesh, ...spot, scale, material, color);
});
recordModel('column', (mesh, { spot, scale, material, color }, dice) => {
  const height = dice.between(5, 20);
  const options: statues.ColumnShaftOptions = { isFluted: flag(dice) };
  if (dice.below(2)) options.cap = dice.between(0.5, 2);
  if (dice.below(2)) Object.assign(options, { baseMaterial: 2, baseColor: [100, 90, 80] });
  if (dice.below(2)) Object.assign(options, { capitalMaterial: 11, capitalColor: [226, 168, 62] });
  statues.addColumnShaft(mesh, ...spot, scale * 0.4, height, material, color, options);
});
recordModel('capital', (mesh, { spot, scale, material, color }, dice) => {
  const y = spot[1] * 3;
  statues.addCapital(mesh, spot[0], y, spot[2], scale * 0.4, scale, material, color, flag(dice));
});
recordModel('outline', (mesh, { scale, material, color }, dice) => {
  const count = 3 + dice.below(8);
  const points = Array.from({ length: count }, (_, i) => [Math.cos((i / count) * 6) * scale, Math.sin((i / count) * 6) * scale]);
  const back = dice.between(-1, 1);
  const front = back + dice.between(0.1, 1);
  extrudeOutline(mesh, points, back, front, color, material);
});

const collectors: Mesh[] = [];
elagin.elaginDetails.forEach((place, index) => {
  const name = ['palace', 'spit'][index] ?? `feeder${index - 2}`;
  record(name, (digest) =>
    withSettings(() => {
      if (MeshBuilder.near) MeshBuilder.near = [place.x, place.y, 600];
      const mesh = new MeshBuilder();
      mesh.buildLatticePanel = buildLatticePanel;
      for (const _ of place.build(mesh));
      digestMesh(digest, mesh);
      if (MeshBuilder.farDetailFactor === false) collectors.push(mesh);
    }),
  );
});

record('tops', (digest) => {
  const all = createLandmarkTops();
  for (const mesh of collectors) {
    const collector = createTopsCollector();
    const { positions, indices } = mesh.packGeometry('subarray');
    collector.add({ positions, indices });
    const pack = collector.pack();
    all.add(pack);
    pack.keys.forEach((key, i) => digest.numbers([(key % 65536) - 32768, Math.floor(key / 65536) - 32768, pack.heights[i]]));
  }
  for (let x = -2600; x < -2500; x += 2.7) for (let y = 4440; y < 4540; y += 2.7) digest.number(all.at(x, y));
});

record('places', (digest) => {
  for (const { x, y, r, see } of elagin.elaginDetails) digest.numbers([x, y, r, ...see]);
  for (const [x, y, radius, wires = 0] of [...elagin.elaginClearings, ...southernClearings]) digest.numbers([x, y, radius, wires]);
  for (const areas of [elagin.spitPavedAreas, strelnaPavedAreas, embankmentPavedAreas]) for (const { outline } of areas) digest.numbers(outline);
  for (const line of chainLines) digest.numbers(line.flat());
  for (const light of mastWarningLights) digest.numbers(light);
  for (const pole of [...heavyPoles, ...lightPoles]) digest.numbers(pole);
});

writeFileSync(new URL('../crates/shared/tests/landmarks.json', import.meta.url), `${JSON.stringify(prints, null, 1)}\n`);
