import assert from 'node:assert/strict';
import { test } from 'node:test';

import { createGame } from '../support/game.ts';
import { loadCrates } from '../support/subjects/crates.ts';
import { createKit, instancesOf } from '../support/weapon-kit.ts';
import { createLayer } from '../../src/weapon/crates/layer.ts';
import type { Cell } from '../../src/weapon/crates/grid.ts';

const { armsIn, CITY, createCrates } = await loadCrates();
const { cellsAround, placeCrate } = CITY;
const KINDS = ['aa12', 'ak12', 'akm', 'apc9', 'barrett', 'beretta', 'mp9', 'mrad', 'pp2000', 'rifle', 'saiga', 'scar', 'shotgun', 'svch', 'vityaz'];
const MESHES = Object.fromEntries(KINDS.map((name) => [name, () => Array(9 * 3).fill(0)]));
const CELL = { column: 2001, row: 1999 };

const setUp = (overrides?: object) => {
  const game = createGame(overrides);
  const crates = createCrates(game, MESHES);
  const wait = (from: number, frames = 30) => {
    for (let i = 0; i < frames; i++) crates.step(from + i);
  };
  return { game, crates, wait };
};

test('PlaceCrate_SameCell_IsSameForEveryPlayer', () => {
  // Arrange
  const [first, second] = [createGame(), createGame({ player: { x: 500, y: 40 } })];

  // Act
  const crates = [first, second].map((game) => placeCrate(game, CELL));

  // Assert
  assert.deepEqual(crates[0], crates[1]);
  assert.ok(crates[0].x >= 90 && crates[0].x < 180 && crates[0].y >= -90 && crates[0].y < 0);
});

for (const [name, overrides] of [['NoStreetNearby', { streetAt: () => '' }], ['NoFreeSpot', { freeAt: () => null }], ['SpotInOtherCell', { freeAt: () => [5000, 0] }]] as const)
  test(`PlaceCrate_${name}_LeavesCellEmpty`, () => {
    // Arrange
    const game = createGame(overrides);

    // Act
    const crate = placeCrate(game, CELL);

    // Assert
    assert.equal(crate, null);
  });

test('ArmsIn_ManyCells_HoldEveryWeaponAndSnipersRarely', () => {
  // Arrange
  const cells = cellsAround(0, 0, 10);

  // Act
  const weapons = cells.map(armsIn);

  // Assert
  const share = (name: string) => weapons.filter((found: string) => found === name).length / weapons.length;
  assert.deepEqual([...new Set(weapons)].sort(), KINDS);
  assert.ok(['mrad', 'barrett'].every((name) => share(name) < share('rifle') / 2));
});

test('Step_Frame_SearchesPlaceForOneCellOnly', () => {
  // Arrange
  let searches = 0;
  const { crates } = setUp({ freeAt: (x: number, y: number) => (searches++, [x, y]) });

  // Act
  crates.step(0);

  // Assert
  assert.deepEqual([searches, crates.all().length], [1, 1]);
});

test('Open_Crate_HidesItUntilNewOneAppears', () => {
  // Arrange
  const { crates, wait } = setUp();
  wait(0);
  const crate = crates.nearest();
  const isThere = () => crates.all().includes(crate);

  // Act
  crates.open(crate, 1000);
  const opened = isThere();
  wait(500);
  const early = isThere();
  wait(1500);

  // Assert
  assert.deepEqual([opened, early, isThere()], [false, false, true]);
});

test('Open_CellNotVisited_IsRemembered', () => {
  // Arrange
  const { crates, wait } = setUp();

  // Act
  crates.open(CELL, 10_000);
  wait(0);

  // Assert
  assert.equal(crates.all().some(({ column, row }: Cell) => column === CELL.column && row === CELL.row), false);
});

test('Draw_NewCrate_GrowsAtItsPlace', () => {
  // Arrange
  const { crates, wait } = setUp();
  wait(0);
  const crate = crates.nearest();
  crates.open(crate, 1000);
  wait(1030 + 165 - 29);
  const kit = createKit();

  // Act
  crates.draw(kit);

  // Assert
  const shown = kit.meshes.flatMap(instancesOf);
  const [, [size]] = shown.find(([[x]]) => Math.abs(x - crate.x) < 1e-3)!;
  assert.equal(shown.length, 25);
  assert.ok(size > 0.4 && size < 0.7);
});

test('DrawCrates_SomeOutOfSight_ShowsOnlyVisibleAndReturnsThemLater', () => {
  // Arrange
  const kit = createKit();
  let border = Infinity;
  const { show } = createLayer(() => [1, 0, 0, 0, 1, 0, 1, 1, 1], 4);
  const crates = [5, 15, 25].map((x) => ({ x, y: 0, height: 0, yaw: 0, size: 1 }));
  show({ ...kit, isInSight: (_pass: string, x: number) => x < border }, crates);
  const [mesh] = kit.meshes;
  const shown = () => {
    mesh.userData.cut!('m');
    return instancesOf(mesh).length;
  };

  // Act
  const counts = [Infinity, 20, 0, 30].map((next) => {
    border = next;
    return shown();
  });

  // Assert
  assert.deepEqual(counts, [3, 2, 0, 3]);
});
