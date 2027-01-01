import assert from 'node:assert/strict';
import { test } from 'node:test';
import { preloadLater, preloadMeshes } from '../../src/engine/page/render/mesh-preload.ts';
import type { EngineMesh } from '../../src/engine/page/render/draw-batching.ts';

const createMesh = (name: string, dead = 0) =>
  ({ geometry: { name }, userData: { dead, mainMaterial: { vertexShader: 'city' } } }) as unknown as EngineMesh;

/** часы, по которым каждая загрузка занимает cost миллисекунд */
const createUploader = (cost: number) => {
  const uploaded: string[] = [];
  let time = 0;
  const upload = ({ name }: EngineMesh['geometry']) => {
    uploaded.push(name);
    time += cost;
  };
  return { uploaded, frame: () => preloadMeshes(upload, () => time) };
};

test('Preload_MoreThanFrameAllows_SpreadsOverFramesInOrder', () => {
  // Arrange
  const { uploaded, frame } = createUploader(1);
  for (const name of ['a', 'b', 'c']) preloadLater(createMesh(name));

  // Act
  frame();
  const first = [...uploaded];
  frame();

  // Assert
  assert.deepEqual(first, ['a', 'b']);
  assert.deepEqual(uploaded, ['a', 'b', 'c']);
});

test('Preload_MeshRemovedWhileWaiting_IsSkipped', () => {
  // Arrange
  const { uploaded, frame } = createUploader(1);
  preloadLater(createMesh('gone', 1));
  preloadLater(createMesh('stays'));

  // Act
  frame();

  // Assert
  assert.deepEqual(uploaded, ['stays']);
});
