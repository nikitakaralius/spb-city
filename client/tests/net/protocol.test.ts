import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';

import { decode, encode } from '../../src/net/protocol.ts';
import type { Patrol, Snapshot } from '../../src/net/protocol.ts';

const examples = JSON.parse(readFileSync(new URL('../golden/net-protocol.json', import.meta.url), 'utf8'));
const hex = (bytes: Uint8Array) => Buffer.from(bytes).toString('hex');
const buffer = (name: string) => Uint8Array.from(Buffer.from(examples[name], 'hex')).buffer;
const near = (actual: number, expected: number) => assert.ok(Math.abs(actual - expected) < 1e-3, `${actual} вместо ${expected}`);

const MOTION = { at: 1234.5, mode: 'car', stance: 'slide', weapon: 'pistol', x: -1520.25, y: 880.5, height: 1.75, yaw: 1.5, pitch: -0.25, vx: 12.5, vy: -3, spin: 0.125 } as const;
const RAY = { x: 1.5, y: -2.5, height: 1.25, target: 9, officer: 2 };
const OFFICER = { number: 5, health: 60, motion: { ...MOTION } };
const SCENE = { daytime: 'white', weather: 'storm', flooded: true, raised: false } as const;
const CITY = { by: 3, scene: SCENE, salute: 1500.5 };
const TAKEN = { column: 1994, row: 1996, by: 3, until: 180000.5 };
const PACK = { weapons: ['scar', 'pistol'], kits: 2, modules: ['suppressor', 'long'] };
const PERSON = { id: 300, name: 'Ёжик 🦔', bot: true, kills: 4 };

test('браузер пишет те же байты, что и сервер', () => {
  assert.equal(hex(encode.hello({ version: 1, name: 'Никита', game: 'battle', ticket: '7f' })), examples.hello);
  assert.equal(hex(encode.move(MOTION)), examples.move);
  assert.equal(hex(encode.ping({ stamp: 1e12 })), examples.ping);
  assert.equal(hex(encode.shoot({ weapon: 'shotgun', caliber: 'own', barrel: 'usual', quiet: false, rays: [RAY] })), examples.shoot);
  assert.equal(hex(encode.harm({ left: 70 })), examples.harm);
  assert.equal(hex(encode.rope({ held: true, x: 12.5, y: -8, height: 21.5 })), examples.rope);
  assert.equal(hex(encode.police({ officers: [OFFICER] })), examples.police);
  assert.equal(hex(encode.reply({ number: 5, ray: RAY })), examples.reply);
  assert.equal(hex(encode.ram({ car: 21, target: 300, officer: 22, x: 4.5, y: -8, spin: 0.25 })), examples.ram);
  assert.equal(hex(encode.take({ column: 1994, row: 1996 })), examples.take);
  assert.equal(hex(encode.wanted({ stars: 3 })), examples.wanted);
  assert.equal(hex(encode.change({ scene: SCENE, salute: true })), examples.change);
});

test('Encode_BattleMessages_MatchServerBytes', () => {
  // Arrange
  const cell = { column: 1994, row: 1996 };
  const messages = {
    ready: { ready: true },
    finish: {},
    board: { number: 4 },
    park: { x: 12.5, y: -8, height: 0.25, yaw: 1.5 },
    heal: { amount: 50 },
    lift: { number: 513, pack: PACK, left: 'mp9' },
    pack: PACK,
  };

  // Act
  const written = Object.entries(messages).map(([name, message]) => [name, hex((encode as Record<string, (message: object) => Uint8Array>)[name](message))]);

  // Assert
  assert.deepEqual(written, Object.keys(messages).map((name) => [name, examples[name]]));
});

test('Decode_BattleMessages_ReturnsWhatServerWrote', () => {
  // Arrange
  const flight = { x: -900, y: 50, height: 320, vx: 45, vy: -2, since: 40000.5, until: 80000.5 };
  const zone = { stage: 1, from: { x: 0, y: 40, radius: 600 }, to: { x: 20, y: 40, radius: 350 }, since: 100000.5, until: 150000.5, harm: 3 };

  // Act
  const [round, placed, bags, healed] = ['round', 'placed', 'bags', 'healed'].map((name) => decode(buffer(name)));

  // Assert
  assert.deepEqual(round, { type: 'round', phase: 'flight', until: 90000.5, place: 'Сенная', camp: { x: 10, y: 40, radius: 30 }, flight, zone, fighters: 20, left: 17, waiting: 2 });
  assert.deepEqual(placed, { type: 'placed', id: 300, place: 1, kills: 6 });
  assert.deepEqual(bags, { type: 'bags', bags: [{ number: 513, pack: PACK, x: 12.5, y: -8, height: 0.25 }] });
  assert.deepEqual(decode(buffer('lifted')), { type: 'lifted', number: 513, by: 300, pack: PACK, left: 'mp9' });
  assert.deepEqual(healed, { type: 'healed', left: 90 });
});

test('браузер читает сообщения сервера', () => {
  assert.deepEqual(decode(buffer('welcome')), { type: 'welcome', id: 2, time: 99.5, tick: 50, back: true, people: [PERSON], city: [CITY], crates: [TAKEN] });
  assert.deepEqual(decode(buffer('taken')), { type: 'taken', ...TAKEN });
  assert.deepEqual(decode(buffer('joined')), { type: 'joined', ...PERSON });
  assert.deepEqual(decode(buffer('left')), { type: 'left', id: 300 });
  assert.deepEqual(decode(buffer('overview')), { type: 'overview', dots: [{ id: 1, mode: 'walk', x: 1, y: -2 }] });
  assert.deepEqual(decode(buffer('pong')), { type: 'pong', stamp: 1, time: 2 });
  assert.deepEqual(decode(buffer('fired')), { type: 'fired', id: 3, weapon: 'rifle', caliber: 'own', quiet: true, rays: [RAY] });
  assert.deepEqual(decode(buffer('struck')), { type: 'struck', by: 3, left: 84 });
  assert.deepEqual(decode(buffer('died')), { type: 'died', id: 9, by: 3, weapon: 'rifle' });
  assert.deepEqual(decode(buffer('replied')), { type: 'replied', id: 3, number: 5, ray: RAY });
  assert.deepEqual(decode(buffer('rammed')), { type: 'rammed', by: 300, car: 21, target: 4, officer: 22, x: 4.5, y: -8, spin: 0.25 });
  assert.deepEqual(decode(buffer('wounded')), { type: 'wounded', by: 3, number: 5, damage: 16 });
  assert.deepEqual(decode(buffer('city')), { type: 'city', ...CITY });
  assert.deepEqual(decode(buffer('refused')), { type: 'refused', reason: 'full' });
});

test('снимок сохраняет движение соседа, углы с точностью упаковки', () => {
  const { type, time, neighbors: [{ id, health, motion }] } = decode(buffer('snapshot')) as Snapshot & { type: string };
  assert.deepEqual([type, time, id, health, motion.mode, motion.weapon], ['snapshot', 2000, 9, 40, 'car', 'pistol']);
  for (const [name, value] of Object.entries(MOTION)) if (typeof value === 'number') near(motion[name as 'x'], value);
});

test('чужая полиция приходит с номерами и здоровьем', () => {
  const { type, id, officers: [{ number, health, motion }] } = decode(buffer('patrol')) as Patrol & { type: string };
  assert.deepEqual([type, id, number, health, motion.mode, motion.x], ['police', 3, 5, 60, 'car', MOTION.x]);
});

test('обрезанное и незнакомое сообщение не разбирается', () => {
  assert.throws(() => decode(buffer('joined').slice(0, -1)), RangeError);
  assert.throws(() => decode(Uint8Array.of(99).buffer), RangeError);
});

test('длинное имя режется по целой букве', () => {
  assert.equal(encode.hello({ version: 1, name: 'ы'.repeat(200), game: 'city', ticket: '' }).length, 1 + 2 + 1 + 254 + 1 + 1);
});

test('Decode_Roped_ReturnsWhatServerWrote', () => {
  // Act
  const message = decode(buffer('roped'));

  // Assert
  assert.deepEqual(message, { type: 'roped', id: 300, rope: { held: true, x: 12.5, y: -8, height: 21.5 } });
});
