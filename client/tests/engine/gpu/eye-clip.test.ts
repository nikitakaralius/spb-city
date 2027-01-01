import assert from 'node:assert/strict';
import { test } from 'node:test';
import { PerspectiveCamera, Vector3, Vector4 } from 'three';
import { eyeClipOf, fromFarthest } from '../../../src/engine/page/gpu/eye-clip.ts';

/** Складывает так же, как видеокарта: каждое число округлено до одинарной точности. */
const onGpu = (rows: number[], offset: number[], clip: number) =>
  offset.reduce((sum, part, i) => Math.fround(sum + Math.fround(Math.fround(rows[i]) * Math.fround(part))), Math.fround(clip));

test('EyeClipOf_CameraKilometresAway_KeepsPlaceExact', () => {
  // Arrange
  const camera = new PerspectiveCamera(60, 16 / 9, 0.12, 14000);
  camera.position.set(6461.37, 1.71, -13482.53);
  camera.rotation.set(0.1, 0.7, 0);
  camera.updateMatrixWorld();
  const viewProjection = camera.projectionMatrix.clone().multiply(camera.matrixWorldInverse);
  const offset = [3.5, -1.5, -4.25];
  const eye = new Vector3(...camera.position.toArray().map(Math.fround));
  const exact = new Vector4(eye.x + offset[0], eye.y + offset[1], eye.z + offset[2], 1).applyMatrix4(viewProjection);

  // Act
  const clip = eyeClipOf(viewProjection, camera.position);

  // Assert
  const { elements } = viewProjection;
  const depth = onGpu([elements[2], elements[6], elements[10]], offset, clip.z);
  assert.ok(Math.abs(depth - exact.z) < 2e-6);
});

test('FromFarthest_WallsMetresApartFarAway_StayDistinctOnGpu', () => {
  // Arrange
  const camera = new PerspectiveCamera(60, 16 / 9, 0.12, 14000);
  const depthAt = (distance: number) => {
    const { elements } = toClip;
    return Math.fround(onGpu([elements[10]], [-distance], elements[14]) / -distance);
  };

  // Act
  const toClip = fromFarthest(camera.projectionMatrix);

  // Assert
  assert.ok(depthAt(3000) > depthAt(3000.01));
  assert.ok(Math.abs(depthAt(14000)) < 1e-9);
});
