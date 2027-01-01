import assert from 'node:assert/strict';
import { test } from 'node:test';

import { layOut, nearestTile, scaleFor, TILE } from '../../src/weapon/bench/layout.ts';
import { RACKS } from '../../src/weapon/modules/catalog.ts';
import { startRig } from '../support/weapon-rig.ts';
import type { Rig } from '../support/weapon-rig.ts';

const SCREENS = [{ width: 1280, height: 720 }, { width: 1920, height: 1080 }, { width: 900, height: 420 }];

const move = (rig: Rig, x: number, y: number) => {
  const event = new PointerEvent('pointermove', { bubbles: true });
  Object.defineProperties(event, { movementX: { value: x }, movementY: { value: y } });
  rig.send(event);
};
const handSeen = (rig: Rig) => rig.drawFrame().some(({ mesh }) => /hand/i.test(mesh as string));
const letGo = (rig: Rig) => rig.send(new KeyboardEvent('keyup', { code: 'KeyX', bubbles: true }));
const start = async () => {
  const rig = await startRig();
  rig.arm('rifle');
  return rig;
};
const choose = (rig: Rig, slot: string, option: string) => {
  const { x, y } = layOut(RACKS.rifle, { width: innerWidth, height: innerHeight }).find((tile) => tile.slot === slot && tile.option === option)!;
  move(rig, -5000, -5000);
  move(rig, innerWidth / 2 + x, innerHeight / 2 + y);
  rig.click();
};

test('LayOut_AnyWeaponAndScreen_TilesFitAndDoNotOverlap', () => {
  for (const screen of SCREENS) for (const rack of Object.values(RACKS)) {
    // Arrange
    const scale = scaleFor(screen);
    const [width, height] = [TILE.width * scale, TILE.height * scale];

    // Act
    const tiles = layOut(rack, screen);

    // Assert
    assert.ok(tiles.every(({ x, y }) => Math.abs(x) + width / 2 <= screen.width / 2 && Math.abs(y) + height / 2 <= screen.height / 2), JSON.stringify(screen));
    for (const [i, a] of tiles.entries()) for (const b of tiles.slice(i + 1))
      assert.ok(Math.abs(a.x - b.x) >= width || Math.abs(a.y - b.y) >= height, `${a.option} и ${b.option} на ${screen.width}`);
  }
});

test('NearestTile_CursorAtCenter_ChoosesNothing', () => {
  // Arrange
  const tiles = layOut(RACKS.rifle, SCREENS[0]);

  // Act
  const [center, left] = [[5, 5], [-300, 0]].map((cursor) => nearestTile(tiles, cursor));

  // Assert
  assert.deepEqual([center, left!.option], [null, 'suppressor']);
});

test('Inspect_KeyHeld_StopsLookingAndShooting', async () => {
  // Arrange
  const rig = await start();

  // Act
  rig.key('KeyX');
  rig.click();
  rig.seconds(0.5);

  // Assert
  assert.deepEqual([rig.weapon.bench.open, rig.weapon.lookSpeed(), rig.shots.length], [true, 0, 0]);
});

test('Inspect_Opened_LeftHandLeavesViewAndReturns', async () => {
  // Arrange
  const rig = await start();
  rig.seconds(1);

  // Act
  const seen = [handSeen(rig)];
  rig.key('KeyX');
  rig.seconds(0.6);
  seen.push(handSeen(rig));
  letGo(rig);
  rig.seconds(0.6);
  seen.push(handSeen(rig));

  // Assert
  assert.deepEqual(seen, [true, false, true]);
});

test('Inspect_KeyHeldAndReleased_Closes', async () => {
  // Arrange
  const rig = await start();

  // Act
  rig.key('KeyX');
  rig.seconds(0.5);
  letGo(rig);

  // Assert
  assert.deepEqual([rig.weapon.bench.open, rig.weapon.lookSpeed()], [false, 1]);
});

test('Inspect_KeyTapped_StaysOpenUntilNextTap', async () => {
  // Arrange
  const rig = await start();
  const tap = () => {
    rig.key('KeyX');
    rig.frames(3);
    letGo(rig);
    return rig.weapon.bench.open;
  };

  // Act
  const states = [tap(), tap()];

  // Assert
  assert.deepEqual(states, [true, false]);
});

test('Inspect_Pistol_OpensItsOwnModules', async () => {
  // Arrange
  const rig = await start();
  rig.arm('pistol');

  // Act
  rig.key('KeyX');

  // Assert
  assert.equal(rig.weapon.bench.open, true);
  assert.equal(rig.document.querySelectorAll('#bench .tile').length, Object.values(RACKS.pistol).flatMap(({ options }) => options).length);
});

test('Inspect_AimPressed_ClosesAndAims', async () => {
  // Arrange
  const rig = await start();
  rig.key('KeyX');

  // Act
  rig.press(2);
  rig.seconds(1);

  // Assert
  assert.equal(rig.weapon.bench.open, false);
  assert.ok(rig.weapon.lookSpeed() < 0.9 && rig.weapon.lookSpeed() > 0);
});

test('Choose_ShortMagazineInsteadOfLong_KeepsAllRounds', async () => {
  // Arrange
  const rig = await start();
  rig.weapon.modules.fit('rifle', 'magazine', 'long');
  rig.key('KeyX');

  // Act
  choose(rig, 'magazine', 'short');
  rig.seconds(1);

  // Assert
  assert.deepEqual(rig.weapon.ammo.rifle, { loaded: 20, reserve: 130 });
  assert.deepEqual(rig.soundNames(), ['rifle-magazineIn']);
});

test('Shoot_WithSuppressor_IsQuietAndTellsSo', async () => {
  // Arrange
  const rig = await start();
  rig.key('KeyX');
  choose(rig, 'muzzle', 'suppressor');
  rig.seconds(1);
  rig.key('KeyX');
  rig.seconds(0.5);
  rig.sounds();

  // Act
  rig.click();
  rig.frames(2);

  // Assert
  assert.equal(rig.shots.length, 1);
  assert.equal(rig.shots[0].quiet, true);
  assert.ok(rig.soundNames().some((name) => name.startsWith('rifle-quiet')));
});

test('Reload_LongMagazine_LoadsFortyFive', async () => {
  // Arrange
  const rig = await start();
  rig.key('KeyX');
  choose(rig, 'magazine', 'long');
  rig.seconds(1);
  rig.key('KeyX');

  // Act
  rig.key('KeyR');
  rig.seconds(3.5);

  // Assert
  assert.deepEqual(rig.weapon.ammo.rifle, { loaded: 45, reserve: 105 });
});

test('Shoot_HeavyMagazine_FiresOneRoundOfTenAndTellsServerCaliber', async () => {
  // Arrange
  const rig = await start();
  rig.key('KeyX');
  choose(rig, 'magazine', 'heavy');
  rig.seconds(1);
  rig.key('KeyX');
  rig.seconds(0.5);

  // Act
  rig.press();
  rig.seconds(1.5);
  rig.lift();

  // Assert
  assert.equal(rig.weapon.ammo.rifle.loaded, 9);
  assert.deepEqual(rig.shots.map(({ caliber }) => caliber), ['heavy']);
});
