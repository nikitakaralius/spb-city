import assert from 'node:assert/strict';
import { test } from 'node:test';
import { Matrix4, PerspectiveCamera, Frustum } from 'three';
import { touchesView } from '../../src/engine/page/render/draw-pass/bounds.ts';

const lookAlongX = () => {
  const camera = new PerspectiveCamera(60, 1.5, 0.1, 1000);
  camera.position.set(0, 2, 0);
  camera.lookAt(100, 2, 0);
  camera.updateMatrixWorld();
  const frustum = new Frustum().setFromProjectionMatrix(new Matrix4().multiplyMatrices(camera.projectionMatrix, camera.matrixWorldInverse));
  return frustum.planes.flatMap(({ normal, constant }) => [normal.x, normal.y, normal.z, constant]);
};

for (const [place, bounds, expected] of [
  ['Ahead', [50, 90, 0, 20, -10, 10], true],
  ['Behind', [-90, -50, 0, 20, -10, 10], false],
  ['AroundEye', [-50, 50, 0, 20, -50, 50], true],
  ['FarAside', [10, 20, 0, 20, 200, 240], false],
  ['LongWallCrossingView', [50, 60, 0, 20, -500, 500], true],
  ['BeyondFarPlane', [1200, 1300, 0, 20, -10, 10], false],
] as [string, number[], boolean][])
  test(`TouchesView_Box${place}_${expected ? 'IsKept' : 'IsDropped'}`, () => {
    // Arrange
    const planes = lookAlongX();

    // Act
    const isKept = touchesView(planes, bounds);

    // Assert
    assert.equal(isKept, expected);
  });

test('TouchesView_BoxBelowViewOnHill_IsKeptByRise', () => {
  // Arrange
  const planes = lookAlongX();
  const bounds = [20, 24, -60, -50, -2, 2];

  // Act
  const [flat, lifted] = [touchesView(planes, bounds), touchesView(planes, bounds, 55)];

  // Assert
  assert.deepEqual([flat, lifted], [false, true]);
});
