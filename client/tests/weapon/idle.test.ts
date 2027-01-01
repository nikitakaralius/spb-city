import assert from 'node:assert/strict';
import { test } from 'node:test';

import { createIdle, heaviness } from '../../src/weapon/idle.ts';
import type { Doing } from '../../src/weapon/idle.ts';

const DT = 1 / 60;
const STANDING: Doing = { speed: 0, busy: false, crouched: 0, weight: 1 };
const ZERO = { offset: [0, 0, 0], turn: [0, 0, 0] };

/** Сколько раз и насколько сильно оружие двигалось за эти секунды. */
const watch = (idle: ReturnType<typeof createIdle>, doing: Doing, seconds: number) => {
  const track: { offset: number[]; turn: number[] }[] = [];
  for (let time = 0; time < seconds; time += DT) {
    idle.step(DT, doing);
    track.push(idle.place(ZERO));
  }
  return track;
};

const reach = (track: { offset: number[]; turn: number[] }[], of: 'offset' | 'turn') => Math.max(...track.flatMap((held) => held[of].map(Math.abs)));

test('Step_StandingStill_WeaponMovesWithoutJumps', () => {
  // Act
  const track = watch(createIdle(() => 0.5), STANDING, 30);
  const jumps = track.slice(1).map((held, n) => Math.max(...held.turn.map((value, i) => Math.abs(value - track[n].turn[i]))));

  // Assert
  assert.ok(reach(track, 'offset') > 0.003 && reach(track, 'offset') < 0.03);
  assert.ok(reach(track, 'turn') < 0.2);
  assert.ok(Math.max(...jumps) < 0.012, `${Math.max(...jumps)}`);
});

test('Step_StandingLong_ChangesGripNowAndThen', () => {
  // Arrange
  const idle = createIdle(() => 0.5);

  // Act
  const [before, after] = [watch(idle, STANDING, 19.9), watch(idle, STANDING, 3)].map((track) => reach(track, 'turn'));

  // Assert
  assert.ok(before < 0.03, `${before}`);
  assert.ok(after > 0.1, `${after}`);
});

test('Step_AimsDuringFidget_WeaponIsCalmAtOnce', () => {
  // Arrange
  const idle = createIdle(() => 0.5);
  watch(idle, STANDING, 21);

  // Act
  const track = watch(idle, { ...STANDING, busy: true }, 0.5);

  // Assert
  assert.ok(reach(track.slice(-1), 'turn') < 0.001, `${reach(track.slice(-1), 'turn')}`);
});

test('Step_AfterLongRun_BreathesHarder', () => {
  // Arrange
  const [rested, tired] = [createIdle(() => 1), createIdle(() => 1)];
  watch(tired, { ...STANDING, speed: 7 }, 8);

  // Act
  const [calm, heavy] = [rested, tired].map((idle) => {
    const heights = watch(idle, STANDING, 4).map(({ offset }) => offset[1]);
    return Math.max(...heights) - Math.min(...heights);
  });

  // Assert
  assert.ok(heavy > calm * 1.3, `${heavy} против ${calm}`);
});

test('Step_HeavyWeapon_MovesSlowerThanLight', () => {
  // Act
  const [light, heavy] = [heaviness(0.14), heaviness(0.42)].map((weight) => {
    const track = watch(createIdle(() => 0.5), { ...STANDING, weight }, 19.9);
    return track.slice(1).reduce((way, held, n) => way + Math.abs(held.turn[1] - track[n].turn[1]), 0);
  });

  // Assert
  assert.ok(heavy < light / 2, `${heavy} против ${light}`);
});

test('Heaviness_SlowerToAim_IsHeavier', () => {
  assert.ok(heaviness(0.14) < heaviness(0.21));
  assert.ok(heaviness(0.21) < heaviness(0.42));
});
