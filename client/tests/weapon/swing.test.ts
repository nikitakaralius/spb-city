import assert from 'node:assert/strict';
import { test } from 'node:test';

import { createSwing } from '../../src/weapon/swing.ts';

const DT = 1 / 60;
const ZERO = { offset: [0, 0, 0], turn: [0, 0, 0] };

/** Поворачивает взгляд с этой скоростью, рад/с; отдаёт крен оружия по кадрам. */
const look = (swing: ReturnType<typeof createSwing>, rate: number, seconds: number, { from = 0, aim = 0, weight = 1 } = {}) =>
  Array.from({ length: Math.round(seconds / DT) }, (_, i) => {
    swing.step(DT, from + rate * DT * i, weight);
    return swing.place(ZERO, aim).turn[2];
  });

test('Step_LookTurnsRight_WeaponLeansAndReturnsAfterStop', () => {
  // Arrange
  const swing = createSwing();

  // Act
  const turning = look(swing, 3, 1);
  const stopped = look(swing, 0, 1.5, { from: 3 - 3 * DT });

  // Assert
  assert.ok(Math.abs(turning.at(-1)!) > 0.08 && Math.abs(turning.at(-1)!) < 0.14, `${turning.at(-1)}`);
  assert.ok(stopped.some((roll) => Math.sign(roll) === -Math.sign(turning.at(-1)!) && Math.abs(roll) > 0.005));
  assert.ok(Math.abs(stopped.at(-1)!) < 0.002);
});

test('Step_LookTurnsLeft_MirrorsRight', () => {
  // Act
  const [right, left] = [3, -3].map((rate) => look(createSwing(), rate, 0.5).at(-1)!);

  // Assert
  assert.ok(Math.abs(right + left) < 1e-9);
});

test('Step_MouseFlick_DoesNotTurnWeaponOver', () => {
  // Act
  const leans = look(createSwing(), 40, 0.5);

  // Assert
  assert.ok(Math.max(...leans.map(Math.abs)) < 0.25);
});

test('Step_YawWrapsAround_DoesNotKick', () => {
  // Arrange
  const swing = createSwing();
  swing.step(DT, Math.PI - 0.001, 1);

  // Act
  swing.step(DT, -Math.PI + 0.001, 1);

  // Assert
  assert.ok(Math.abs(swing.place(ZERO, 0).turn[2]) < 0.005);
});

test('Place_Aiming_KeepsSightLevel', () => {
  // Act
  const leans = look(createSwing(), 3, 0.5, { aim: 1 });

  // Assert
  assert.ok(leans.every((roll) => Math.abs(roll) === 0));
});
