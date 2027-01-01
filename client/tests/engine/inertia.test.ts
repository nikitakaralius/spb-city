import assert from 'node:assert/strict';
import { test } from 'node:test';

import { createInertia } from '../../src/engine/shared/math/inertia.ts';

const DT = 1 / 60;
const SPRING = { frequency: 10, damping: 0.55 };

/** Разгоняется с ускорением [x, y] столько кадров, глядя по yaw. */
const accelerate = ([ax, ay]: number[], yaw: number, frames = 30) => {
  const inertia = createInertia(SPRING);
  for (let i = 0; i <= frames; i++) inertia.step(DT, [ax * i * DT, ay * i * DT], yaw);
  return inertia;
};

test('Step_SpeedingUpAhead_FeelsPushFromBehind', () => {
  // Act
  const { ahead, aside } = accelerate([0, 10], 0);

  // Assert
  assert.ok(ahead > 7 && ahead < 13, `${ahead}`);
  assert.ok(Math.abs(aside) < 0.01);
});

test('Step_LookingEast_NorthIsOnTheLeft', () => {
  // Act
  const { ahead, aside } = accelerate([0, 10], Math.PI / 2);

  // Assert
  assert.ok(Math.abs(ahead) < 0.01);
  assert.ok(aside < -7, `${aside}`);
});

test('Step_NoLongerOnFoot_Settles', () => {
  // Arrange
  const inertia = accelerate([0, 20], 0);

  // Act
  for (let i = 0; i < 120; i++) inertia.step(DT, null, 0);

  // Assert
  assert.ok(Math.abs(inertia.ahead) < 0.05, `${inertia.ahead}`);
});
