import assert from 'node:assert/strict';
import { test } from 'node:test';
import { BufferAttribute } from 'three';
import { arrangeRows } from '../../../src/engine/page/gpu/programs.ts';

const source = new BufferAttribute(new Float32Array(6), 3);
const other = new BufferAttribute(new Float32Array(8), 4);
const column = { format: 'float32x3', offset: 0, source, isInstanced: false, stride: 24, integer: '' };
const attributes = [
  { name: 'position', kind: 'vec3', location: 0 },
  { name: 'iT', kind: 'vec4', location: 1 },
  { name: 'missing', kind: 'vec4', location: 2 },
];
const columns = { position: column, iT: { ...column, source: other, isInstanced: true, stride: 16 } };

test('ArrangeRows_Mesh_StepsByVertexAndInstance', () => {
  // Arrange: сетка с данными экземпляра и без одного столбца

  // Act
  const { rows, names } = arrangeRows(attributes, columns);

  // Assert
  assert.deepEqual(rows.map(({ stride, step }) => [stride, step]), [[24, 'vertex'], [16, 'instance'], [0, 'vertex']]);
  assert.deepEqual(names, ['position', 'iT', null]);
});

test('ArrangeRows_Points_ShareDataBetweenCorners', () => {
  // Arrange: те же столбцы, но рисуются точки

  // Act
  const { rows } = arrangeRows(attributes, columns, true);

  // Assert
  assert.deepEqual(rows.map(({ stride, step }) => [stride, step]), [[24, 'instance'], [0, 'instance'], [0, 'instance']]);
});

test('ArrangeRows_SameSource_UsesOneBuffer', () => {
  // Arrange
  const together = { position: column, iT: { ...column, offset: 12 } };

  // Act
  const { rows } = arrangeRows(attributes.slice(0, 2), together);

  // Assert
  assert.deepEqual(rows[0].attributes.map(({ offset }) => offset), [0, 12]);
});
