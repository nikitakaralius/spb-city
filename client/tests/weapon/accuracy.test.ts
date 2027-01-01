import assert from 'node:assert/strict';
import { test } from 'node:test';

import { AIMED, createAccuracy, createSway } from '../../src/weapon/accuracy.ts';
import { WEAPONS } from '../../src/weapon/catalog.ts';
import type { WeaponName } from '../../src/weapon/catalog.ts';
import type { Movement } from '../../src/weapon/unsteady.ts';

const STEP = 1 / 60;
const STILL = { speed: 0, air: false };
const settle = (accuracy: ReturnType<typeof createAccuracy>, name: WeaponName, motion: Movement, seconds = 1) => {
  for (let i = 0; i < seconds / STEP; i++) accuracy.step(name, STEP, motion);
};
/** Самый большой сдвиг прицела за seconds секунд. */
const widest = (sway: ReturnType<typeof createSway>, seconds: number, wanted: boolean, legs?: { crouched?: number; moving?: number }) => {
  let most = 0;
  for (let i = 0; i < seconds / STEP; i++) {
    sway.step(STEP, wanted);
    most = Math.max(most, Math.hypot(...sway.turn('mrad', legs)));
  }
  return most;
};

test('Aimed_EveryWeapon_HasItsOwnNumbers', () => {
  // Arrange
  // Act
  const names = Object.keys(AIMED).sort();

  // Assert
  assert.deepEqual(names, Object.keys(WEAPONS).sort());
});

test('Cone_RapidShots_GrowsToLimitAndCalmsDown', () => {
  // Arrange
  const accuracy = createAccuracy();
  const first = accuracy.cone('pistol');

  // Act
  for (let i = 0; i < 20; i++) accuracy.shot('pistol');
  const hot = accuracy.cone('pistol');
  settle(accuracy, 'pistol', STILL, 2);

  // Assert
  assert.ok(Math.abs(hot - first - AIMED.pistol.limit) < 1e-9);
  assert.ok(accuracy.cone('pistol') < first * 1.01);
});

test('Cone_WalkingJumpingCrouching_ChangesAccuracy', () => {
  // Arrange
  const [still, walking, jumping] = [STILL, { speed: 4.2, air: false }, { speed: 0, air: true }].map((motion) => {
    const accuracy = createAccuracy();
    settle(accuracy, 'mrad', motion);
    return accuracy;
  });

  // Act
  const cones = [still.cone('mrad', 1), still.cone('mrad'), walking.cone('mrad'), jumping.cone('mrad')];

  // Assert
  assert.ok(cones.every((cone, i) => !i || cone > cones[i - 1]), `${cones}`);
});

test('Sway_Crouched_IsMuchSmaller', () => {
  // Arrange
  // Act
  const [standing, crouched] = [widest(createSway(), 10, false), widest(createSway(), 10, false, { crouched: 1 })];

  // Assert
  assert.ok(crouched < standing * 0.45);
});

test('Sway_BreathHeld_CalmsForWhileThenGetsWorse', () => {
  // Arrange
  const sway = createSway();
  const usual = widest(sway, 10, false);

  // Act
  widest(sway, 0.7, true);
  const held = widest(sway, 3, true);
  widest(sway, 0.9, true);
  const panting = widest(sway, 1.5, true);

  // Assert
  assert.ok(held < usual * 0.3, `${held / usual}`);
  assert.ok(panting > held * 3, `${panting / held}`);
});
