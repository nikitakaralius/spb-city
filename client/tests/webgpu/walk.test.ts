import assert from 'node:assert/strict';
import { test } from 'node:test';
import { moveBy } from '../../webgpu/walk.ts';

const north = { x: 0, y: 0, height: 10, yaw: 0, pitch: 0 };

test('moveBy_ВперёдЛицомНаСевер_УвеличиваетY', () => {
  // Act
  const moved = moveBy(north, new Set(['KeyW']), 1);

  // Assert
  assert.deepEqual([moved.x, moved.y], [0, 8]);
});

test('moveBy_ВправоЛицомНаВосток_ВедётНаЮг', () => {
  // Arrange
  const east = { ...north, yaw: Math.PI / 2 };

  // Act
  const moved = moveBy(east, new Set(['KeyD']), 1);

  // Assert
  assert.ok(Math.abs(moved.x) < 1e-9 && Math.abs(moved.y + 8) < 1e-9);
});

test('moveBy_ВнизДоЗемли_НеПроваливается', () => {
  // Act
  const moved = moveBy(north, new Set(['KeyC']), 60);

  // Assert
  assert.equal(moved.height, 2);
});
