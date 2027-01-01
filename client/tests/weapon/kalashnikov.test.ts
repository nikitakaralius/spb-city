import assert from 'node:assert/strict';
import { test } from 'node:test';

import { WEAPONS } from '../../src/weapon/catalog.ts';
import { PROFILES } from '../../src/weapon/recoil/profiles.ts';
import { createRecoil } from '../../src/weapon/recoil.ts';
import type { WeaponName } from '../../src/weapon/catalog.ts';

const FAMILY = ['ak12', 'akm', 'vityaz', 'saiga'] as const;
const NEW = [...FAMILY, 'pp2000', 'svch'] as const;
const FRAME = 1 / 120;

const planOf = (name: WeaponName, dry: boolean) => WEAPONS[name].reload({ dry, count: 30 });
const framesOf = (name: WeaponName, dry: boolean) => {
  const plan = planOf(name, dry);
  return Array.from({ length: Math.floor(plan.duration / FRAME) }, (_, i) => plan.pose(i * FRAME));
};

/** Доля толчка взгляда, которая осталась к следующему выстрелу. */
const leftover = (name: WeaponName) => {
  const recoil = createRecoil(name);
  recoil.shot();
  let peak = 0;
  for (let time = 0; time < WEAPONS[name].interval; time += FRAME) {
    recoil.step(FRAME);
    peak = Math.max(peak, recoil.view().turn[0]);
  }
  return recoil.view().turn[0] / peak;
};

for (const name of FAMILY) {
  test(`Reload_${name}Empty_HandRacksBolt`, () => {
    // Act
    const slides = framesOf(name, true).map(({ slide }) => slide ?? 0);

    // Assert
    assert.equal(Math.max(...slides), 1);
    assert.deepEqual([slides[0], slides.at(-1)], [0, 0]);
  });

  test(`Reload_${name}WithRoundInChamber_LeavesBoltAlone`, () => {
    // Act
    const [plan, frames] = [planOf(name, false), framesOf(name, false)];

    // Assert
    assert.ok(frames.every(({ slide }) => !slide));
    assert.ok(plan.steps.every(({ sound }) => sound !== 'bolt'));
  });

  test(`Reload_${name}_MagazineNeverJumpsInHand`, () => {
    // Arrange
    const { grab } = WEAPONS[name];
    const frames = framesOf(name, false);

    // Act
    const jumps = frames.slice(1).filter(({ magazine, hand }, i) => {
      const before = frames[i];
      if (magazine === before.magazine || magazine === 'none' || before.magazine === 'none') return false;
      return Math.hypot(...hand.shift.map((value, axis) => value - grab[axis])) > 0.004;
    });

    // Assert
    assert.deepEqual(jumps, []);
  });
}

for (const name of NEW)
  test(`Shot_${name}InBurst_EachKickStartsFromRest`, () => {
    // Act
    const left = leftover(name);

    // Assert
    assert.ok(Math.abs(left) < 0.2, `${left}`);
  });

test('Shot_Kalashnikov_KicksTwiceAsHardAsRifle', () => {
  assert.ok(PROFILES.akm.back[0] > PROFILES.rifle.back[0] * 2 && PROFILES.akm.view.pitch[0] > PROFILES.rifle.view.pitch[0] * 2);
});
