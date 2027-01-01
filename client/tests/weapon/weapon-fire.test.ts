import assert from 'node:assert/strict';
import { test } from 'node:test';

import { matchesGolden } from '../support/golden.ts';
import { createMan, removeScatter, startRig, turnCamera } from '../support/weapon-rig.ts';
import type { Rig } from '../support/weapon-rig.ts';
import type { WeaponName } from '../../src/weapon/catalog.ts';
import type { MeshCall } from '../support/weapon-rig.ts';

const NAMES = ['pistol', 'rifle', 'shotgun'] as const;
const armed = async (name: WeaponName, options?: Parameters<typeof startRig>[0]) => {
  const rig = await startRig(options);
  rig.arm(name);
  return rig;
};
const quads = (drawn: MeshCall[], layer: string) => drawn.filter((draw) => draw.layer === layer).reduce((sum: number, { count }) => sum + count / 6, 0);

for (const [name, left] of [['pistol', 14], ['shotgun', 6]] as const)
  test(`Press_${name}Held_ShootsOnce`, async () => {
    // Arrange
    const rig = await armed(name);

    // Act
    rig.press();
    rig.seconds(2);

    // Assert
    assert.equal(rig.weapon.ammo[name].loaded, left);
  });

test('Press_RifleHeldForSecond_ShootsTwelveTimes', async () => {
  // Arrange
  const rig = await armed('rifle');

  // Act
  rig.press();
  rig.seconds(1);

  // Assert
  assert.equal(rig.weapon.ammo.rifle.loaded, 18);
});

test('Lift_RifleBurst_StopsShooting', async () => {
  // Arrange
  const rig = await armed('rifle');
  rig.press();
  rig.seconds(0.5);

  // Act
  rig.lift();
  const { loaded } = rig.weapon.ammo.rifle;
  rig.seconds(0.5);

  // Assert
  assert.equal(rig.weapon.ammo.rifle.loaded, loaded);
});

test('Release_FromTouchButton_StopsRifle', async () => {
  // Arrange
  const rig = await armed('rifle');
  rig.weapon.pull();
  rig.frames(2);

  // Act
  rig.weapon.release();
  rig.seconds(0.5);

  // Assert
  assert.equal(rig.weapon.ammo.rifle.loaded, 29);
});

for (const [name, frames] of [['pistol', 11], ['shotgun', 48]] as const)
  test(`Press_${name}AgainRightAfterShot_WaitsForInterval`, async () => {
    // Arrange
    const rig = await armed(name);
    const { loaded } = rig.weapon.ammo[name];
    rig.click();
    rig.press();

    // Act
    rig.frames(frames - 1);
    const early = rig.weapon.ammo[name].loaded;
    rig.frames(2);

    // Assert
    assert.deepEqual([early, rig.weapon.ammo[name].loaded], [loaded - 1, loaded - 2]);
  });

test('Press_PointerFree_DoesNotShoot', async () => {
  // Arrange
  const rig = await armed('pistol');
  rig.lockPointer(null);

  // Act
  rig.click();

  // Assert
  assert.equal(rig.weapon.ammo.pistol.loaded, 15);
});

for (const button of [1, 2])
  test(`Press_MouseButton${button}_DoesNotShoot`, async () => {
    // Arrange
    const rig = await armed('pistol');

    // Act
    rig.press(button);
    rig.frames(5);

    // Assert
    assert.equal(rig.weapon.ammo.pistol.loaded, 15);
  });

test('Press_NoWeaponInHands_DoesNothing', async () => {
  // Arrange
  const rig = await armed('pistol');
  rig.weapon.select('pistol');

  // Act
  rig.click();

  // Assert
  assert.deepEqual([rig.weapon.ammo.pistol.loaded, rig.soundNames()], [15, []]);
});

for (const [name, leave] of [['Blur', () => dispatchEvent(new Event('blur'))], ['PointerLockLost', ({ document }: Rig) => document.dispatchEvent(new Event('pointerlockchange'))]] as const)
  test(`${name}_WhileFiring_StopsRifle`, async () => {
    // Arrange
    const rig = await armed('rifle');
    rig.press();
    rig.frames(2);

    // Act
    leave(rig);
    rig.seconds(0.5);

    // Assert
    assert.equal(rig.weapon.ammo.rifle.loaded, 29);
  });

for (const [button, pointerType, seen] of [[0, 'mouse', 0], [2, 'mouse', 0], [1, 'mouse', 1], [0, 'touch', 1]] as const)
  test(`PointerDown_${pointerType}Button${button}_ReachesEngine${seen}Times`, async () => {
    // Arrange
    const rig = await armed('pistol');
    let count = 0;
    addEventListener('pointerdown', () => count++);

    // Act
    rig.send(new PointerEvent('pointerdown', { button, pointerType, bubbles: true }));

    // Assert
    assert.equal(count, seen);
  });

for (const [locked, prevented] of [[true, true], [false, false]] as const)
  test(`ContextMenu_PointerLocked${locked}_PreventedIs${prevented}`, async () => {
    // Arrange
    const rig = await armed('pistol');
    if (!locked) rig.lockPointer(null);

    // Act
    const event = rig.send(new MouseEvent('contextmenu', { bubbles: true, cancelable: true }));

    // Assert
    assert.equal(event.defaultPrevented, prevented);
  });

for (const name of NAMES) {
  test(`Shot_${name}_PlaysItsSound`, async () => {
    // Arrange
    const rig = await armed(name);

    // Act
    rig.click();

    // Assert
    assert.deepEqual(rig.soundNames(), [`${name}-shot`]);
  });

  test(`Shot_${name}_KicksViewAsBefore`, async () => {
    // Arrange
    const rig = await armed(name);
    const path: number[][] = [];

    // Act
    rig.click();
    rig.frames(60, () => path.push([rig.game.player.pitch, rig.game.player.yaw]));

    // Assert
    matchesGolden(`weapon/weapon-kick-${name}`, path.filter((_, i) => i % 3 === 0));
  });

  test(`Shot_${name}_DrawsFlashSmokeAndTracersAsBefore`, async () => {
    // Arrange
    const rig = await armed(name);
    rig.press();

    // Act
    const drawn = [rig.drawFrame(), rig.drawFrame()].flat();

    // Assert
    matchesGolden(`weapon/weapon-shot-${name}`, drawn.filter(({ layer }) => layer !== 'solid').map(({ layer, count, vertices, uniforms, depth, blend }) =>
      ({ layer, count, vertices: vertices.filter((_, i: number) => i % 6 < 2 && i < 60), uniforms, depth, blend })));
  });
}

test('Shot_SoundSwitchedOff_IsSilent', async () => {
  // Arrange
  const rig = await armed('pistol');
  (rig.game.citySound as { on: boolean }).on = false;

  // Act
  rig.click();

  // Assert
  assert.deepEqual(rig.soundNames(), []);
});

test('Shot_AudioSuspended_IsSilent', async () => {
  // Arrange
  const rig = await armed('pistol');
  rig.speaker.state = 'suspended';

  // Act
  rig.click();

  // Assert
  assert.deepEqual(rig.soundNames(), []);
});

test('SoundPlay_WithLoudnessAndPan_PassesBoth', async () => {
  // Arrange
  const rig = await armed('pistol');

  // Act
  rig.weapon.sound.play('shot', 'pistol', 0.5, -0.8);

  // Assert
  const [{ name, level, pan }] = rig.sounds();
  assert.deepEqual([name, level, pan], ['pistol-shot', 0.45, -0.8]);
});

test('Shot_OwnWeapon_SoundsInCenter', async () => {
  // Arrange
  const rig = await armed('pistol');

  // Act
  rig.click();

  // Assert
  assert.equal(rig.sounds()[0].pan, 0);
});

for (const [name, tracers] of [['pistol', 1], ['rifle', 1], ['shotgun', 9]] as const)
  test(`Shot_${name}_Leaves${tracers}Tracers`, async () => {
    // Arrange
    const rig = await armed(name);
    rig.click();

    // Act
    const [first] = rig.drawFrame();

    // Assert
    assert.deepEqual([first.layer, first.count], ['glow', tracers * 6]);
  });

test('Shot_AfterEighthOfSecond_TracerAndFlashAreGone', async () => {
  // Arrange
  const rig = await armed('pistol');
  rig.click();

  // Act
  rig.seconds(0.125);

  // Assert
  assert.equal(quads(rig.drawFrame(), 'glow'), 0);
});

for (const [name, puffs] of [['pistol', 3], ['rifle', 2], ['shotgun', 9]] as const)
  test(`Shot_${name}_Releases${puffs}Puffs`, async () => {
    // Arrange
    const rig = await armed(name);
    rig.press();

    // Act
    const drawn = rig.drawFrame();

    // Assert
    assert.equal(drawn.find(({ layer }) => layer === 'smoke')!.count, puffs * 6);
  });

test('Shot_BarrelHot_SmokeTrailsForSecondAndFades', async () => {
  // Arrange
  const rig = await armed('pistol');
  rig.click();

  // Act
  rig.seconds(1.2);
  const later = quads(rig.drawFrame(), 'smoke');
  rig.seconds(4);

  // Assert
  assert.ok(later > 10);
  assert.equal(quads(rig.drawFrame(), 'smoke'), 0);
});

test('Shot_FirstFrame_LightsWeaponWithFlash', async () => {
  // Arrange
  const rig = await armed('pistol');
  const calm = rig.drawFrame().find(({ mesh }) => mesh === 'pistol frame')!.uniforms.flash;
  rig.press();

  // Act
  const lit = rig.drawFrame().find(({ mesh }) => mesh === 'pistol frame')!.uniforms.flash;

  // Assert
  assert.equal(calm, 0);
  assert.ok((lit as unknown as number) > 1);
});

test('Shot_AimingThroughSight_HidesFlashBehindWeapon', async () => {
  // Arrange
  const rig = await armed('pistol');
  rig.press(2);
  rig.seconds(1);
  rig.press();

  // Act
  const drawn = rig.drawFrame();

  // Assert
  assert.equal(drawn.at(-1)!.depth, true);
});

test('Shot_FromHip_DrawsFlashOverWeapon', async () => {
  // Arrange
  const rig = await armed('pistol');
  rig.press();

  // Act
  const drawn = rig.drawFrame();

  // Assert
  assert.deepEqual([drawn.at(-1)!.layer, drawn.at(-1)!.depth], ['glow', false]);
});

for (const name of ['pistol', 'rifle'] as const)
  test(`Shot_${name}_ThrowsCaseAtOnce`, async () => {
    // Arrange
    const rig = await armed(name);

    // Act
    rig.click();

    // Assert
    assert.equal(rig.scattered().shells.length, 1);
  });

for (const name of NAMES)
  test(`Shot_${name}_CaseFliesOutAsBefore`, async () => {
    // Arrange
    const rig = await armed(name);
    turnCamera(rig.game, { yaw: 0.6, pitch: 0.2 });
    rig.game.player.yaw = 0.6;
    rig.click();
    const path: unknown[] = [];

    // Act
    rig.frames(60, (i: number) => i % 6 === 0 && path.push(rig.scattered().shells));

    // Assert
    matchesGolden(`weapon/weapon-case-${name}`, path);
  });

test('Shot_Shotgun_PumpsAndThenThrowsCase', async () => {
  // Arrange
  const rig = await armed('shotgun');
  rig.click();

  // Act
  rig.seconds(0.2);
  const before = [rig.soundNames(), rig.scattered().shells.length];
  rig.seconds(0.3);
  const after = [rig.soundNames(), rig.scattered().shells.length];

  // Assert
  assert.deepEqual([before, after], [[['shotgun-shot'], 0], [['shotgun-pump'], 1]]);
});

test('Shot_LastShotgunShell_IsNotPumpedOut', async () => {
  // Arrange
  const rig = await armed('shotgun');
  Object.assign(rig.weapon.ammo.shotgun, { loaded: 1, reserve: 0 });
  rig.click();

  // Act
  rig.seconds(1);

  // Assert
  assert.deepEqual([rig.soundNames(), rig.scattered().shells.length], [['shotgun-shot'], 0]);
});

test('Shot_CaseLanded_RingsQuietly', async () => {
  // Arrange
  const rig = await armed('pistol');
  rig.click();
  rig.sounds();

  // Act
  rig.seconds(2);

  // Assert
  assert.deepEqual(rig.soundNames(), ['casing']);
});

for (const [name, shift] of [['pistol', 0.03], ['rifle', 0.06]] as const)
  test(`Shot_Last${name}Round_LocksSlideBack`, async () => {
    // Arrange
    const rig = await armed(name);
    Object.assign(rig.weapon.ammo[name], { loaded: 1, reserve: 0 });
    rig.click();

    // Act
    rig.seconds(1);

    // Assert
    const slide = rig.drawFrame().find(({ mesh }) => mesh === `${name} slide`);
    assert.deepEqual(slide!.uniforms.shift, [0, 0, shift]);
  });

test('Select_EmptyPistol_ShowsLockedSlide', async () => {
  // Arrange
  const rig = await armed('rifle');
  Object.assign(rig.weapon.ammo.pistol, { loaded: 0, reserve: 0 });

  // Act
  rig.arm('pistol');

  // Assert
  assert.deepEqual(rig.drawFrame().find(({ mesh }) => mesh === 'pistol slide')!.uniforms.shift, [0, 0, 0.03]);
});

test('Press_EmptyWithoutReserve_OnlyClicks', async () => {
  // Arrange
  const rig = await armed('pistol');
  Object.assign(rig.weapon.ammo.pistol, { loaded: 0, reserve: 0 });

  // Act
  rig.press();
  rig.seconds(1);

  // Assert
  assert.deepEqual([rig.soundNames(), rig.weapon.state.reload, rig.weapon.ammo.pistol.loaded], [['dry'], null, 0]);
});

test('Press_EmptyWithoutReserve_LetsRunWithButtonHeld', async () => {
  // Arrange
  const rig = await armed('pistol');
  Object.assign(rig.weapon.ammo.pistol, { loaded: 0, reserve: 0 });

  // Act
  rig.press();

  // Assert
  assert.equal(rig.weapon.running(true, 1), true);
});

test('Press_RifleHeldUntilLastRound_LetsRunWithButtonHeld', async () => {
  // Arrange
  const rig = await armed('rifle');
  Object.assign(rig.weapon.ammo.rifle, { loaded: 2, reserve: 0 });

  // Act
  rig.press();
  rig.seconds(1);

  // Assert
  assert.equal(rig.weapon.running(true, 1), true);
});

test('Press_EmptyWithReserve_ClicksAndReloads', async () => {
  // Arrange
  const rig = await armed('pistol');
  rig.weapon.ammo.pistol.loaded = 0;

  // Act
  rig.press();

  // Assert
  assert.deepEqual([rig.soundNames(), Boolean(rig.weapon.state.reload)], [['dry'], true]);
});

test('Press_RifleHeldUntilEmpty_ReloadsButDoesNotContinue', async () => {
  // Arrange
  const rig = await armed('rifle');
  rig.weapon.ammo.rifle.loaded = 2;

  // Act
  rig.press();
  rig.seconds(4);

  // Assert
  assert.deepEqual(rig.weapon.ammo.rifle, { loaded: 20, reserve: 100 });
});

test('Press_WhileRunning_ShootsAfterWeaponIsLowered', async () => {
  // Arrange
  const rig = await armed('rifle');
  const run = () => {
    rig.weapon.running(true, 1);
    rig.game.player.y += 0.12;
  };
  rig.seconds(1, run);
  rig.press();
  rig.lift();

  // Act
  rig.frames(1, run);
  const early = rig.weapon.ammo.rifle.loaded;
  rig.seconds(1, run);

  // Assert
  assert.deepEqual([early, rig.weapon.ammo.rifle.loaded], [30, 29]);
});

test('Shot_AtEmptySky_LeavesNoTraces', async () => {
  // Arrange
  const rig = await armed('pistol');
  turnCamera(rig.game, { pitch: 0.5 });

  // Act
  rig.click();

  // Assert
  assert.deepEqual(rig.game.log, []);
});

test('Shot_FromHip_WidensCrosshairAndThenCalms', async () => {
  // Arrange
  const rig = await armed('pistol');
  const gap = () => Number.parseFloat(rig.find('#aim').style.getPropertyValue('--gap'));
  const calm = gap();

  // Act
  rig.click();
  rig.frames(1);
  const wide = gap();
  rig.seconds(3);

  // Assert
  assert.ok(wide > calm * 1.2, `${calm} -> ${wide}`);
  assert.equal(gap(), calm);
});

test('Shot_AtPersonTwice_TellsWitnessesOnlyAboutFirst', async () => {
  // Arrange
  const man = createMan(3);
  const rig = await armed('pistol', { overrides: { people: [man] } });
  rig.click();
  rig.seconds(1);
  turnCamera(rig.game, { pitch: -0.45 });

  // Act
  rig.click();

  // Assert
  assert.deepEqual(rig.witnessed.map(({ people: men, scared }) => [men.length, men[0] === man, scared.length]), [[1, true, 0]]);
});

test('Shot_Aiming_MakesFlashAlmostTwiceSmaller', async () => {
  // Arrange
  const rig = await armed('pistol');
  removeScatter();
  const flashWidth = () => {
    rig.press();
    const across = rig.drawFrame().at(-1)!.vertices.map(([[x]]) => x);
    return Math.max(...across) - Math.min(...across);
  };
  const hip = flashWidth();
  rig.press(2);
  rig.seconds(1);

  // Act
  const aimed = flashWidth();

  // Assert
  assert.equal((aimed / hip).toFixed(2), '0.55');
});

test('Shot_ThenRun_WaitsThirdOfSecond', async () => {
  // Arrange
  const rig = await armed('pistol');
  rig.click();

  // Act
  const atOnce = rig.weapon.running(true, 1);
  rig.seconds(0.4);

  // Assert
  assert.deepEqual([atOnce, rig.weapon.running(true, 1)], [false, true]);
});

test('Select_BarrelHot_NewWeaponDoesNotSmoke', async () => {
  // Arrange
  const rig = await armed('shotgun');
  rig.click();

  // Act
  rig.weapon.select('pistol');
  rig.seconds(2.1);

  // Assert
  assert.equal(quads(rig.drawFrame(), 'smoke'), 0);
});

test('Select_AfterBurst_StartsWithNarrowCrosshair', async () => {
  // Arrange
  const rig = await armed('pistol');
  const gap = () => rig.find('#aim').style.getPropertyValue('--gap');
  const calm = gap();
  rig.arm('rifle');
  rig.press();
  rig.seconds(1);

  // Act
  rig.weapon.select('pistol');
  rig.frames(1);

  // Assert
  assert.equal(gap(), calm);
});

test('Frame_ReturnedFromCar_SmokeAndTracersAreGone', async () => {
  // Arrange
  const rig = await armed('pistol');
  rig.click();
  rig.game.mode = 'car';
  rig.frames(1);

  // Act
  rig.game.mode = 'walk';
  const drawn = rig.drawFrame();

  // Assert
  assert.equal(drawn[0].layer, 'solid');
});

test('Shot_ThenTurnedBack_TracerBehindIsNotDrawn', async () => {
  // Arrange
  const rig = await armed('pistol');
  rig.click();
  turnCamera(rig.game, { yaw: Math.PI });

  // Act
  const drawn = rig.drawFrame();

  // Assert
  assert.equal(drawn[0].layer, 'solid');
});

test('Press_PistolTappedTooEarly_ShootsWhenReady', async () => {
  // Arrange
  const rig = await armed('pistol');
  rig.click();

  // Act
  rig.click();
  rig.seconds(0.3);

  // Assert
  assert.equal(rig.weapon.ammo.pistol.loaded, 13);
});
