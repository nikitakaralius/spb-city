import assert from 'node:assert/strict';
import { test } from 'node:test';

import { loadCrates } from '../support/subjects/crates.ts';
import { startRig } from '../support/weapon-rig.ts';
import type { Rig } from '../support/weapon-rig.ts';
import type { Cell } from '../../src/weapon/crates/grid.ts';

const { armsIn, CITY, START } = await loadCrates();

/** Ставит игрока у ближайшего ящика с этим оружием. */
const standAt = (rig: Rig, weapon: string) => {
  const cell = CITY.cellsAround(rig.game.player.x, rig.game.player.y, 4).find((one: Cell) => armsIn(one) === weapon);
  const crate = CITY.placeCrate(rig.game, cell);
  Object.assign(rig.game.player, { x: crate.x, y: crate.y - 1 });
  rig.frames(30);
  return { column: crate.column, row: crate.row };
};

const start = async (options?: object) => {
  const rig = await startRig({ outfit: START, overrides: { freeAt: (x: number, y: number) => [x, y] }, ...options });
  rig.game.player.yaw = 0;
  return rig;
};
const prompt = ({ find }: Rig) => (find('#loot').hidden ? null : find('#loot span').textContent);
const slots = ({ find }: Rig) => [...find('#arms').querySelectorAll<HTMLElement>('button, .free')].map(({ dataset }) => dataset.weapon ?? null);

test('Start_FreshPlayer_HoldsPistolAndHasFreeSlot', async () => {
  // Arrange
  // Act
  const rig = await start();

  // Assert
  assert.deepEqual([rig.weapon.state.name, slots(rig), prompt(rig)], ['pistol', ['pistol', null], null]);
});

test('Key_SlotIsFree_KeepsWeapon', async () => {
  // Arrange
  const rig = await start();

  // Act
  rig.key('Digit2');
  rig.wheel(100, 1000);

  // Assert
  assert.equal(rig.weapon.state.name, 'pistol');
});

test('NearCrate_KeyNotPressed_OnlyOffersWeapon', async () => {
  // Arrange
  const rig = await start();

  // Act
  standAt(rig, 'rifle');

  // Assert
  assert.deepEqual([prompt(rig), slots(rig)], ['M4A1', ['pistol', null]]);
});

test('KeyE_NearCrateAlone_TakesWeaponInHandsAtOnce', async () => {
  // Arrange
  const rig = await start();
  standAt(rig, 'shotgun');
  rig.sounds();

  // Act
  const event = rig.key('KeyE');
  rig.frames(1);

  // Assert
  assert.deepEqual([rig.weapon.state.name, slots(rig), rig.weapon.ammo.shotgun], ['shotgun', ['pistol', 'shotgun'], { loaded: 7, reserve: 14 }]);
  assert.deepEqual([event.defaultPrevented, prompt(rig), rig.sounds().length > 0], [true, null, true]);
});

test('KeyE_FarFromCrate_IsLeftToEngine', async () => {
  // Arrange
  const rig = await start({ overrides: { freeAt: () => null } });

  // Act
  const event = rig.key('KeyE');

  // Assert
  assert.equal(event.defaultPrevented, false);
});

test('Prompt_NoFreeSlot_NamesBothWeapons', async () => {
  // Arrange
  const rig = await start();
  standAt(rig, 'rifle');
  rig.key('KeyE');

  // Act
  standAt(rig, 'shotgun');

  // Assert
  assert.equal(prompt(rig), 'Дробовик ⇄ M4A1');
});

test('Loot_Touched_TakesWeapon', async () => {
  // Arrange
  const rig = await start();
  standAt(rig, 'rifle');

  // Act
  rig.send(new PointerEvent('pointerdown', { bubbles: true, cancelable: true }), rig.find('#loot'));

  // Assert
  assert.equal(rig.weapon.state.name, 'rifle');
});

for (const [winner, own, name, text] of [['Player', true, 'rifle', null], ['Other', false, 'pistol', 'Тебя опередили']] as const)
  test(`KeyE_ServerGivesCrateTo${winner}_Holds${name}`, async () => {
    // Arrange
    const asked: Cell[] = [];
    const rig = await start({ askCrate: (cell: Cell) => Boolean(asked.push(cell)) });
    const cell = standAt(rig, 'rifle');

    // Act
    rig.key('KeyE');
    rig.key('KeyE');
    const before = rig.weapon.state.name;
    rig.weapon.openCrate(cell, 180_000, own);
    rig.weapon.openCrate(cell, 180_000, own);
    rig.frames(1);

    // Assert
    assert.deepEqual([asked, before], [[cell], 'pistol']);
    assert.deepEqual([rig.weapon.state.name, prompt(rig)], [name, text]);
    if (own) assert.deepEqual(rig.weapon.ammo.rifle, { loaded: 20, reserve: 70 });
  });

test('KeyE_ServerSilent_AsksAgainLater', async () => {
  // Arrange
  let asked = 0;
  const rig = await start({ askCrate: () => Boolean(++asked) });
  standAt(rig, 'rifle');
  rig.key('KeyE');

  // Act
  rig.seconds(1.6);
  rig.key('KeyE');

  // Assert
  assert.equal(asked, 2);
});

for (const [name, change] of [['Car', ({ game }: Rig) => (game.mode = 'car')], ['Dead', ({ document }: Rig) => document.body.classList.add('dead')], ['OpenMap', ({ document }: Rig) => document.body.classList.add('mapon')]] as const)
  test(`KeyE_${name}_TakesNothing`, async () => {
    // Arrange
    const rig = await start();
    standAt(rig, 'rifle');

    // Act
    change(rig);
    rig.frames(1);
    rig.key('KeyE');

    // Assert
    assert.deepEqual([rig.weapon.owned(), prompt(rig), rig.find('#crate').hidden], [['pistol'], null, true]);
  });

test('Mark_FreeSlot_LeadsToCrate', async () => {
  // Arrange
  const rig = await start();

  // Act
  rig.frames(30);

  // Assert
  assert.match(rig.find('#crate').textContent, /^\d+ м$/);
});

for (const [reserve, hidden] of [[29, false], [30, true]] as const)
  test(`Mark_BothSlotsTakenAndReserve${reserve}_HiddenIs${hidden}`, async () => {
    // Arrange
    const rig = await start();
    standAt(rig, 'rifle');
    rig.key('KeyE');

    // Act
    rig.weapon.ammo.rifle.reserve = reserve;
    rig.frames(1);

    // Assert
    assert.equal(rig.find('#crate').hidden, hidden);
  });

test('DrawMap_CratesAround_MarksOnlyThoseOnMap', async () => {
  // Arrange
  const rig = await start();
  rig.frames(30);
  let marks = 0;
  const canvas = { beginPath() {}, rect: () => marks++, fill() {}, stroke() {} };

  // Act
  rig.weapon.drawMap(canvas as unknown as CanvasRenderingContext2D, 1, 60);

  // Assert
  assert.ok(marks > 0 && marks < 25);
});

/** Игрок с автоматом в руках и пистолетом за спиной сменил автомат на дробовик. */
const swapInCity = async () => {
  const rig = await start();
  standAt(rig, 'rifle');
  rig.key('KeyE');
  Object.assign(rig.weapon.ammo.rifle, { loaded: 7, reserve: 11 });
  rig.weapon.modules.fit('rifle', 'magazine', 'long');
  standAt(rig, 'shotgun');
  rig.key('KeyE');
  return rig;
};

test('KeyE_WeaponSwappedInCity_OldOneLiesNearbyAndReturnsWithItsRoundsAndModules', async () => {
  // Arrange
  const rig = await swapInCity();
  rig.seconds(1);
  const [swapped, offered] = [rig.weapon.owned(), prompt(rig)];

  // Act
  rig.key('KeyE');
  rig.frames(1);

  // Assert
  assert.deepEqual([swapped, offered], [['pistol', 'shotgun'], 'M4A1 ⇄ Дробовик']);
  assert.deepEqual([rig.weapon.owned(), rig.weapon.ammo.rifle], [['pistol', 'rifle'], { loaded: 7, reserve: 11 }]);
  assert.equal(rig.weapon.modules.fitted('rifle').magazine, 'long');
  assert.deepEqual(rig.weapon.bags.all().map(({ pack }) => pack.weapons), [['shotgun']]);
});

test('KeyE_PressedTwiceQuickly_DoesNotSwapBack', async () => {
  // Arrange
  const rig = await swapInCity();
  rig.frames(5);

  // Act
  rig.key('KeyE');
  rig.frames(1);

  // Assert
  assert.deepEqual(rig.weapon.owned(), ['pistol', 'shotgun']);
});
