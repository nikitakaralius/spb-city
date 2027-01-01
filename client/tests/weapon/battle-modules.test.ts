import assert from 'node:assert/strict';
import { test } from 'node:test';

import { layOut } from '../../src/weapon/bench/layout.ts';
import { WEAPONS } from '../../src/weapon/catalog.ts';
import { BATTLE } from '../../src/weapon/crates/grid.ts';
import { RACKS } from '../../src/weapon/modules/catalog.ts';
import { createStash, FINDS } from '../../src/weapon/modules/stash.ts';
import { NOTHING } from '../../src/weapon/pack.ts';
import { startRig } from '../support/weapon-rig.ts';
import type { WeaponName } from '../../src/weapon/catalog.ts';
import type { FindName } from '../../src/weapon/modules/stash.ts';
import type { Rig } from '../support/weapon-rig.ts';

const NAMES = Object.keys(WEAPONS) as WeaponName[];
const ALL = Object.keys(FINDS) as FindName[];
const packOf = (...weapons: WeaponName[]) => ({ ...NOTHING, weapons });
const BAG = { number: 7, pack: packOf('rifle'), x: 0, y: 1, height: 0 };

const optionsOf = (name: WeaponName) => Object.entries(RACKS[name]).flatMap(([slot, { options }]) => options.map((option) => ({ slot, option: option.name })));

/** В каждом ящике по одному модулю. */
const start = async () => {
  const rig = await startRig({ battle: true, overrides: { freeAt: (x: number, y: number) => [x, y] } });
  const cells = BATTLE.cellsAround(0, 0, 2);
  rig.weapon.fillCrates(ALL.map((find, i) => ({ number: 100 + i, cell: cells[i], pack: { ...NOTHING, modules: [find] } })));
  return { ...rig, places: cells.map((cell) => BATTLE.placeCrate(rig.game, cell)!) };
};

type Stand = Awaited<ReturnType<typeof start>>;

const standAt = (rig: Rig, { x, y }: { x: number; y: number }) => {
  Object.assign(rig.game.player, { x, y: y - 1 });
  rig.frames(130);
};

const openModules = (rig: Stand, count = ALL.length) => {
  for (const crate of rig.places.slice(0, count)) {
    standAt(rig, crate);
    rig.key('KeyE');
  }
};

const giveRifle = (rig: Rig) => {
  const { x, y } = rig.game.player;
  rig.weapon.bags.add({ ...BAG, x, y });
  rig.weapon.bags.lifted(BAG.number, BAG.pack, true);
  rig.seconds(1);
};

const choose = (rig: Rig, slot: string, option: string) => {
  const { x, y } = layOut(RACKS.rifle, { width: innerWidth, height: innerHeight }).find((tile) => tile.slot === slot && tile.option === option)!;
  const move = (right: number, down: number) => {
    const event = new PointerEvent('pointermove', { bubbles: true });
    Object.defineProperties(event, { movementX: { value: right }, movementY: { value: down } });
    rig.send(event);
  };
  move(-5000, -5000);
  move(innerWidth / 2 + x, innerHeight / 2 + y);
  rig.click();
};

test('Has_NothingFound_OnlyStandardModulesAndBareStock', () => {
  // Arrange
  const stash = createStash();

  // Act
  const open = NAMES.flatMap((name) => optionsOf(name).filter(({ slot, option }) => stash.has(name, slot, option)).map(({ slot, option }) => [name, slot, option]));

  // Assert
  assert.ok(open.every(([name, slot, option]) => RACKS[name as WeaponName][slot].options[0].name === option || option === 'bare'));
});

test('Has_OneFind_OpensOneModuleOfWeapon', () => {
  // Arrange
  const opened = (find: FindName, name: WeaponName) => {
    const [before, after] = [createStash(), createStash()];
    after.add(find);
    return optionsOf(name).filter(({ slot, option }) => after.has(name, slot, option) && !before.has(name, slot, option)).length;
  };

  // Act
  const counts = ALL.map((find) => ({ find, most: Math.max(...NAMES.map((name) => opened(find, name))) }));

  // Assert
  assert.deepEqual(counts.filter(({ most }) => most !== 1), []);
});

test('Has_EverythingFound_OpensEveryModuleOfEveryWeapon', () => {
  // Arrange
  const stash = createStash();

  // Act
  ALL.forEach(stash.add);

  // Assert
  assert.deepEqual(NAMES.flatMap((name) => optionsOf(name).filter(({ slot, option }) => !stash.has(name, slot, option))), []);
});

test('KeyE_ModuleCrateWithBareHands_KeepsModuleForLater', async () => {
  // Arrange
  const rig = await start();
  standAt(rig, rig.places[0]);
  const offered = rig.find('#loot span').textContent;

  // Act
  rig.key('KeyE');
  rig.frames(1);

  // Assert
  assert.equal(offered, FINDS[ALL[0]].title);
  assert.deepEqual(rig.weapon.stash.found(), [ALL[0]]);
  assert.equal(rig.find('#loot').hidden, true);
  assert.deepEqual([rig.weapon.state.name, rig.weapon.owned()], [null, []]);
});

test('Bench_ModuleNotFound_IsShownButCannotBeFitted', async () => {
  // Arrange
  const rig = await start();
  giveRifle(rig);
  rig.key('KeyX');
  const missing = rig.document.querySelectorAll('#bench .missing').length;

  // Act
  choose(rig, 'muzzle', 'suppressor');

  // Assert
  assert.ok(missing > 0);
  assert.equal(rig.weapon.modules.fitted('rifle').muzzle, 'hider');
});

test('Bench_ModulesFoundBeforeWeapon_CanBeFitted', async () => {
  // Arrange
  const rig = await start();
  openModules(rig);
  giveRifle(rig);
  const noticed = rig.find('#fit').classList.contains('fresh');

  // Act
  rig.key('KeyX');
  choose(rig, 'muzzle', 'suppressor');
  rig.frames(1);

  // Assert
  assert.equal(rig.weapon.modules.fitted('rifle').muzzle, 'suppressor');
  assert.deepEqual([noticed, rig.find('#fit').classList.contains('fresh')], [true, false]);
});

test('Take_WeaponDroppedAndFoundAgain_KeepsItsModules', async () => {
  // Arrange
  const rig = await start();
  openModules(rig);
  giveRifle(rig);
  rig.weapon.modules.fit('rifle', 'magazine', 'long');

  // Act
  const { x, y } = rig.game.player;
  const lift = (number: number, weapon: WeaponName) => {
    rig.weapon.bags.add({ ...BAG, number, pack: packOf(weapon), x, y });
    rig.weapon.bags.lifted(number, packOf(weapon), true);
  };
  lift(20, 'shotgun');
  rig.weapon.select('rifle');
  lift(21, 'mp9');
  const dropped = !rig.weapon.owned().includes('rifle');
  lift(22, 'rifle');

  // Assert
  assert.ok(dropped);
  assert.equal(rig.weapon.modules.fitted('rifle').magazine, 'long');
});

test('Reset_NewRound_LosesModules', async () => {
  // Arrange
  const rig = await start();
  openModules(rig, 3);

  // Act
  rig.weapon.reset();

  // Assert
  assert.deepEqual(rig.weapon.stash.found(), []);
  assert.equal(rig.weapon.stash.has('rifle', 'muzzle', 'suppressor'), false);
});

test('Find_OnPhone_StandsOnWeaponByItselfButBigMagazine', async () => {
  // Arrange
  const rig = await start();
  const { matchMedia } = globalThis;
  globalThis.matchMedia = ((query: string) => ({ ...matchMedia(query), matches: query.includes('coarse') })) as typeof matchMedia;

  // Act
  openModules(rig);
  giveRifle(rig);
  globalThis.matchMedia = matchMedia;

  // Assert
  const { sight, muzzle, grip, magazine } = rig.weapon.modules.fitted('rifle');
  assert.deepEqual([sight, muzzle, grip, magazine], ['holographic', 'suppressor', 'vertical', 'standard']);
});
