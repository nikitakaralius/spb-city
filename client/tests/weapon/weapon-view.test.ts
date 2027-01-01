import assert from 'node:assert/strict';
import { test } from 'node:test';

import { matchesGolden } from '../support/golden.ts';
import { startRig, turnCamera } from '../support/weapon-rig.ts';
import type { Rig } from '../support/weapon-rig.ts';
import type { WeaponName } from '../../src/weapon/catalog.ts';
import type { PerspectiveCamera } from 'three';
import type { MeshCall } from '../support/weapon-rig.ts';

const NAMES = ['pistol', 'rifle', 'shotgun'] as const;
const armed = async (name: WeaponName, options?: Parameters<typeof startRig>[0]) => {
  const rig = await startRig(options);
  rig.arm(name);
  return rig;
};
const near = (actual: number, expected: number, gap = 1e-3) => assert.ok(Math.abs(actual - expected) < gap, `${actual} вместо ${expected}`);
const solids = (drawn: MeshCall[]) => drawn.filter(({ layer }) => layer === 'solid').map(({ mesh, uniforms: { offset, turn, shift, twist, pivot } }) => ({ mesh, offset, turn, shift, twist, pivot }));

/** Записывает, где детали оружия, раз в every кадров. */
const film = (rig: Rig, count: number, every: number, move: (frame: number) => void = () => {}) => {
  const path: unknown[] = [];
  for (let i = 0; i < count; i++) {
    move(i);
    const drawn = rig.drawFrame();
    if (i % every === 0) path.push(solids(drawn));
  }
  return path;
};
const walk = (rig: Rig, speed: number) => () => {
  rig.game.player.y += speed / 60;
  rig.game.player.bobPhase += speed / 30;
};

for (const name of NAMES) {
  test(`Frame_${name}Raised_MovesAsBefore`, async () => {
    // Arrange
    const rig = await startRig();
    rig.arm(name === 'pistol' ? 'rifle' : 'pistol');
    rig.weapon.select(name);

    // Act
    const path = film(rig, 48, 6);

    // Assert
    matchesGolden(`weapon/weapon-raise-${name}`, path);
  });

  test(`Frame_${name}WalkingAndTurning_SwaysAsBefore`, async () => {
    // Arrange
    const rig = await armed(name);
    const step = walk(rig, 4);

    // Act
    const path = film(rig, 60, 6, () => {
      step();
      rig.game.player.yaw += 0.03;
      rig.game.player.pitch += 0.01;
    });

    // Assert
    matchesGolden(`weapon/weapon-walk-${name}`, path);
  });

  test(`Frame_${name}Aiming_MovesToEyeAsBefore`, async () => {
    // Arrange
    const rig = await armed(name);
    rig.press(2);

    // Act
    const path = film(rig, 30, 3);

    // Assert
    matchesGolden(`weapon/weapon-aim-${name}`, path);
  });

  test(`Frame_${name}Shot_RecoilsAsBefore`, async () => {
    // Arrange
    const rig = await armed(name);
    rig.press();

    // Act
    const path = film(rig, 60, 3);

    // Assert
    matchesGolden(`weapon/weapon-recoil-${name}`, path);
  });

  test(`Frame_${name}ShotWhileAiming_RecoilsAsBefore`, async () => {
    // Arrange
    const rig = await armed(name);
    rig.press(2);
    rig.seconds(1);
    rig.press();

    // Act
    const path = film(rig, 45, 3);

    // Assert
    matchesGolden(`weapon/weapon-recoil-aimed-${name}`, path);
  });

  test(`Frame_${name}Running_SwingsAsBefore`, async () => {
    // Arrange
    const rig = await armed(name);
    const step = walk(rig, 7);
    const move = () => {
      rig.weapon.running(true, 1);
      step();
    };

    // Act
    const path = film(rig, 60, 6, move);

    // Assert
    matchesGolden(`weapon/weapon-run-${name}`, path);
  });

  test(`Frame_${name}RunningFast_HoldsWeaponHighInOneHandAsBefore`, async () => {
    // Arrange
    const rig = await armed(name);
    const step = walk(rig, 9);
    for (let i = 0; i < 2; i++) {
      rig.key('ShiftLeft');
      rig.frames(2);
    }

    // Act
    const path = film(rig, 60, 6, () => {
      rig.weapon.running(true, 1);
      step();
    });

    // Assert
    matchesGolden(`weapon/weapon-sprint-${name}`, path);
  });

  for (const [kind, loaded] of [['partial', 5], ['empty', 0]] as const)
    test(`Frame_${name}Reload${kind}_MovesHandsAsBefore`, async () => {
      // Arrange
      const rig = await armed(name);
      Object.assign(rig.weapon.ammo[name], { loaded, reserve: 2 });
      rig.weapon.reload();

      // Act
      const path = film(rig, 156, 6);

      // Assert
      matchesGolden(`weapon/weapon-reload-${kind}-${name}`, path);
    });
}

test('Frame_NarrowScreen_KeepsWeaponInView', async () => {
  // Arrange
  const rig = await armed('rifle', { world: { width: 400, height: 860 } });

  // Act
  const drawn = rig.drawFrame();

  // Assert
  const { lens, offset } = drawn.find(({ mesh }) => mesh === 'rifle frame')!.uniforms;
  matchesGolden('weapon/weapon-narrow', { lens, offset, viewport: rig.overlay.viewport() });
});

test('Frame_WindowResized_FitsCanvasToWindow', async () => {
  // Arrange
  const rig = await armed('pistol');
  Object.assign(globalThis, { innerWidth: 800, innerHeight: 600, devicePixelRatio: 3 });

  // Act
  rig.frames(1);

  // Assert
  const { width, height } = rig.find('#gun') as HTMLCanvasElement;
  assert.deepEqual([width, height, rig.overlay.viewport()], [1600, 1200, [0, 0, 1600, 1200]]);
});

test('Frame_CameraTurned_LightsWeaponFromSunSide', async () => {
  // Arrange
  const rig = await armed('pistol');
  turnCamera(rig.game, { yaw: 0.8, pitch: 0.3 });

  // Act
  const { sun, sunColor, sky, earth } = rig.drawFrame().find(({ mesh }) => mesh === 'pistol frame')!.uniforms;

  // Assert
  matchesGolden('weapon/weapon-light', { sun, sunColor, sky, earth });
});

test('Frame_Idle_DrawsEveryPartWithDepth', async () => {
  // Arrange
  const rig = await armed('rifle');

  // Act
  const drawn = rig.drawFrame().filter(({ layer }) => layer === 'solid');

  // Assert
  assert.deepEqual(drawn.map(({ mesh, depth, blend }) => [mesh, depth, blend]), ['rifle frame', 'rifle slide', 'rifle magazine', 'hand'].map((mesh) => [mesh, true, null]));
});

for (const name of ['pistol', 'shotgun'] as const)
  test(`Frame_${name}Idle_DrawsOnlyVisibleParts`, async () => {
    // Arrange
    const rig = await armed(name);

    // Act
    const meshes = solids(rig.drawFrame()).map(({ mesh }) => mesh);

    // Assert
    assert.deepEqual(meshes, { pistol: ['pistol frame', 'pistol slide', 'pistol magazine'], shotgun: ['shotgun frame', 'shotgun slide', 'bead', 'hand'] }[name]);
  });

test('Frame_WeaponUploaded_KeepsPositionNormalColorPerVertex', async () => {
  // Arrange
  const rig = await armed('pistol');

  // Act
  const { vertices } = rig.drawFrame().find(({ mesh }) => mesh === 'pistol slide')!;

  // Assert
  matchesGolden('weapon/weapon-vertices', vertices);
});

for (const [name, look, speed] of [['pistol', 0.88, 0.6], ['rifle', 0.8, 0.6], ['shotgun', 0.88, 0.6]] as const)
  test(`Aim_${name}_SlowsLookAndWalk`, async () => {
    // Arrange
    const rig = await armed(name);

    // Act
    rig.press(2);
    rig.seconds(0.5);

    // Assert
    near(rig.weapon.lookSpeed(), look);
    near(rig.weapon.walkSpeed(), speed);
  });

test('Aim_FromHip_ChangesNoSpeed', async () => {
  // Arrange
  // Act
  const { weapon } = await armed('rifle');

  // Assert
  assert.deepEqual([weapon.lookSpeed(), weapon.walkSpeed()], [1, 1]);
});

test('Aim_ThenCar_ChangesNoSpeed', async () => {
  // Arrange
  const rig = await armed('rifle');
  rig.press(2);
  rig.seconds(0.5);

  // Act
  rig.game.mode = 'car';

  // Assert
  assert.deepEqual([rig.weapon.lookSpeed(), rig.weapon.walkSpeed()], [1, 1]);
});

for (const [name, leave] of [
  ['ButtonLifted', (rig: Rig) => rig.lift(2)],
  ['WindowLeft', () => dispatchEvent(new Event('blur'))],
  ['PointerLockLost', ({ document }: Rig) => document.dispatchEvent(new Event('pointerlockchange'))],
] as const)
  test(`Aim_${name}_ReturnsToHip`, async () => {
    // Arrange
    const rig = await armed('rifle');
    rig.press(2);
    rig.seconds(0.5);

    // Act
    leave(rig);
    rig.seconds(0.5);

    // Assert
    assert.equal(rig.weapon.lookSpeed(), 1);
  });

test('Aim_FireButtonLifted_KeepsAiming', async () => {
  // Arrange
  const rig = await armed('rifle');
  rig.press(2);
  rig.seconds(0.5);

  // Act
  rig.click();
  rig.seconds(0.5);

  // Assert
  near(rig.weapon.lookSpeed(), 0.8);
});

test('Aim_DuringReload_WaitsForItsEnd', async () => {
  // Arrange
  const rig = await armed('pistol');
  rig.weapon.ammo.pistol.loaded = 5;
  rig.weapon.reload();
  rig.press(2);

  // Act
  rig.seconds(1);
  const during = rig.weapon.lookSpeed();
  rig.seconds(1);

  // Assert
  assert.equal(during, 1);
  near(rig.weapon.lookSpeed(), 0.88);
});

test('Aim_WeaponStillRising_Waits', async () => {
  // Arrange
  const rig = await armed('pistol');
  rig.weapon.select('rifle');
  rig.press(2);

  // Act
  rig.frames(6);
  const early = rig.weapon.lookSpeed();
  rig.seconds(0.5);

  // Assert
  assert.equal(early, 1);
  near(rig.weapon.lookSpeed(), 0.8);
});

const crosshair = (rig: Rig) => ({ opacity: Number(rig.find('#aim').style.opacity), gap: Number.parseFloat(rig.find('#aim').style.getPropertyValue('--gap')) });

test('Crosshair_Aiming_Disappears', async () => {
  // Arrange
  const rig = await armed('rifle');
  const { opacity } = crosshair(rig);

  // Act
  rig.press(2);
  rig.seconds(0.5);

  // Assert
  assert.deepEqual([opacity, crosshair(rig).opacity], [1, 0]);
});

for (const [name, gap] of [['pistol', 21.2], ['rifle', 28.1], ['shotgun', 43.6]] as const)
  test(`Crosshair_${name}Standing_ShowsSpreadInPixels`, async () => {
    // Arrange
    // Act
    const rig = await armed(name);

    // Assert
    assert.equal(crosshair(rig).gap, gap);
  });

for (const [name, change] of [['Walking', (rig: Rig) => walk(rig, 4)], ['InAir', ({ game }: Rig) => () => (game.player.air = true)]] as const)
  test(`Crosshair_${name}_GetsWider`, async () => {
    // Arrange
    const rig = await armed('pistol');
    const { gap } = crosshair(rig);

    // Act
    rig.seconds(0.5, change(rig));

    // Assert
    assert.ok(crosshair(rig).gap > gap * 1.5);
  });

test('Crosshair_AirFlagInBoat_IsIgnored', async () => {
  // Arrange
  const rig = await armed('pistol');
  const { gap } = crosshair(rig);
  Object.assign(rig.game, { mode: 'boat' });
  rig.game.player.air = true;

  // Act
  rig.seconds(0.5);

  // Assert
  assert.equal(crosshair(rig).gap, gap);
});

for (const name of NAMES)
  test(`Reticle_${name}Aiming_GlowsAtScreenCenter`, async () => {
    // Arrange
    const rig = await armed(name);
    rig.weapon.modules.fit(name, 'sight', name === 'rifle' ? 'holographic' : 'reflex');
    rig.press(2);
    rig.seconds(1);

    // Act
    const { vertices, depth } = rig.drawFrame().find(({ layer }) => layer === 'reticle')!;

    // Assert
    const [x, y] = [0, 1].map((axis) => vertices.reduce((sum: number, [position]) => sum + position[axis] / position[3], 0) / vertices.length);
    near(x, 0);
    near(y, 0);
    assert.equal(depth, true);
  });

test('Reticle_BareRifleAiming_IsNotDrawn', async () => {
  // Arrange
  const rig = await armed('rifle');
  rig.press(2);

  // Act
  rig.seconds(1);

  // Assert
  assert.equal(rig.drawFrame().some(({ layer }) => layer === 'reticle'), false);
});

test('Reticle_WeaponTurnedAway_IsNotDrawn', async () => {
  // Arrange
  const rig = await armed('pistol');
  rig.seconds(1, () => {
    rig.weapon.running(true, 1);
    rig.game.player.y += 0.15;
    rig.key('ShiftLeft');
  });

  // Act
  const drawn = rig.drawFrame();

  // Assert
  assert.equal(drawn.some(({ layer }) => layer === 'reticle'), false);
});

test('Running_Asked_IsAllowed', async () => {
  // Arrange
  // Act
  const { weapon } = await armed('rifle');

  // Assert
  assert.deepEqual([weapon.running(true, 1), weapon.running(false, 1)], [true, false]);
});

for (const [name, button] of [['Aiming', 2], ['Firing', 0]] as const)
  test(`Running_While${name}_IsRefused`, async () => {
    // Arrange
    const rig = await armed('rifle');

    // Act
    rig.press(button);

    // Assert
    assert.equal(rig.weapon.running(true, 1), false);
  });

test('Running_WeaponPutAwayWhileAimHeld_IsAllowed', async () => {
  // Arrange
  const rig = await armed('rifle');
  rig.press(2);

  // Act
  rig.weapon.select('rifle');

  // Assert
  assert.equal(rig.weapon.running(true, 1), true);
});

test('Boost_ShiftPressedTwice_SpeedsUpRun', async () => {
  // Arrange
  const rig = await armed('pistol');
  rig.weapon.running(true, 1);
  const usual = rig.weapon.boost();

  // Act
  rig.key('ShiftLeft');
  rig.frames(2);
  rig.key('ShiftLeft');
  rig.weapon.running(true, 1);

  // Assert
  assert.deepEqual([usual, rig.weapon.boost()], [1, 1.2]);
});

test('Boost_BigMagazine_SlowsRunOnlyInHands', async () => {
  // Arrange
  const rig = await armed('rifle');
  const small = rig.weapon.boost();

  // Act
  rig.weapon.modules.fit('rifle', 'magazine', 'long');
  const big = rig.weapon.boost();
  rig.weapon.select('pistol');

  // Assert
  assert.deepEqual([small, big, rig.weapon.boost()], [1.04, 0.9, 1]);
});

test('View_NoWeaponInHands_LeavesCameraAlone', async () => {
  // Arrange
  const rig = await armed('pistol');
  rig.weapon.select('pistol');
  const camera = { fov: 60 };

  // Act
  const angles = rig.weapon.view(0.1, 0.2, 0.3, camera as PerspectiveCamera);

  // Assert
  assert.deepEqual([angles, camera.fov], [[0.1, 0.2, 0.3], 60]);
});

test('View_Idle_LeavesCameraAlone', async () => {
  // Arrange
  const rig = await armed('pistol');
  const camera = { fov: 60 };

  // Act
  const angles = rig.weapon.view(0.1, 0.2, 0.3, camera as PerspectiveCamera);

  // Assert
  angles.forEach((value: number, i: number) => near(value, [0.1, 0.2, 0.3][i], 1e-9));
  near(camera.fov, 60, 1e-9);
});

test('View_Aiming_ZoomsIn', async () => {
  // Arrange
  const rig = await armed('rifle');
  rig.press(2);
  rig.seconds(1);
  const camera = { fov: 60 };

  // Act
  rig.weapon.view(0, 0, 0, camera as PerspectiveCamera);

  // Assert
  near(camera.fov, 48);
});

const SCENES = {
  shot: (rig: Rig) => rig.press(),
  aimed(rig: Rig) {
    rig.press(2);
    rig.seconds(1);
    rig.press();
  },
  reload(rig: Rig) {
    rig.weapon.ammo.shotgun.loaded = 5;
    rig.weapon.reload();
  },
};
for (const [name, begin] of Object.entries(SCENES))
  test(`View_During${name}_ShakesCameraAsBefore`, async () => {
    // Arrange
    const rig = await armed('shotgun');
    begin(rig);
    const path: unknown[] = [];

    // Act
    rig.frames(60, (i: number) => {
      const camera = { fov: 60 };
      const angles = rig.weapon.view(0, 0, 0, camera as PerspectiveCamera);
      if (i % 3 === 0) path.push([angles, camera.fov]);
    });

    // Assert
    matchesGolden(`weapon/weapon-camera-${name}`, path);
  });

test('View_Running_ShakesCameraAsBefore', async () => {
  // Arrange
  const rig = await armed('rifle');
  const step = walk(rig, 7);
  const path: unknown[] = [];

  // Act
  rig.frames(60, (i: number) => {
    rig.weapon.running(true, 1);
    step();
    if (i % 3 === 0) path.push(rig.weapon.view(0, 0, 0, { fov: 60 } as PerspectiveCamera));
  });

  // Assert
  matchesGolden('weapon/weapon-camera-run', path);
});

test('Frame_AfterLongPause_LimitsTimeStep', async () => {
  // Arrange
  const rig = await armed('rifle');
  Object.assign(rig.weapon.ammo.rifle, { loaded: 5 });
  rig.weapon.reload();

  // Act
  rig.clock.frame(5000);

  // Assert
  assert.equal(Boolean(rig.weapon.state.reload), true);
});
