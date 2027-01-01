import assert from 'node:assert/strict';
import { test } from 'node:test';

import { drift, keptAfterLanding, run } from '../../src/engine/page/player/on-foot/momentum.ts';

const [WALK, BATTLE_RUN, CITY_RUN] = [4.2, 7, 11];

/** Держит одно и то же желание, пока не выйдет на него: сколько прошло секунд и метров. */
const reach = (from: number[], wanted: number[], dt = 1 / 60) => {
  let [velocity, time, way, slowest] = [from, 0, 0, Infinity];
  while (Math.hypot(velocity[0] - wanted[0], velocity[1] - wanted[1]) > 0.05 && time < 5) {
    velocity = run(velocity, wanted, dt);
    time += dt;
    way += Math.hypot(...velocity) * dt;
    slowest = Math.min(slowest, Math.hypot(...velocity));
  }
  return { time, way, slowest };
};

const between = (value: number, low: number, high: number) => assert.ok(value >= low && value <= high, `${value} не между ${low} и ${high}`);

test('Run_FromStanding_WalkIsQuickAndRunTakesTime', () => {
  // Act
  const [walk, battle, city] = [WALK, BATTLE_RUN, CITY_RUN].map((speed) => reach([0, 0], [0, speed]).time);

  // Assert
  between(walk, 0.1, 0.25);
  between(battle, 0.35, 0.5);
  between(city, 0.7, 1);
});

test('Run_KeysReleased_StopsLaterTheFasterHeRan', () => {
  // Act
  const [walk, battle, city] = [WALK, BATTLE_RUN, CITY_RUN].map((speed) => reach([0, speed], [0, 0]).way);

  // Assert
  between(walk, 0.2, 0.5);
  between(battle, 0.9, 1.3);
  between(city, 2.2, 3);
});

test('Run_TurnedAround_StopsBeforeRunningBack', () => {
  // Act
  const { time, slowest } = reach([0, BATTLE_RUN], [0, -BATTLE_RUN]);

  // Assert
  between(slowest, 0, 0.6);
  between(time, 0.65, 0.95);
});

test('Run_SharpTurn_LosesSpeedOnTheArc', () => {
  // Act
  const { time, slowest } = reach([0, BATTLE_RUN], [BATTLE_RUN, 0]);

  // Assert
  between(slowest, 3, 6);
  between(time, 0.25, 0.55);
});

test('Run_RareFrames_MovesTheSameWay', () => {
  // Act
  const [smooth, rare] = [1 / 144, 1 / 30].map((dt) => reach([0, 0], [0, CITY_RUN], dt).time);

  // Assert
  between(Math.abs(smooth - rare), 0, 0.08);
});

test('Drift_NoKeys_KeepsSpeed', () => {
  assert.deepEqual(drift([3, 7], [0, 0], 0.5), [3, 7]);
});

test('Drift_KeyAgainstFlight_OnlyBendsIt', () => {
  // Act
  const [, ahead] = drift([0, 7], [0, -7], 0.4);

  // Assert
  between(ahead, 3, 5);
});

test('KeptAfterLanding_HarderFall_LosesMoreSpeedButNeverAll', () => {
  // Act
  const [step, jump, fall, roof] = [2, 6.6, 12, 40].map(keptAfterLanding);

  // Assert
  assert.equal(step, 1);
  between(jump, 0.8, 0.9);
  assert.ok(fall < jump);
  assert.equal(roof, 0.5);
});
