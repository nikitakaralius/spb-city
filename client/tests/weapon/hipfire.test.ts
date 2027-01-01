import assert from 'node:assert/strict';
import { beforeEach, test } from 'node:test';

import { matchesGolden } from '../support/golden.ts';
import { loadHipfire } from '../support/subjects/hipfire.ts';
import { createWorld } from '../support/world.ts';
import type { WeaponName } from '../../src/weapon/catalog.ts';
import type { Movement } from '../../src/weapon/unsteady.ts';

type Hipfire = typeof import('../../src/weapon/hipfire.ts');

let createHipfire: Hipfire['createHipfire'], scatter: Hipfire['scatter'], MARKS: string, document: Document;

beforeEach(async () => {
  ({ document } = createWorld());
  ({ createHipfire, scatter, MARKS } = await loadHipfire());
});

const still = { speed: 0, air: false };
const settle = (hipfire: ReturnType<typeof createHipfire>, name: WeaponName, motion: Movement, seconds: number) => {
  for (let i = 0; i < seconds * 60; i++) hipfire.step(name, 1 / 60, motion);
  return hipfire.cone(name);
};
const near = (actual: number, expected: number) => assert.ok(Math.abs(actual - expected) < 1e-4, `${actual} != ${expected}`);

for (const [name, cone] of [['pistol', 0.034], ['rifle', 0.045], ['shotgun', 0.07]] as const)
  test(`Cone_${name}Standing_IsStandingSpread`, () => {
    // Arrange
    const hipfire = createHipfire();

    // Act
    const actual = hipfire.cone(name);

    // Assert
    near(actual, cone);
  });

test('Step_Walking_WidensByMoveSpread', () => {
  // Arrange
  const hipfire = createHipfire();

  // Act
  const cone = settle(hipfire, 'rifle', { speed: 4.2, air: false }, 3);

  // Assert
  near(cone, 0.045 + 0.034);
});

test('Step_VeryFast_CapsMoveSpreadAtOneAndHalf', () => {
  // Arrange
  const hipfire = createHipfire();

  // Act
  const cone = settle(hipfire, 'rifle', { speed: 40, air: false }, 3);

  // Assert
  near(cone, 0.045 + 0.034 * 1.5);
});

test('Step_InAir_WidensByAirSpread', () => {
  // Arrange
  const hipfire = createHipfire();

  // Act
  const cone = settle(hipfire, 'pistol', { speed: 0, air: true }, 3);

  // Assert
  near(cone, 0.034 + 0.075);
});

test('Step_JumpAndLand_OpensFasterThanCloses', () => {
  // Arrange
  const hipfire = createHipfire();

  // Act
  const opened = settle(hipfire, 'pistol', { speed: 0, air: true }, 0.1) - 0.034;
  settle(hipfire, 'pistol', { speed: 0, air: true }, 3);
  const left = settle(hipfire, 'pistol', still, 0.1) - 0.034;

  // Assert
  near(opened, 0.075 * (1 - Math.exp(-3)));
  near(left, 0.075 * Math.exp(-0.4));
});

test('Shot_Once_AddsBloom', () => {
  // Arrange
  const hipfire = createHipfire();

  // Act
  hipfire.shot('pistol');

  // Assert
  near(hipfire.cone('pistol'), 0.034 + 0.012);
});

for (const [name, stand, limit] of [['pistol', 0.034, 0.036], ['rifle', 0.045, 0.045], ['shotgun', 0.07, 0.03]] as const)
  test(`Shot_${name}LongBurst_BloomStopsAtLimit`, () => {
    // Arrange
    const hipfire = createHipfire();

    // Act
    for (let i = 0; i < 40; i++) hipfire.shot(name);

    // Assert
    near(hipfire.cone(name), stand + limit);
  });

for (const [name, stand, shot, calm] of [['pistol', 0.034, 0.012, 5], ['rifle', 0.045, 0.0075, 4.5], ['shotgun', 0.07, 0.03, 3]] as const)
  test(`Step_${name}AfterShot_BloomCalmsDown`, () => {
    // Arrange
    const hipfire = createHipfire();
    hipfire.shot(name);

    // Act
    const cone = settle(hipfire, name, still, 0.5);

    // Assert
    near(cone, stand + shot * Math.exp(-calm * 0.5));
  });

test('Reset_AfterShotWhileWalking_DropsOnlyBloom', () => {
  // Arrange
  const hipfire = createHipfire();
  settle(hipfire, 'rifle', { speed: 4.2, air: false }, 3);
  hipfire.shot('rifle');

  // Act
  hipfire.reset();

  // Assert
  near(hipfire.cone('rifle'), 0.045 + 0.034);
});

test('Scatter_ManyShots_FillsCircleEvenly', () => {
  // Arrange
  const cone = 0.05;

  // Act
  const reaches = Array.from({ length: 4000 }, () => Math.hypot(...scatter(cone)));

  // Assert
  assert.ok(Math.max(...reaches) <= cone);
  assert.ok(Math.abs(reaches.filter((reach) => reach < cone / 2).length / 4000 - 0.25) < 0.02);
});

test('Scatter_SeededRandom_GivesSamePointsAsBefore', () => {
  // Arrange
  const cone = 0.05;

  // Act
  const points = Array.from({ length: 8 }, () => scatter(cone));

  // Assert
  matchesGolden('weapon/hipfire-scatter', points);
});

test('Marks_Inserted_GiveFourCrosshairTicks', () => {
  // Arrange
  const aim = document.createElement('div');

  // Act
  aim.innerHTML = MARKS;

  // Assert
  assert.equal(aim.querySelectorAll('i').length, 4);
});
