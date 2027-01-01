import assert from 'node:assert/strict';
import { test } from 'node:test';

import { WEAPONS } from '../../src/weapon/catalog.ts';
import { timeToKill } from '../support/duel.ts';
import type { WeaponName } from '../../src/weapon/catalog.ts';

const HOPELESS = 5;
const SIDEARMS = ['pistol', 'beretta'];
const SUBMACHINE = ['mp9', 'apc9', 'vityaz', 'pp2000'];
const RIFLES = ['rifle', 'scar', 'ak12', 'akm'];
const SNIPERS = ['mrad', 'barrett'];
const best = (names: string[], distance: number) => Math.min(...names.map((name: string) => timeToKill(name, distance)));
const worst = (names: string[], distance: number) => Math.max(...names.map((name: string) => timeToKill(name, distance)));

test('Duel_Close_SubmachineGunsBeatLightRiflesAndRiflesBeatSidearms', () => {
  // Arrange
  const distance = 10;
  const light = RIFLES.filter((name) => name !== 'akm');

  // Act
  const [submachine, rifles, sidearms] = [SUBMACHINE, light, SIDEARMS].map((names) => best(names, distance));

  // Assert
  assert.ok(submachine < rifles && rifles < sidearms, `${[submachine, rifles, sidearms]}`);
});

test('Duel_HeavyKalashnikov_WinsAcrossStreetAndLosesToOtherRiflesFarAway', () => {
  // Arrange
  const others = RIFLES.filter((name) => name !== 'akm');

  // Act
  const [near, far] = [15, 100].map((distance) => [timeToKill('akm', distance), distance < 50 ? best(others, distance) : worst(others, distance)] as const);

  // Assert
  assert.ok(near[0] < near[1] && far[0] > far[1], `${[near, far]}`);
});

test('Hit_Kalashnikov_KillsInThreeBulletsAndOthersNeedMore', () => {
  // Act
  const bullets = RIFLES.map((name) => Math.ceil(100 / WEAPONS[name as WeaponName].damage));

  // Assert
  assert.deepEqual(bullets, [6, 5, 5, 3]);
});

test('Duel_Across50Meters_RifleWinsAndSidearmsAreHopeless', () => {
  // Arrange
  const distance = 50;

  // Act
  const [rifles, submachine, sidearms] = [worst(RIFLES, distance), best(SUBMACHINE, distance), best(SIDEARMS, distance)];

  // Assert
  assert.ok(rifles < 0.7 && rifles < submachine && sidearms > rifles * 5, `${[rifles, submachine, sidearms]}`);
});

test('Duel_Across100Meters_HeavyRifleBeatsLightAndOnlySnipersAreQuick', () => {
  // Arrange
  const distance = 100;

  // Act
  const [heavy, light, snipers] = [timeToKill('scar', distance), timeToKill('rifle', distance), worst(SNIPERS, distance)];

  // Assert
  assert.ok(snipers < 0.2 && snipers < heavy && heavy < light, `${[snipers, heavy, light]}`);
});

test('Duel_Across300Meters_IsForSnipersOnly', () => {
  // Arrange
  const distance = 300;

  // Act
  const [snipers, others] = [worst(SNIPERS, distance), best([...RIFLES, ...SUBMACHINE, ...SIDEARMS], distance)];

  // Assert
  assert.ok(snipers < 2 && others > HOPELESS, `${[snipers, others]}`);
});

test('Duel_FaceToFace_AutomaticShotgunBeatsSubmachineGunsAndLosesToOneGoodShot', () => {
  // Arrange
  const distances = [3, 6, 8];

  // Act
  const times = distances.map((distance) => [timeToKill('shotgun', distance), timeToKill('aa12', distance), best(SUBMACHINE, distance)] as const);

  // Assert
  for (const [shotgun, automatic, submachine] of times) assert.ok(shotgun < automatic && automatic < submachine * 0.8, `${times}`);
});

test('Duel_Across15Meters_AutomaticShotgunIsWorseThanSubmachineGuns', () => {
  // Arrange
  const distance = 15;

  // Act
  const [automatic, submachine] = [timeToKill('aa12', distance), worst(SUBMACHINE, distance)];

  // Assert
  assert.ok(automatic > submachine * 2, `${[automatic, submachine]}`);
});

test('Duel_SemiAutomaticSniper_LosesCloseToSubmachineGunsAndBeatsRiflesFarAway', () => {
  // Arrange
  const [near, far] = [10, 100];

  // Act
  const [close, submachine, away, rifles, bolts] = [timeToKill('svch', near), best(SUBMACHINE, near), timeToKill('svch', far), best(RIFLES, far), best(SNIPERS, far)];

  // Assert
  assert.ok(submachine < close && bolts < away && away < rifles, `${[submachine, close, bolts, away, rifles]}`);
});

test('Duel_MagazineShotgun_StandsBetweenPumpAndAutomatic', () => {
  // Arrange
  const distance = 10;

  // Act
  const [pump, magazine, automatic] = ['shotgun', 'saiga', 'aa12'].map((name) => timeToKill(name, distance));

  // Assert
  assert.ok(magazine < pump && Math.abs(magazine - automatic) < 0.1, `${[pump, magazine, automatic]}`);
});
