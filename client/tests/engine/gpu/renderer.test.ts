import assert from 'node:assert/strict';
import { test } from 'node:test';
import { NumberList } from '../../../src/engine/page/gpu/lists.ts';
import { Numbers, writeValue } from '../../../src/engine/page/gpu/values.ts';

test('Take_ReusedMemory_IsZeroed', () => {
  // Arrange
  const list = new NumberList(256);
  const start = list.take(8);
  list.numbers.integers.fill(1e9, start, start + 8);
  list.length = 0;

  // Act
  const again = list.take(8);

  // Assert
  assert.deepEqual([...list.numbers.integers.subarray(again, again + 8)], Array(8).fill(0));
});

test('WriteValue_IntegerKind_StoresWholeNumber', () => {
  // Arrange
  const numbers = new Numbers(4);

  // Act
  writeValue(numbers, 0, { name: 'uNs', kind: 'int', count: 0, offset: 1 }, 12);

  // Assert
  assert.equal(numbers.integers[1], 12);
});

test('WriteValue_Matrix3_PadsColumns', () => {
  // Arrange
  const numbers = new Numbers(12);

  // Act
  writeValue(numbers, 0, { name: 'uM', kind: 'mat3', count: 0, offset: 0 }, { elements: [1, 2, 3, 4, 5, 6, 7, 8, 9] });

  // Assert
  assert.deepEqual([...numbers.floats], [1, 2, 3, 0, 4, 5, 6, 0, 7, 8, 9, 0]);
});
