import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createSlicing } from '../../../src/engine/page/gpu/slicing.ts';
import grassVertex from '../../../src/engine/page/props/shaders/grass.vert.wgsl';
import genericVertex from '../../../src/engine/page/shaders/surface/generic.vert.wgsl';
import instancedVertex from '../../../src/engine/page/shaders/surface/instanced.vert.wgsl';
import wallVertex from '../../../src/engine/page/shaders/wall.vert.wgsl';

test('KindOf_CityShaders_AreToldApart', () => {
  // Arrange
  const { kindOf } = createSlicing();
  const prepared = [wallVertex, genericVertex, instancedVertex, grassVertex, 'чужой шейдер'].map((source) => `#define LITE\n${source}\n`);

  // Act
  const kinds = prepared.map(kindOf);

  // Assert
  assert.deepEqual(kinds, ['walls', 'mesh', 'things', 'grass', null]);
});
