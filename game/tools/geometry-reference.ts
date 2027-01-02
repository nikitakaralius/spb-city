/** Снимает отпечатки сеток, которые строит сборщик игры на случайных размерах. Кладёт в crates/shared/tests/geometry.json. */
import { writeFileSync } from 'node:fs';
import { deflateRawSync } from 'node:zlib';
import { addInscription } from '../../client/src/engine/shared/geometry/lettering.ts';
import { facadeTrimBuilders } from '../../client/src/engine/shared/geometry/facade-trim.ts';
import { MeshBuilder } from '../../client/src/engine/shared/geometry/mesh-builder.ts';
import { meshColumnLayout, viewMeshBuffer } from '../../client/src/engine/shared/geometry/mesh-unpack.ts';
import { GILT_COLOR, addFlatPolygon, addMedallion, addWallSlab } from '../../client/src/engine/shared/geometry/relief-primitives.ts';
import { withPlacement } from '../../client/src/engine/shared/landmarks/statues/kit.ts';
import { buildPropGeometry } from '../../client/src/engine/page/props/build-shape.ts';
import { createDice, createDigest } from './lib/digest.ts';

type Dice = ReturnType<typeof createDice>;
type Digest = ReturnType<typeof createDigest>;
type Mesh = InstanceType<typeof MeshBuilder>;

const ROUNDS = 120;
/** как строить: без дальней сетки, с ней, с грубой и только рядом */
const SETTINGS = [
  { near: null, far: false },
  { near: null, far: 1 },
  { near: [0, 0, 600], far: 3 },
] as const;

const prints: Record<string, string> = {};
let seed = 100;

const digestMesh = (digest: Digest, mesh: Mesh) => {
  const { positions, normals, colors, uvs, indices } = mesh.packGeometry('subarray');
  for (const numbers of [positions, normals, colors, uvs, indices]) digest.numbers(numbers);
  const far = mesh.indices.farIndices;
  if (far) digest.numbers(far.a.subarray(0, far.length));
};

const record = (name: string, draw: (mesh: Mesh, dice: Dice, round: number) => void) => {
  const digest = createDigest();
  seed++;
  for (const { near, far } of SETTINGS) {
    MeshBuilder.near = near && [...near];
    MeshBuilder.farDetailFactor = far;
    const dice = createDice(seed);
    const mesh = new MeshBuilder();
    for (let round = 0; round < ROUNDS; round++) {
      const [x, y, degrees] = [dice.between(-500, 500), dice.between(-500, 500), dice.between(-360, 360)];
      mesh.at(x, y, degrees);
      draw(mesh, dice, round);
    }
    digestMesh(digest, mesh);
    for (const solid of mesh.solids) digest.numbers(solid);
  }
  MeshBuilder.near = null;
  MeshBuilder.farDetailFactor = false;
  prints[name] = digest.hex;
};

const spot = (dice: Dice, reach = 20) => {
  const x = dice.between(-reach, reach);
  const y = dice.between(0, reach);
  const z = dice.between(-reach, reach);
  return [x, y, z] as [number, number, number];
};
const paint = (dice: Dice) => {
  const r = dice.between(0, 300);
  const g = dice.between(-20, 255);
  return [r, g, dice.below(256)];
};
/** размеры от крошечных до больших: на них и ветвится дальняя сетка */
const size = (dice: Dice) => dice.unit() ** 3 * 30 + 0.02;
const profileOf = (dice: Dice, count: number) => {
  let height = dice.between(0, 1);
  return Array.from({ length: count }, (_, i) => {
    if (i % 4 != 3) height += size(dice) / 4;
    return [i % 5 == 4 ? 0 : size(dice) / 3, height];
  });
};

record('block', (mesh, dice, round) => {
  const [x, y, z] = spot(dice, 4);
  const [width, height, depth] = [size(dice), size(dice), size(dice)];
  mesh.box(x, y, z, width, height, depth, round % 40, paint(dice), round % 3 ? undefined : dice.below(256));
  mesh.solid(x, z, width, depth).round(x, z, width);
});

record('lathe', (mesh, dice, round) => {
  const [x, y, z] = spot(dice);
  const profile = profileOf(dice, 2 + dice.below(9));
  mesh.lathe(x, y, z, profile, round % 40, paint(dice), {
    segments: round % 4 ? 3 + dice.below(30) : undefined,
    scaleX: dice.between(0.3, 2),
    scaleZ: dice.between(0.3, 2),
    startAngle: dice.between(-3, 3),
    arc: round % 3 ? undefined : dice.between(0.4, 6),
    twist: round % 5 ? 0 : dice.between(-1, 1),
    alpha: 200,
    flat: round % 2 ? 1 : 0,
    hard: round % 7 < 3 ? 1 : 0,
    uv: round % 4 == 2 ? 'turn' : undefined,
    uRepeats: 5,
    vRepeats: 3,
  } as Parameters<Mesh['lathe']>[6]);
  mesh.lathe(x, y, z, profile, round % 40, paint(dice));
});

record('turned', (mesh, dice) => {
  const [x, y, z] = spot(dice);
  const color = paint(dice);
  mesh.col(x, y, z, size(dice) / 10, size(dice), 16, color);
  const end = spot(dice);
  mesh.cols(x, z, end[0], end[2], 1 + dice.below(4), y, 0.3, 5, 16, color);
  mesh.dome(x, y, z, size(dice), size(dice), 9, color);
  mesh.dome(x, y, z, size(dice), size(dice), 9, color, { segments: 10, flat: 1 });
  mesh.onion(x, y, z, size(dice), size(dice), 9, color);
  mesh.onion(x, y, z, size(dice), size(dice), 9, color, { segments: 9, withoutCross: 1 });
  mesh.cross(x, y, z, size(dice));
  mesh.ball(x, y, z, size(dice) / 4, size(dice) / 4, size(dice) / 4, 7, color);
  mesh.ball(x, y, z, 1, 2, 1, 7, color, 9);
});

record('flat', (mesh, dice, round) => {
  const [x, y, z] = spot(dice);
  const color = paint(dice);
  mesh.addPediment(x, y, z, size(dice), size(dice), size(dice), 4, color, round % 2 ? 0 : dice.between(-3, 3));
  const corners = [spot(dice), spot(dice), spot(dice), spot(dice)];
  mesh.face(corners, spot(dice), 5, color).plate(corners, 6, color);
  const [from, to] = [spot(dice), spot(dice)];
  mesh.beam(...from, ...to, 0.3, 0.4, 0.1, 0.2, 6, color);
});

record('tube', (mesh, dice, round) => {
  const color = paint(dice);
  const [from, to] = [spot(dice, 6), spot(dice, 6)];
  const radius = size(dice) / 20;
  mesh.bar(...from, ...to, radius, 23, color);
  mesh.bar(...from, ...to, radius, 23, color, radius / 2);
  const sections = Array.from({ length: 2 + dice.below(5) }, () => [...spot(dice, 6), size(dice) / 10]);
  mesh.tube(sections, 8, color);
  mesh.tube(
    sections.map((section) => [...section, size(dice) / 10]),
    8,
    color,
    { segments: 3 + dice.below(12), sub: 1 + dice.below(5), open: round % 2 ? 1 : 0, uRepeats: round % 3 ? undefined : 4, referenceAxis: round % 4 ? undefined : [0, 0, 1] },
  );
  mesh.rail(sections.map(([x, , z]) => [x, z]), from[1], 1.05, color);
});

record('large', (mesh, dice, round) => {
  const color = paint(dice);
  const stations = Array.from({ length: 5 }, (_, i) => [i * 8 - 16, dice.between(1, 4), dice.between(1, 5), dice.between(3, 6)]);
  mesh.hull(stations, 1.5, color, round % 2 ? {} : { belowWaterlineColor: [1, 2, 3], deck: [4, 5, 6] });
  const [x, y, z] = spot(dice);
  const opening = dice.between(1, 4);
  mesh.arch(x, y, z, opening + size(dice), 9, size(dice), opening, dice.between(4, 7), 12, color, round % 2 ? {} : { in: [1, 2, 3], trimColor: [4, 5, 6] });
  if (round % 10 == 0) mesh.plane(color);
});

record('farBox', (mesh, dice) => {
  const firstVertex = mesh.vertexCount;
  const [x, y, z] = spot(dice);
  mesh.mute(() => mesh.ball(x, y, z, size(dice), size(dice), size(dice), 34, paint(dice)));
  mesh.post(firstVertex);
  withPlacement(mesh, x, z, dice.between(-3, 3), () => mesh.box(1, 2, 3, 4, 5, 6, 7, [8, 9, 10]));
});

record('relief', (mesh, dice, round) => {
  const [x, y, z] = spot(dice);
  const color = paint(dice);
  addWallSlab(mesh, x, y, size(dice), size(dice), z, z + size(dice) / 20, color, 15, round % 8);
  addWallSlab(mesh, x, y, size(dice), size(dice), z, z + 1, color);
  const reach = size(dice);
  const outline = Array.from({ length: 6 }, (_, i) => [x + Math.cos(i) * reach, y + Math.sin(i) * size(dice)]);
  addFlatPolygon(mesh, outline, z, color);
  addFlatPolygon(mesh, outline, z, color, 7, [3, 2], 90);
  addMedallion(mesh, x, y, z, size(dice) / 5, size(dice) / 5, color, 0.2, 8);
  addMedallion(mesh, x, y, z, size(dice) / 5, size(dice) / 5, GILT_COLOR);
});

const WORDS = ['АЯЙЖ-ШЩ', 'ПОДЪЁМ 1947', 'ЦЫПЛЁНОК', 'ЭХ ЮЗЕФ БГ', 'КМНРСТУ ЧЬ0'];
record('inscription', (mesh, dice, round) => {
  const [origin, direction, outward] = [spot(dice), spot(dice, 1), spot(dice, 1)];
  addInscription(mesh, WORDS[round % 5], origin, direction, outward, dice.between(0.3, 9), 11, paint(dice));
});

const limited = createDigest();
const parts: Mesh[] = [];
MeshBuilder.cap = 100;
MeshBuilder.farDetailFactor = 1;
MeshBuilder.big = (mesh) => {
  parts.push(mesh);
  digestMesh(limited, mesh);
  mesh.vertexCount = mesh.indices.length = mesh.indices.farIndices!.length = 0;
};
const long = new MeshBuilder();
for (let i = 0; i < 30; i++) long.at(i, 1, i).box(0, 0, 0, 3, 3, 3, 1, [1, 2, 3]);
digestMesh(limited, long);
limited.number(parts.length + 1);
prints.limited = limited.hex;
MeshBuilder.cap = 1 / 0;
MeshBuilder.big = null;
MeshBuilder.farDetailFactor = false;

const digestProp = (digest: Digest, geometry: ReturnType<typeof buildPropGeometry>) => {
  for (const name of ['position', 'normal', 'color']) digest.numbers(geometry.getAttribute(name).array);
  digest.numbers(geometry.index!.array);
};
for (const [name, draw] of Object.entries(facadeTrimBuilders)) {
  const digest = createDigest();
  digestProp(digest, buildPropGeometry(draw));
  prints[name] = digest.hex;
}
const props = createDigest();
const dice = createDice(77);
for (let round = 0; round < 60; round++) {
  const geometry = buildPropGeometry((shape) => {
    const tint = () => {
      const [r, g, b] = paint(dice);
      return [r, g, b, 0.5];
    };
    const [x, y, z] = spot(dice);
    shape.box(x, y, z, size(dice), size(dice), size(dice), tint());
    shape.box(x, y, z, size(dice), size(dice), size(dice), tint(), 0.5, 0.7);
    shape.cylinder(x, y, z, profileOf(dice, 5), tint());
    shape.cylinder(x, y, z, profileOf(dice, 5), tint(), 11, 0.5, 2);
    const rings = Array.from({ length: 4 }, (_, ring) => Array.from({ length: 7 }, (_, i) => [Math.cos(i) * size(dice), Math.sin(i) * 3, ring * (round % 2 ? 1 : -1)]));
    shape.loft(rings, tint(), round % 3 ? 1 : 0);
  });
  digestProp(props, geometry);
}
prints.props = props.hex;

const counts = [300, 77, 5];
const layout = meshColumnLayout(counts);
const bytesDice = createDice(78);
const bytes = new Uint8Array(layout.reduce((sum, [length, , width]) => sum + length * width, 0)).map(() => bytesDice.below(256));
const views = createDigest();
for (const view of viewMeshBuffer(counts, bytes.buffer)) views.numbers(view);
views.numbers(layout.flat()).numbers(meshColumnLayout([70000, 4]).flat());
prints.packed = views.hex;
const packed = { source: 'сетка '.repeat(50), deflated: deflateRawSync('сетка '.repeat(50)).toString('hex') };

writeFileSync(new URL('../crates/shared/tests/geometry.json', import.meta.url), `${JSON.stringify({ prints, packed }, null, 2)}\n`);
