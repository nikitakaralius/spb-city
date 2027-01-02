/** Отпечатки памятников. Вторая половина это `game/crates/city/tests/landmark_kit`. */
import { MeshBuilder } from '../../../client/src/engine/shared/geometry/mesh-builder.ts';
import { createDice, createDigest } from './digest.ts';

export type Dice = ReturnType<typeof createDice>;
export type Digest = ReturnType<typeof createDigest>;
export type Mesh = InstanceType<typeof MeshBuilder>;

/** как строить: целиком, с дальней сеткой, с грубой и только вокруг точки */
const settingsAround = (near: number[]) => [
  { near: null, far: false },
  { near: null, far: 1 },
  { near, far: 3 },
] as const;

export const digestMesh = (digest: Digest, mesh: Mesh) => {
  const { positions, normals, colors, uvs, indices } = mesh.packGeometry('subarray');
  for (const numbers of [positions, normals, colors, uvs, indices]) digest.numbers(numbers);
  const far = mesh.indices.farIndices;
  if (far) digest.numbers(far.a.subarray(0, far.length));
  for (const solid of mesh.solids) digest.numbers(solid);
};

/** Строит с нуля при каждой из трёх настроек и складывает всё в один отпечаток. near: x, y, радиус. */
export const printLandmark = (build: (mesh: Mesh) => unknown, near: number[]) => {
  const digest = createDigest();
  for (const { near: circle, far } of settingsAround(near)) {
    MeshBuilder.near = circle && [...circle];
    MeshBuilder.farDetailFactor = far;
    const mesh = new MeshBuilder();
    build(mesh);
    digestMesh(digest, mesh);
  }
  MeshBuilder.near = null;
  MeshBuilder.farDetailFactor = false;
  return digest.hex;
};
