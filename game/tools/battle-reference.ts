/**
 * Снимает со старой игры отпечатки боя и истребителя: сетки, парапланы, звук, сбор, полёт со стрельбой.
 * Кладёт в crates/play/tests/battle/reference.json.
 * Из папки game: node --import ../client/scripts/wgsl-hook.ts tools/battle-reference.ts
 */
import { writeFileSync } from 'node:fs';
import { PerspectiveCamera } from '../../client/node_modules/three/build/three.module.js';
import { createCanopyLayer } from '../../client/src/battle/air/canopy-layer.ts';
import { createCanopyShape } from '../../client/src/battle/air/canopy-model.ts';
import { createGliders } from '../../client/src/battle/air/gliders.ts';
import { sway } from '../../client/src/battle/air/index.ts';
import { hearPlane, hearWind } from '../../client/src/battle/air/loudness.ts';
import { createPlaneLayer } from '../../client/src/battle/air/plane-layer.ts';
import { createPlaneShape } from '../../client/src/battle/air/plane-model.ts';
import { createScooterMesh } from '../../client/src/battle/scooters/model.ts';
import { campPlace, wayBack } from '../../client/src/battle/story/rules.ts';
import { createWall } from '../../client/src/battle/zone/wall.ts';
import { startJet } from '../../client/src/jet/index.ts';
import { jetLayer, jetShape } from '../../client/src/jet/model.ts';
import { createBallistics } from '../../client/src/world/ballistics.ts';
import { createGame } from '../../client/tests/support/game.ts';
import { createWorld } from '../../client/tests/support/world.ts';
import { createDice, createDigest } from './lib/digest.ts';

type Dice = ReturnType<typeof createDice>;
type Digest = ReturnType<typeof createDigest>;

const group = (names: string[], take: (name: string, digest: Digest, dice: Dice) => void) =>
  Object.fromEntries(names.map((name, seed) => {
    const digest = createDigest();
    take(name, digest, createDice(seed + 1));
    return [name, digest.hex];
  }));

class Attribute {
  array: ArrayLike<number>;
  constructor(array: ArrayLike<number>) {
    this.array = array;
  }
}
class Geometry {
  attributes: Record<string, Attribute> = {};
  index: number[] = [];
  instanceCount = 0;
  setAttribute(name: string, attribute: Attribute) {
    this.attributes[name] = attribute;
  }
  setIndex(index: number[]) {
    this.index = index;
  }
}
interface Drawn {
  geometry: Geometry;
  header: string;
  userData: object;
}

/** Ловит сетки, которые старая игра отдаёт движку. */
const createKit = () => {
  const drawn: Drawn[] = [];
  const add = (geometry: Geometry, _: string, fragment: string) => {
    const header = fragment.split('\n').filter((line) => line.startsWith('#define')).join('\n');
    const mesh = { geometry, header, userData: {} };
    drawn.push(mesh);
    return mesh;
  };
  return { drawn, kit: { Geometry, Attribute, InstancedAttribute: Attribute, add } as never };
};

const SHAPES: Record<string, () => ReturnType<typeof createPlaneShape>> = { plane: createPlaneShape, canopy: createCanopyShape, jet: jetShape };
const shapes = group(Object.keys(SHAPES), (name, digest) => {
  const { position, normal, look, index } = SHAPES[name]();
  for (const values of [position, normal, look, index]) digest.numbers(values);
});

const meshes = group(['scooter', 'wall', 'flame'], (name, digest) => {
  if (name === 'scooter') return void digest.numbers(createScooterMesh());
  const { drawn, kit } = createKit();
  if (name === 'wall') createWall()(kit, { x: 0, y: 0, radius: 1 });
  else jetLayer()(kit, [{ x: 0, y: 0, height: 0, yaw: 0, pitch: 0, bank: 0, boost: true }]);
  const { geometry } = drawn.at(-1)!;
  digest.numbers(geometry.attributes.position.array);
  if (name === 'wall') digest.numbers(geometry.index);
});

const { drawn, kit } = createKit();
createCanopyLayer()(kit, [{ id: 1, x: 0, y: 0, shoulders: 0, heading: 0, bank: 0, open: 1, flying: true }], false);
createPlaneLayer()(kit, { x: 0, y: 0, height: 0, yaw: 0, bank: 0, pitch: 0 });
const headers = drawn.map(({ header }) => header);

const MODES = ['glide', 'fall', 'plane', 'walk'] as const;
const gliders = group(['gliders'], (_, digest, dice) => {
  const sky = createGliders();
  const flyers = [1, 2, 3, 4].map((id) => ({ id, mode: 'plane' as string, x: id * 10, y: 0, height: 300, yaw: 0, vx: 0, vy: 0, spin: 0, dead: 0, canopy: undefined as number | undefined }));
  for (let i = 0; i < 600; i++) {
    const dt = dice.between(0, 0.06);
    for (const flyer of flyers) {
      if (dice.below(40) === 0) flyer.mode = MODES[dice.below(4)];
      if (dice.below(200) === 0) flyer.dead = flyer.dead ? 0 : 1;
      if (dice.below(20) === 0) [flyer.vx, flyer.vy, flyer.spin] = [dice.between(-20, 20), dice.between(-20, 20), dice.between(-2, 2)];
      flyer.canopy = flyer.id === 4 ? dice.unit() : undefined;
      flyer.yaw = dice.between(-3, 3);
      flyer.x += flyer.vx * dt;
      flyer.y += flyer.vy * dt;
      flyer.height -= dt;
    }
    for (const { id, x, y, shoulders, heading, bank, open, flying } of sky.step(flyers, dt)) digest.numbers([id, x, y, shoulders, heading, bank, open, Number(flying)]);
  }
});

const heard = group(['plane', 'wind', 'sway'], (name, digest, dice) => {
  for (let i = 0; i < 300; i++) {
    const [x, y, height, yaw] = [dice.between(-900, 900), dice.between(-900, 900), dice.between(0, 400), dice.between(-3, 3)];
    if (name === 'plane') {
      const { level, tone, pan } = hearPlane({ x, y, height }, { x: 5, y: 7, height: 40, yaw });
      digest.numbers([level, tone, pan]);
    } else if (name === 'wind') {
      const { level, tone, flap } = hearWind({ speed: dice.between(0, 30), sink: dice.between(0, 60), canopy: dice.between(-0.2, 1.2) });
      digest.numbers([level, tone, flap!]);
    } else {
      const place = sway({ x, y, height, yaw }, dice.between(0, 1e6));
      digest.numbers([place.height, place.bank, place.pitch]);
    }
  }
});

const camps = group(['camps'], (_, digest, dice) => {
  for (let id = 1; id < 300; id++) {
    const camp = { x: dice.between(-500, 500), y: dice.between(-500, 500), radius: dice.between(10, 40) };
    const [wall, width] = [dice.between(-20, 20), dice.between(1, 12)];
    const { x, y } = campPlace(camp, id, (spot) => Math.abs(spot.x - camp.x - wall) < width);
    const { meters, turn } = wayBack({ x, y, yaw: dice.between(-3, 3) }, { ...camp, x: camp.x + 90 });
    digest.numbers([x, y, meters, turn]);
  }
});

const flights = ['sky', 'city'].map((name, seed) => {
  const dice = createDice(seed + 1);
  const { document, clock } = createWorld();
  document.body.className = 'play';
  const isCity = name === 'city';
  const roof = (x: number, y: number) => (isCity && Math.sin(x * 0.02) * Math.cos(y * 0.03) > 0.7 ? 60 : -1);
  const notes: (string | number)[][] = [];
  const note = (kind: string) => (...values: unknown[]) => void notes.push([kind, ...(values as (string | number)[])]);
  const param = () => ({ value: 0, setTargetAtTime: (value: number) => note('tune')(value) });
  const node = () => ({ gain: param(), frequency: param(), Q: param(), pan: param(), connect() {}, disconnect() {}, start() {}, stop() {} });
  const audioContext = { currentTime: 0, sampleRate: 8000, createGain: node, createBiquadFilter: node, createOscillator: node, createBufferSource: node, createStereoPanner: node, createBuffer: () => ({ getChannelData: () => new Float32Array(24000) }) };
  const game = createGame({
    say: note('say'),
    roofWalker: { H: roof, surfaceHeight: roof },
    glideFrom: ({ x, y, height, yaw, speed }: Record<string, number>) => {
      note('eject')(x, y, height, yaw, speed);
      game.mode = 'glide';
    },
    particles: { emit: note('emit') },
    citySound: { audioContext, out: {} },
    isInsideBuilding: () => false,
  });
  const peers = [
    { id: 3, mode: 'jet', health: 100, x: 40, y: 300, height: 150, yaw: 1, pitch: 0.1, vx: 90, vy: 60, spin: 0.3 },
    { id: 4, mode: 'walk', health: 100, x: 3, y: 260, height: 0, yaw: 0, pitch: 0, vx: 0, vy: 0, spin: 0 },
    { id: 5, mode: 'car', health: 0, x: 0, y: 200, height: 0, yaw: 0, pitch: 0, vx: 0, vy: 0, spin: 0 },
  ];
  const people = { trace: () => null, panic: (at: number[]) => note('panic')(...at), nearby: () => [], tough: new Map() };
  const gun = { sound: { play: (_: string, weapon: string, ...rest: number[]) => note('sound')(weapon, ...rest) }, world: createBallistics(game as never, people as never), people };
  const net = {
    around: () => peers,
    peers: { place: () => peers[0] },
    blast: (rays: { x: number; y: number; height: number; target: number }[], quiet: boolean) => {
      for (const { x, y, height, target } of rays) note('ray')(Math.fround(x), Math.fround(y), Math.fround(height), target);
      note('quiet')(Number(quiet));
    },
  };
  const health = { hurt: (damage: number) => note('hurt')(damage) };
  const jet = startJet(game as never, gun as never, health as never, () => net as never);
  const press = (code: string) => document.body.dispatchEvent(new KeyboardEvent('keydown', { code, bubbles: true }));
  const camera = new PerspectiveCamera();
  const digest = createDigest();
  const cameras: number[][] = [];
  const flush = () => {
    for (const [kind, ...values] of notes.splice(0)) {
      digest.text(String(kind));
      for (const value of values) typeof value === 'string' ? digest.text(value) : digest.number(value + 0);
    }
  };
  let [throttle, turn, boost] = [0, 0, false];
  const player = game.player;
  for (let i = 0; i < 1500; i++) {
    if (i % 500 === 0 || dice.below(400) === 0) press('KeyZ');
    if (dice.below(150) === 0) press('KeyI');
    if (dice.below(40) === 0) [throttle, turn, boost] = [dice.below(3) - 1, dice.between(-1.2, 1.2), dice.below(3) === 0];
    if (dice.below(30) === 0) player.pitch = dice.between(-0.25, isCity ? 0.1 : 0.2);
    game.keys.Space = dice.below(4) !== 0;
    if (dice.below(60) === 0) jet.receive({ type: 'fired', id: 3, weapon: 'empty', caliber: 'own', quiet: dice.below(2) === 0, rays: [{ x: Math.fround(player.x + 5), y: Math.fround(player.y + 9), height: 4, target: 0, officer: 0 }] } as never);
    const ms = dice.between(8, 30);
    clock.frame(ms);
    const flew = jet.fly(ms / 1000, throttle, turn, boost);
    if (game.mode === 'glide') game.mode = 'walk';
    if (!flew) player.eyeHeight = 1.72;
    flush();
    digest.numbers([player.x, player.y, player.eyeHeight, player.yaw, player.pitch, Number(Boolean(player.jet)), Number(flew)]);
    const panel = document.querySelector<HTMLElement>('body > div:last-of-type')!;
    digest.text(flew && player.jet ? panel.querySelector('b')!.textContent! : '');
    if (i % 100 === 0) {
      camera.position.set(0, 0, 0);
      camera.rotation.set(0, 0, 0);
      jet.camera(camera);
      camera.updateMatrix();
      cameras.push([...camera.matrix.elements]);
    }
  }
  return [name, { digest: digest.hex, cameras }];
});

const path = new URL('../crates/play/tests/battle/reference.json', import.meta.url);
writeFileSync(path, `${JSON.stringify({ shapes, meshes, headers, gliders, heard, camps, flights: Object.fromEntries(flights) })}\n`);
process.stdout.write('готово\n');
