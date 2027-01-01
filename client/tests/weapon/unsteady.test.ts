import assert from 'node:assert/strict';
import { test } from 'node:test';

import { run } from '../../src/engine/page/player/on-foot/momentum.ts';
import { createAccuracy } from '../../src/weapon/accuracy.ts';
import { createUnsteady } from '../../src/weapon/unsteady.ts';

const STEP = 1 / 60;
const WALK = 4.2;

/** Сколько в среднем сбивает движение, если каждые period секунд бросаться в другую сторону. */
const strafing = (period: number) => {
  const unsteady = createUnsteady();
  let [velocity, sum, frames] = [[0, 0], 0, 0];
  for (let time = 0; time < 10; time += STEP) {
    velocity = run(velocity, [Math.floor(time / period) % 2 ? WALK : -WALK, 0], STEP);
    unsteady.step(STEP, { speed: Math.hypot(...velocity) });
    if (time > 1) [sum, frames] = [sum + unsteady.moving, frames + 1];
  }
  return sum / frames;
};

const after = (seconds: number, unsteady: ReturnType<typeof createUnsteady>, speed: number, air = false) => {
  for (let i = 0; i < seconds / STEP; i++) unsteady.step(STEP, { speed, air });
  return unsteady;
};

for (const period of [0.35, 0.5, 0.8])
  test(`Step_StrafingEvery${period}Seconds_IsAlmostAsBadAsWalking`, () => {
    // Arrange
    const walking = after(2, createUnsteady(), WALK).moving;

    // Act
    const strafed = strafing(period);

    // Assert
    assert.ok(strafed > walking * 0.85, `${strafed} против ${walking}`);
  });

test('Step_Stopped_SteadiesInUnderASecond', () => {
  // Arrange
  const unsteady = after(2, createUnsteady(), WALK);

  // Act
  after(0.8, unsteady, 0);

  // Assert
  assert.ok(unsteady.moving < 0.1);
});

test('Step_JustLanded_IsStillUnsteady', () => {
  // Arrange
  const unsteady = after(0.7, createUnsteady(), 0, true);

  // Act
  after(0.15, unsteady, 0);

  // Assert
  assert.ok(unsteady.flying > 0.5);
});

for (const name of ['rifle', 'akm', 'vityaz', 'mrad'] as const)
  test(`Cone_${name}AimedJump_MissesManAtTwentyMetres`, () => {
    // Arrange
    const accuracy = createAccuracy();

    // Act
    for (let i = 0; i < 0.3 / STEP; i++) accuracy.step(name, STEP, { speed: 0, air: true });

    // Assert
    assert.ok(accuracy.cone(name) * 20 > 1);
  });
