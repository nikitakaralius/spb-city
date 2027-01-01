import assert from 'node:assert/strict';
import { test } from 'node:test';

import { stride } from '../../src/weapon/walk.ts';

const TURN = Math.PI * 2;
const PARTS = 200;

/** Значения за полный круг шага, обе ноги. */
const circle = (read: (phase: number) => number) => Array.from({ length: PARTS }, (_, i) => read((i / PARTS) * TURN));

/** Сколько раз за круг движение доходит до самого низа. */
const lows = (track: number[]) => track.filter((value, i) => value < track.at(i - 1)! && value <= track[(i + 1) % PARTS]).length;

test('Stride_BothFeetStepped_DipsOncePerStepAndSwaysOncePerPair', () => {
  // Act
  const [aside, up] = [0, 1].map((axis) => lows(circle((phase) => stride(phase, 1).at[axis])));

  // Assert
  assert.deepEqual([aside, up], [1, 2]);
});

test('Stride_FootOnGround_TurnsSmoothlyWithoutBounce', () => {
  // Act
  const track = circle((phase) => stride(phase, 1).at[1]);
  const speeds = track.map((value, i) => value - track.at(i - 1)!);
  const jerks = speeds.map((value, i) => Math.abs(value - speeds.at(i - 1)!));

  // Assert
  assert.ok(Math.max(...jerks) < Math.max(...speeds.map(Math.abs)) * 0.15);
});

test('Stride_Standing_LeavesWeaponInPlace', () => {
  // Act
  const { at, turn } = stride(1.3, 0);

  // Assert
  assert.ok([...at, ...turn].every((value) => Math.abs(value) === 0));
});

test('Stride_HeavyWeapon_DipsDeeperAndTiltsLess', () => {
  // Arrange
  const reach = (read: (phase: number) => number) => Math.max(...circle(read).map(Math.abs));

  // Act
  const [light, heavy] = [0.8, 1.6].map((weight) => [reach((phase) => stride(phase, 1, weight).at[1]), reach((phase) => stride(phase, 1, weight).turn[2])]);

  // Assert
  assert.ok(heavy[0] > light[0]);
  assert.ok(heavy[1] < light[1]);
});
