import assert from 'node:assert/strict';
import { test } from 'node:test';
import { MeshBasicMaterial } from 'three';
import { NEAR_ONE } from '../../../src/engine/page/gpu/formats.ts';
import { describeDepth } from '../../../src/engine/page/gpu/states.ts';

const lifted = () => new MeshBasicMaterial({ polygonOffset: true, polygonOffsetFactor: -3, polygonOffsetUnits: -12 });

test('DescribeDepth_NearIsOne_TurnsCompareAndShift', () => {
  // Arrange
  const material = lifted();

  // Act
  const depth = describeDepth(material, NEAR_ONE);

  // Assert
  assert.deepEqual(depth, { format: NEAR_ONE, write: true, compare: 'greater-equal', bias: 12, slope: 3 });
});

test('DescribeDepth_ShadowMap_KeepsCompareAndShift', () => {
  // Arrange
  const material = lifted();

  // Act
  const depth = describeDepth(material, 'depth16unorm');

  // Assert
  assert.deepEqual(depth, { format: 'depth16unorm', write: true, compare: 'less-equal', bias: -12, slope: -3 });
});
