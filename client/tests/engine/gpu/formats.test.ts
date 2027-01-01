import assert from 'node:assert/strict';
import { test } from 'node:test';
import { UnsignedShort4444Type, UnsignedShort5551Type } from 'three';
import { expandShorts } from '../../../src/engine/page/gpu/formats.ts';

const share = (value: number, most: number) => Math.round((value * 255) / most);
const everyDot = Uint16Array.from({ length: 65536 }, (_, dot) => dot);

test('ExpandShorts_FourBitsEach_SpreadsEveryDotToFullBytes', () => {
  // Arrange
  const wanted = [...everyDot].flatMap((dot) => [dot >> 12, (dot >> 8) & 15, (dot >> 4) & 15, dot & 15].map((value) => share(value, 15)));

  // Act
  const bytes = expandShorts(everyDot, UnsignedShort4444Type);

  // Assert
  assert.deepEqual(bytes, Uint8Array.from(wanted));
});

test('ExpandShorts_FiveBitsAndAlpha_SpreadsEveryDotToFullBytes', () => {
  // Arrange
  const wanted = [...everyDot].flatMap((dot) => [...[dot >> 11, (dot >> 6) & 31, (dot >> 1) & 31].map((value) => share(value, 31)), share(dot & 1, 1)]);

  // Act
  const bytes = expandShorts(everyDot, UnsignedShort5551Type);

  // Assert
  assert.deepEqual(bytes, Uint8Array.from(wanted));
});
