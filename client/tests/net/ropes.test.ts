import assert from 'node:assert/strict';
import { test } from 'node:test';

import { createRopes } from '../../src/net/ropes.ts';

const PEER = { id: 7, x: 100, y: 50, height: 10, yaw: 0, mode: 'walk', health: 100 } as const;
const HELD = { type: 'roped', id: 7, rope: { held: true, x: 120, y: 80, height: 25 } } as const;

test('Lines_HookedPeer_GoFromHandToAnchor', () => {
  // Arrange
  const ropes = createRopes();
  ropes.receive(HELD, 0);

  // Act
  const [{ from, to }] = ropes.lines([PEER], 100);

  // Assert
  assert.deepEqual(to, [120, 25, -80]);
  assert.ok(Math.hypot(from[0] - 100, from[1] - 11, from[2] + 50) < 0.5);
});

test('Lines_ReleasedOrLeftOrForgotten_AreEmpty', () => {
  for (const [message, now] of [
    [{ type: 'roped', id: 7, rope: { held: false, x: 0, y: 0, height: 0 } }, 100],
    [{ type: 'left', id: 7 }, 100],
    [null, 5000],
  ] as const) {
    // Arrange
    const ropes = createRopes();
    ropes.receive(HELD, 0);
    if (message) ropes.receive(message, 50);

    // Act
    const lines = ropes.lines([PEER], now);

    // Assert
    assert.deepEqual(lines, []);
  }
});

test('Lines_DeadOrDrivingPeer_AreEmpty', () => {
  // Arrange
  const ropes = createRopes();
  ropes.receive(HELD, 0);

  // Act
  const lines = ropes.lines([{ ...PEER, health: 0 }, { ...PEER, mode: 'car' }], 100);

  // Assert
  assert.deepEqual(lines, []);
});
