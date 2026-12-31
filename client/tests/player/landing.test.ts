import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createHooks } from '../../src/engine-hooks.ts';
import { createFootwork } from '../../src/player/footwork.ts';
import { createGame } from '../support/game.ts';
import { createWorld } from '../support/world.ts';
import type { GameParts } from '../../src/game.ts';

function setup(battle = false) {
  createWorld();
  const game = createGame();
  const footwork = createFootwork(game, { battle });
  const hits: number[] = [];
  const health = { land: (speed: number) => hits.push(speed) };
  const hooks = createHooks({ prepare() {}, start: () => ({ footwork, health }) as unknown as GameParts });
  hooks.start(game);
  game.player.air = true;
  return { game, footwork, hits, land: hooks.player.land };
}

test('Подкат гасит падение и сохраняет горизонтальную скорость', () => {
  const { game, footwork, hits, land } = setup();
  footwork.press();
  assert.ok(land(30, 12, 16));
  game.player.air = false;
  assert.equal(footwork.stance, 'slide');
  assert.deepEqual(footwork.step(1 / 60, { velocityX: 0, velocityY: 0, sideInput: 0 }), [12, 16]);
  assert.deepEqual(hits, []);
  land(25, 12, 16);
  assert.deepEqual(hits, [25]);
});

test('На крыше отвесное падение переходит в подкат по взгляду', () => {
  const { game, footwork, hits, land } = setup();
  game.setMode('roof');
  game.roofWalker.air = true;
  footwork.press();
  game.roofWalker.air = false;
  assert.ok(land(24, 0, 0));
  assert.ok(footwork.roofCarry(1 / 60, 0, 0)![1] > 10);
  assert.deepEqual(hits, []);
});

test('Без подката, при раннем нажатии и вне активного боя урон сохраняется', () => {
  for (const mode of ['none', 'early', 'battle']) {
    const { footwork, hits, land } = setup(mode === 'battle');
    if (mode !== 'none') footwork.press();
    if (mode === 'early') footwork.step(0.8, { velocityX: 10, velocityY: 0, sideInput: 0, air: true });
    assert.equal(land(30, 10, 0), false);
    assert.deepEqual(hits, [30]);
  }
});

test('В активном матче от падения спасает только своевременный подкат', () => {
  const { footwork, hits, land } = setup(true);
  document.body.classList.add('br-fight');
  footwork.press();
  assert.equal(land(25, 18, 0), true);
  assert.equal(land(25, 18, 0), false);
  assert.deepEqual(hits, [25]);
});

test('Land_CrouchPressedInSlowHop_Crouches', () => {
  // Arrange
  const { footwork, land } = setup();
  footwork.press();

  // Act
  const slid = land(5, 1, 0);

  // Assert
  assert.equal(slid, false);
  assert.equal(footwork.stance, 'crouch');
});
