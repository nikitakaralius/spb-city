import assert from 'node:assert/strict';
import { test } from 'node:test';

import { createGame } from '../support/game.ts';
import { loadCrates } from '../support/subjects/crates.ts';
import { createKit, instancesOf } from '../support/weapon-kit.ts';
import { SEALED } from '../../src/weapon/crates/sealed.ts';
import { WEAPONS } from '../../src/weapon/catalog.ts';
import { NOTHING } from '../../src/weapon/pack.ts';
import type { Pack, Stock } from '../../src/net/protocol.ts';
import type { Cell, PackedCrate } from '../../src/weapon/crates/grid.ts';

const { BARE, BATTLE, CITY, createArsenal, createCrates, MEDKIT, MODULE } = await loadCrates();
const MESHES = Object.fromEntries([...Object.keys(WEAPONS), MEDKIT, MODULE].map((name) => [name, () => Array(9 * 3).fill(0)]));

const RIFLE: Pack = { ...NOTHING, weapons: ['rifle'] };

/** Во всех клетках вокруг начала одинаковые ящики. */
const fillAll = (pack: Pack): Stock[] => BATTLE.cellsAround(0, 0, 50).map((cell: Cell, i: number) => ({ number: i + 1, cell, pack }));

const setUp = (pack = RIFLE) => {
  const game = createGame();
  const crates = createCrates(game, MESHES, { battle: true });
  crates.fill(fillAll(pack));
  const wait = (from: number, frames = 130) => {
    for (let i = 0; i < frames; i++) crates.step(from + i);
  };
  return { game, crates, wait };
};

test('PlaceCrate_BattleCell_IsSameForEveryPlayerInsideFiftyMetres', () => {
  // Arrange
  const cell = { column: 2001, row: 1999 };

  // Act
  const [first, second] = [{ x: 0, y: 0 }, { x: 500, y: 40 }].map((pl) => BATTLE.placeCrate(createGame({ player: pl }), cell));

  // Assert
  assert.deepEqual(first, second);
  assert.ok(first.x >= 50 && first.x < 100 && first.y >= -50 && first.y < 0);
});

test('Step_PlayerWalksFar_KeepsCratesNearby', () => {
  // Arrange
  const { game, crates, wait } = setUp();

  // Act
  for (let i = 0; i < 60; i++) {
    game.player.x += 25;
    wait(i * 100, 15);
  }
  const before = crates.all().length;
  wait(6000);

  // Assert
  assert.ok(before > 90, `${before}`);
  assert.equal(crates.all().length, 121);
});

test('Draw_Gathering_PreparesOneHiddenMeshPerFrame', () => {
  // Arrange
  const { crates } = setUp();
  const kit = createKit();
  const kinds = Object.keys(MESHES).length;

  // Act
  const added = Array.from({ length: kinds + 2 }, () => {
    const before = kit.meshes.length;
    crates.draw(kit, { shown: false });
    return kit.meshes.length - before;
  });

  // Assert
  assert.equal(Math.max(...added.slice(1)), 1);
  assert.equal(added.slice(kinds).reduce((sum, value) => sum + value, 0), 0);
  assert.ok(kit.meshes.every((mesh) => !instancesOf(mesh).length));
});

test('Draw_BattleCrates_FarOnesAreOnlyGlow', () => {
  // Arrange
  const { crates, wait } = setUp();
  wait(0);
  const kit = createKit();

  // Act
  crates.draw(kit);

  // Assert
  const lights = kit.meshes.filter(({ geometry }) => geometry.index).flatMap(instancesOf);
  const models = kit.meshes.filter(({ geometry }) => !geometry.index).flatMap(instancesOf);
  assert.equal(lights.length, 121);
  assert.ok(models.length > 5 && models.length < 25, `${models.length}`);
});

test('Draw_CratesHidden_ShowsNothing', () => {
  // Arrange
  const { crates, wait } = setUp();
  wait(0);
  const kit = createKit();
  crates.draw(kit);

  // Act
  crates.draw(kit, { shown: false });

  // Assert
  assert.equal(kit.meshes.flatMap(instancesOf).length, 0);
});

test('Draw_OnlySomeCratesUseful_OnlyTheyGlow', () => {
  // Arrange
  const { crates, wait } = setUp();
  wait(0);
  const kit = createKit();
  const useful = crates.nearest();

  // Act
  crates.draw(kit, { usefulIn: (crate: PackedCrate) => (crate === useful ? MEDKIT : null) });

  // Assert
  assert.equal(kit.meshes.filter(({ geometry }) => geometry.index).flatMap(instancesOf).length, 1);
});

test('Lift_ThingsOneByOne_CrateShowsWhatIsLeftThenDisappears', () => {
  // Arrange
  const { crates, wait } = setUp({ weapons: ['scar'], kits: 1, modules: ['dot'] });
  wait(0);
  const { number } = crates.nearest();
  const looks = [crates.get(number).weapon];

  // Act
  for (const got of [{ ...NOTHING, weapons: ['scar'] }, { ...NOTHING, kits: 1 }, { ...NOTHING, modules: ['dot'] }]) {
    crates.lift(number, got);
    looks.push(crates.get(number)?.weapon);
  }

  // Assert
  assert.deepEqual(looks, ['scar', MEDKIT, MODULE, undefined]);
  assert.equal(crates.all().some((crate: PackedCrate) => crate.number === number), false);
});

test('Lift_BagNumber_IsNotACrate', () => {
  // Arrange
  const { crates } = setUp();

  // Act
  const known = crates.lift(60_000, RIFLE);

  // Assert
  assert.equal(known, false);
});

test('Reset_BeforeNextBattle_ThereAreNoCrates', () => {
  // Arrange
  const { crates, wait } = setUp();
  wait(0);

  // Act
  crates.reset();
  wait(1000);

  // Assert
  assert.equal(crates.all().length, 0);
});

test('Take_BareHandsRifleCrate_GivesNoPistolRounds', () => {
  // Arrange
  const { slots, ammo, take } = createArsenal(BARE);

  // Act
  const deal = take('rifle', null);

  // Assert
  assert.deepEqual([deal, slots], [{ kind: 'new', name: 'rifle' }, ['rifle', null]]);
  assert.deepEqual([ammo.rifle, ammo.pistol], [{ loaded: 30, reserve: 60 }, { loaded: 0, reserve: 0 }]);
});

test('Take_PistolCarried_AnyCrateAddsPistolRounds', () => {
  // Arrange
  const { ammo, take } = createArsenal(BARE);
  take('pistol', null);

  // Act
  take('rifle', 'pistol');

  // Assert
  assert.deepEqual(ammo.pistol, { loaded: 15, reserve: 60 });
});

test('Take_FromBag_GivesOneSpareMagazine', () => {
  // Arrange
  const { ammo, take } = createArsenal(BARE);
  take('pistol', null);

  // Act
  take('shotgun', 'pistol', { bag: true });

  // Assert
  assert.deepEqual([ammo.shotgun, ammo.pistol], [{ loaded: 7, reserve: 7 }, { loaded: 15, reserve: 30 }]);
});

test('Take_SameWeaponFromBag_AddsItsRounds', () => {
  // Arrange
  const { ammo, take } = createArsenal(BARE);
  take('shotgun', null, { bag: true });

  // Act
  const { kind } = take('shotgun', 'shotgun', { bag: true });

  // Assert
  assert.deepEqual([kind, ammo.shotgun], ['ammo', { loaded: 7, reserve: 21 }]);
});

test('Reset_AfterFight_HandsAreBareAgain', () => {
  // Arrange
  const arsenal = createArsenal(BARE);
  const { ammo, slots } = arsenal;
  arsenal.take('pistol', null);
  arsenal.take('rifle', 'pistol');

  // Act
  arsenal.reset();

  // Assert
  assert.deepEqual([slots, ammo.rifle, ammo.pistol], [[null, null], { loaded: 0, reserve: 0 }, { loaded: 0, reserve: 0 }]);
});

test('PlaceCrate_NoStreetNearby_StandsInOpenYardOnlyInBattle', () => {
  // Arrange
  const game = createGame({ streetAt: () => '' });
  const cell = BATTLE.cellAt(10, 10);

  // Act
  const [city, yard] = [CITY, BATTLE].map((grid) => grid.placeCrate(game, grid.cellAt(10, 10)));

  // Assert
  assert.equal(city, null);
  assert.deepEqual(BATTLE.cellAt(yard.x, yard.y), cell);
});

test('PlaceCrate_SealedYard_StandsOnlyByStreet', () => {
  // Arrange
  const [column, row] = [...SEALED][0].split(':').map(Number);

  // Act
  const [yard, street] = ['', 'Невский проспект'].map((name) => BATTLE.placeCrate(createGame({ streetAt: () => name }), { column, row }));

  // Assert
  assert.equal(yard, null);
  assert.notEqual(street, null);
});
