import assert from 'node:assert/strict';
import { test } from 'node:test';
import { Matrix4, PerspectiveCamera } from 'three';
import { findSeen, sliceThings, sliceTriangles, sliceWalls, writeLocalPlanes } from '../../../src/engine/page/gpu/chunks.ts';

const lookNorth = () => {
  const camera = new PerspectiveCamera(60, 1, 0.1, 1000);
  camera.updateMatrixWorld();
  return new Matrix4().multiplyMatrices(camera.projectionMatrix, camera.matrixWorldInverse);
};

const planesFor = (place = new Matrix4()) => {
  const planes = new Float32Array(24);
  writeLocalPlanes(planes, lookNorth().elements, place.elements);
  return planes;
};

/** предметы в ряд: минус это перед камерой, плюс за спиной */
const things = (z: number[]) => z.flatMap((at) => [0, 0, at, 0]);
const sizes = Array<number>(24).fill(1);

test('FindSeen_ThingsAroundCamera_KeepsOnlyOnesAhead', () => {
  // Arrange
  const chunks = sliceThings(things([-10, -12, 10, 12, 14, 16, -20, -22]), Array<number>(32).fill(1), 8, 0.5, 2)!;

  // Act
  const ranges = findSeen(chunks, planesFor(), 0, 0, 8);

  // Assert
  assert.deepEqual(ranges, [0, 2, 6, 2]);
});

test('FindSeen_NeighboursSeen_AreGlued', () => {
  // Arrange
  const chunks = sliceThings(things([-10, -12, -14, -16, 20, 22]), sizes, 6, 0.5, 2)!;

  // Act
  const ranges = findSeen(chunks, planesFor(), 0, 1, 6);

  // Assert
  assert.deepEqual(ranges, [1, 3]);
});

test('FindSeen_SmallGap_IsBridged', () => {
  // Arrange: за спиной всего один кусок из трёх
  const chunks = sliceThings(things([-10, -12, 10, 12, -20, -22]), sizes, 6, 0.5, 2)!;

  // Act
  const ranges = findSeen(chunks, planesFor(), 0, 0, 6);

  // Assert
  assert.deepEqual(ranges, [0, 6]);
});

test('FindSeen_MovedMesh_UsesItsPlace', () => {
  // Arrange: сетка за спиной, но стоит на 40 м впереди
  const chunks = sliceTriangles([0, 1, 2, 0, 1, 2], [0, 0, 10, 1, 0, 10, 0, 1, 10], 3, 3)!;

  // Act
  const still = findSeen(chunks, planesFor(), 0, 0, 6);
  const moved = findSeen(chunks, planesFor(new Matrix4().makeTranslation(0, 0, -40)), 0, 0, 6);

  // Assert
  assert.deepEqual([still, moved], [[], [0, 6]]);
});

test('SliceWalls_TwentiethsOfMeter_BoxCoversWallInMeters', () => {
  // Arrange: стена от (0, 0) до (10, 0) высотой 20 м, вторая такая же
  const ends = [0, 0, 200, 0, 0, 0, 200, 0];
  const heights = [0, 400, 0, 0, 0, 400, 0, 0];

  // Act
  const { boxes } = sliceWalls(ends, heights, 2, 1)!;

  // Assert
  assert.ok(Math.abs(boxes[0] - 5) < 1e-3 && Math.abs(boxes[1] - 10) < 1e-3);
  assert.ok(boxes[3] >= 5 && boxes[4] >= 10 && boxes[5] >= 1);
});

test('SliceThings_OneChunk_IsNotSliced', () => {
  // Arrange: резать такую мелочь незачем

  // Act
  const chunks = sliceThings(things([-10, -12]), sizes, 2, 0.5, 16);

  // Assert
  assert.equal(chunks, null);
});
