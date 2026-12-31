import assert from 'node:assert/strict';
import { test } from 'node:test';
import { crew } from '../../src/engine/page/driving/cabin.ts';
import { createGame } from '../support/game.ts';
import { createWorld } from '../support/world.ts';
import { createFootwork } from '../../src/player/footwork.ts';
import { pull, recovery } from '../../src/player/footwork/grapple.ts';

test('Тяга сохраняет поперечную скорость и ограничивает разгон', () => {
  assert.deepEqual(pull([8, 0, 0], [0, 10, 0], 15, 0.1), [8, 4.3, 0]);
  assert.ok(Math.hypot(...pull([25, 20, 5], [0, 10, 0], 25, 0.1)) <= 29.001);
  assert.ok(recovery(6) < recovery(45));
  assert.equal(recovery(100), 5);
  assert.equal(recovery(0, true), 6);
  assert.equal(recovery(25, true), 9);
  assert.equal(recovery(100, true), 12);
});

function setup(battle = false) {
  const { document, clock } = createWorld();
  const game = createGame();
  const feet = createFootwork(game, { battle });
  let shots = 0;
  feet.connectGrapple({ trace: () => {
    shots++;
    return { point: [0, 16, -20], surface: 'stone', distance: 25 };
  } });
  const key = (code: string) => document.body.dispatchEvent(new KeyboardEvent('keydown', { code, bubbles: true }));
  const body = { velocityX: 0, velocityY: 0, sideInput: 1, forwardInput: 1 };
  const step = () => feet.step(1 / 60, body);
  return { key, step, game, body, clock, shots: () => shots };
}

test('Отцепление сохраняет разгон, новый выстрел ждёт перезарядки', () => {
  const { game, body, key, step, shots } = setup();
  key('KeyQ');
  for (let i = 0; i < 5; i++) [body.velocityX, body.velocityY] = step()!;
  assert.ok(game.player.air && game.player.verticalSpeed > 0 && body.velocityX > 0 && body.velocityY > 0);
  key('Space');
  key('KeyQ');
  assert.equal(shots(), 1);
  assert.ok(step()![1] > body.velocityY * 0.98);
  game.player.air = false;
  assert.equal(step(), null);
});

test('В матче крюк доступен после высадки и ждёт полную перезарядку', () => {
  const { key, step, shots, clock } = setup(true);
  for (const screen of ['br-gathering', 'br-plane', 'br-air', 'br-watch']) {
    document.body.className = screen;
    key('KeyQ');
    assert.equal(shots(), 0);
  }
  document.body.className = 'br-fight';
  key('KeyQ');
  assert.ok(step());
  key('Space');
  clock.frame(5999);
  key('KeyQ');
  assert.equal(shots(), 1);
  clock.frame(2);
  key('KeyQ');
  assert.equal(shots(), 2);
});

test('На крыше крюк поднимает игрока и сохраняет скорость после сброса', () => {
  const { game, key, step } = setup();
  game.setMode('roof');
  key('KeyQ');
  const start = step()!;
  assert.ok(game.roofWalker.air && game.roofWalker.isJumping);
  key('KeyQ');
  const next = step()!;
  assert.ok(next[0] >= start[0] * 0.98);
});

test('Зацеп за карниз переводит в режим крыши при разной частоте кадров', () => {
  for (const fps of [30, 60, 120]) {
    const { clock, document } = createWorld();
    const game = createGame();
    const p = game.player;
    const feet = createFootwork(game);
    Object.assign(game.roofWalker, { surfaceHeight: () => 16 });
    Object.assign(game, { roofIn: () => game.setMode('roof') });
    feet.connectGrapple({ trace: (_from, _dir, range) => range === 55
      ? { point: [0, 16, -20], distance: 25, surface: 'stone' }
      : { point: [], distance: range ?? 0, surface: null } });
    document.body.dispatchEvent(new KeyboardEvent('keydown', { code: 'KeyQ', bubbles: true }));
    const body = { velocityX: 0, velocityY: 0, forwardInput: 1, sideInput: 0 };
    for (let i = 0; i < fps * 2 && game.mode === 'walk'; i++) {
      const v = feet.step(1 / fps, body);
      if (!v) break;
      [body.velocityX, body.velocityY] = v;
      p.y = Math.min(19.62, p.y + v[1] / fps);
      p.verticalSpeed -= 18 / fps;
      p.eyeHeight += p.verticalSpeed / fps;
      clock.frame();
    }
    assert.equal(game.mode, 'roof', String(fps));
  }
});

test('Промах не расходует крюк, зацеп работает по всем типам попаданий', () => {
  for (const surface of ['stone', 'metal', 'ground', 'prop', 'water', 'person'] as const) {
    const { document } = createWorld();
    const game = createGame({ say() {} });
    const feet = createFootwork(game);
    let miss = true;
    feet.connectGrapple({ trace: () => ({ point: [0, 0, -15], distance: miss ? 55 : 15, surface: miss ? null : surface }) });
    const fire = () => document.body.dispatchEvent(new KeyboardEvent('keydown', { code: 'KeyQ', bubbles: true }));
    const body = { velocityX: 0, velocityY: 0, sideInput: 0 };
    fire();
    assert.equal(feet.step(1 / 60, body), null);
    miss = false;
    fire();
    assert.ok(feet.step(1 / 60, body)![1] > 0, surface);
  }
});

test('После пролёта под точкой трос сразу отпускает и не тормозит игрока', () => {
  const { game, body, key, step } = setup();
  game.player.air = true;
  game.player.verticalSpeed = 8;
  body.velocityY = 22;
  key('KeyQ');
  for (let i = 1; i <= 5; i++) {
    game.player.y = i * 4;
    [body.velocityX, body.velocityY] = step()!;
  }
  const speed = body.velocityY;
  game.player.y += 0.4;
  game.player.verticalSpeed = -2;
  assert.ok(step()![1] > speed - 0.2);
  assert.equal(game.player.verticalSpeed, -2);
  game.player.air = false;
  assert.equal(step(), null);
});

test('Зацеп за асфальт с места даёт высокий прыжок с разгоном и без обратной тяги', () => {
  for (const fps of [30, 60, 120]) {
    const { document } = createWorld();
    const game = createGame();
    const feet = createFootwork(game);
    feet.connectGrapple({ trace: (_from, _dir, range) => range === 55
      ? { point: [0, 0, -6], distance: 6.24, surface: 'ground' }
      : { point: [], distance: range ?? 0, surface: null } });
    document.body.dispatchEvent(new KeyboardEvent('keydown', { code: 'KeyQ', bubbles: true }));
    const body = { velocityX: 0, velocityY: 0, sideInput: 0 };
    const p = game.player;
    let peak = 0;
    for (let i = 0; i < fps * 2; i++) {
      [body.velocityX, body.velocityY] = feet.step(1 / fps, body)!;
      assert.ok(body.velocityY > 0);
      p.y += body.velocityY / fps;
      p.verticalSpeed -= 18 / fps;
      p.eyeHeight += p.verticalSpeed / fps;
      peak = Math.max(peak, p.eyeHeight - 1.72);
      if (p.eyeHeight <= 1.72) break;
    }
    assert.ok(peak > 2.8 && peak <= 3.1, String(peak));
    assert.ok(p.y > 15 && p.y < 20, String(p.y));
    assert.ok(p.verticalSpeed >= -10.5 && p.verticalSpeed < 0);
  }
});

test('Fire_PassengerInCar_DoesNothing', (context) => {
  // Arrange
  const { key, step, shots } = setup();
  context.after(() => crew.clear());
  Object.assign(crew, { me: 5, rows: [{ id: 5, driver: 3, seat: 1, model: 0 }] });

  // Act
  key('KeyQ');

  // Assert
  assert.equal(shots(), 0);
  assert.equal(step(), null);
});

test('Fire_ThenRelease_TellsAnchorAndItsLoss', () => {
  // Arrange
  createWorld();
  const told: (number[] | null)[] = [];
  createFootwork(createGame()).connectGrapple({ trace: () => ({ point: [0, 16, -20], surface: 'stone', distance: 25 }) }, (anchor) => told.push(anchor));
  const press = (code: string) => document.body.dispatchEvent(new KeyboardEvent('keydown', { code, bubbles: true }));

  // Act
  press('KeyQ');
  press('Space');

  // Assert
  assert.deepEqual(told, [[0, 16, -20], null]);
});

test('Fly_AboveRoofEdge_ContinuesOverRoofKeepingSpeedKeysAndView', () => {
  // Arrange
  const { game, body, key, step, clock } = setup();
  const p = game.player;
  Object.assign(game.roofWalker, { surfaceHeight: () => 12 });
  Object.assign(game, { keys: { KeyW: true }, roofIn() {
    Object.assign(game, { keys: {} });
    p.pitch = -0.05;
    p.verticalSpeed = 0;
    game.setMode('roof');
  } });
  Object.assign(p, { air: true, eyeHeight: 16, verticalSpeed: 3, pitch: 0.4 });
  key('KeyQ');
  [body.velocityX, body.velocityY] = step()!;
  const rising = p.verticalSpeed;

  // Act
  clock.frame();
  const over = step()!;

  // Assert
  assert.equal(game.mode, 'roof');
  assert.ok(game.roofWalker.air && p.verticalSpeed >= rising);
  assert.ok(Math.hypot(...over) >= Math.hypot(body.velocityX, body.velocityY) * 0.98);
  assert.equal(p.pitch, 0.4);
  assert.equal(game.keys.KeyW, true);
});

test('Fly_BelowRoofEdge_StaysOnFoot', () => {
  // Arrange
  const { game, key, step, clock } = setup();
  Object.assign(game.roofWalker, { surfaceHeight: () => 30 });
  Object.assign(game.player, { air: true, eyeHeight: 16 });
  key('KeyQ');
  step();

  // Act
  clock.frame();

  // Assert
  assert.equal(game.mode, 'walk');
});
