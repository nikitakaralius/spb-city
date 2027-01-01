import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { beforeEach, test } from 'node:test';

import { packGuns } from '../../scripts/gun-models.ts';
import { RACKS } from '../../src/weapon/modules/catalog.ts';
import { matchesGolden } from '../support/golden.ts';
import { loadWeaponModels } from '../support/subjects/weapon-models.ts';
import { createWorld } from '../support/world.ts';
import type { MeshParts } from '../../src/weapon/models/unpack.ts';
import type { WeaponModels } from '../../src/weapon/models.ts';

const guns = JSON.parse(packGuns(new URL('../../models/', import.meta.url)));
const PARTS = ['frame', 'slide', 'magazine', 'hand'];
const GUNS = ['pistol', 'rifle', 'shotgun', 'beretta', 'mp9', 'apc9', 'scar', 'aa12', 'mrad', 'barrett', 'ak12', 'akm', 'vityaz', 'pp2000', 'saiga', 'svch'] as const;
/** Сменные модули и, если затвор передёргивают, отдельная правая рука. */
const EXTRA = Object.fromEntries(GUNS.map((name) => {
  const options = Object.values(RACKS[name]).flatMap((row) => row.options);
  const wanted = options.flatMap(({ part, hand, swaps = {} }) => [part, hand, ...Object.values(swaps).map((swap) => swap.part)]).filter((part) => part && !PARTS.includes(part)) as string[];
  return [name, [...new Set([...wanted, ...(name === 'mrad' ? ['right'] : [])])]];
}));

const pack = (...triangles: number[][]) => Buffer.from(Int16Array.from(triangles.flat()).buffer).toString('base64');
const RED = [1, 0, 0];
const GREEN = [0, 1, 0];
const tiny = {
  scale: 100,
  palette: [RED, GREEN],
  parts: { frame: pack([1, 0, 0, 0, 100, 0, 0, 0, 100, 0]), slide: pack([0, 0, 0, 0, 0, 0, 0, 0, 0, 0]), magazine: pack() },
};

let models: WeaponModels;

beforeEach(async () => {
  createWorld();
  models = await loadWeaponModels(guns);
});

const vertices = (data: number[]) => Array.from({ length: data.length / 9 }, (_, i) => data.slice(i * 9, i * 9 + 9));
const summary = (data: number[]) => {
  const points = vertices(data);
  const column = (i: number) => points.map((point) => point[i]);
  return {
    vertices: points.length,
    low: [0, 1, 2].map((i) => Math.min(...column(i))),
    high: [0, 1, 2].map((i) => Math.max(...column(i))),
    normals: [3, 4, 5].map((i) => column(i).reduce((sum, value) => sum + Math.abs(value), 0)),
    colors: [...new Set(points.map((point) => point.slice(6).join(' ')))],
    shape: createHash('sha256').update(data.map((value: number) => Math.round(value * 1e4) + 0).join()).digest('hex'),
  };
};
// Нулевая нормаль допустима: в исходных моделях есть вырожденные треугольники
const unitOrZeroNormals = (data: number[]) => vertices(data).map((v) => Math.hypot(v[3], v[4], v[5])).every((length) => length === 0 || Math.abs(length - 1) < 1e-6);
const summaries = (built: MeshParts) => Object.fromEntries(Object.entries(built).map(([part, data]) => [part, summary(data)]));

for (const name of GUNS) {
  test(`Build_${name}_HasSolidParts`, () => {
    // Arrange
    const build = models[name];

    // Act
    const built = build();

    // Assert
    assert.deepEqual(Object.keys(built).sort(), [...PARTS, ...EXTRA[name]].sort());
    for (const data of Object.values(built)) assert.ok(data.length > 0 && data.length % 27 === 0 && unitOrZeroNormals(data));
  });

  test(`Build_${name}_MeshAsBefore`, () => {
    // Arrange
    const build = models[name];

    // Act
    const built = build();

    // Assert
    matchesGolden(`weapon/models-${name}`, summaries(built));
  });
}

for (const name of GUNS.slice(1)) test(`Build_CrateWith${name}_MeshAsBefore`, () => {
  // Arrange
  const build = () => models.crates()[name]();

  // Act
  const data = build();

  // Assert
  assert.ok(data.length % 27 === 0 && unitOrZeroNormals(data));
  matchesGolden(`weapon/models-crate-${name}`, summary(data));
});

test('Build_PackedTriangle_UnpacksPointsNormalAndColor', async () => {
  // Arrange
  const built = await loadWeaponModels({ pistol: tiny });

  // Act
  const { slide, magazine, frame } = built.pistol();

  // Assert
  assert.deepEqual(magazine, []);
  assert.deepEqual(vertices(frame)[1], [1, 0, 0, 0, 0, 1, ...GREEN]);
  assert.deepEqual(vertices(slide)[0], [0, 0, 0, 0, 0, 0, ...RED]);
});

test('Build_CalledTwice_GivesSameMesh', () => {
  // Arrange
  const first = models.rifle();

  // Act
  const second = models.rifle();

  // Assert
  assert.deepEqual(second, first);
});
