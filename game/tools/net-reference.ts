/**
 * Снимает со старой игры отпечатки сети: часы, движение соседей, тело и позы. Кладёт в crates/play/tests/net/reference.json.
 * Из папки game: node --import ../client/scripts/wgsl-hook.ts tools/net-reference.ts
 */
import { writeFileSync } from 'node:fs';
import { deathPose } from '../../client/src/net/body/death.ts';
import { bodyPose } from '../../client/src/net/body/pose.ts';
import { createClock } from '../../client/src/net/clock.ts';
import { walk } from '../../client/src/net/gait.ts';
import { createPeers } from '../../client/src/net/peers.ts';
import { createTrack } from '../../client/src/net/track.ts';
import { createBody } from '../../client/src/net/body/motion.ts';
import { createGame } from '../../client/tests/support/game.ts';
import { createDice, createDigest } from './lib/digest.ts';
import type { PersonSpec } from '../../client/src/engine/page/places/scene-engine/stage.ts';
import type { GuestTarget } from '../../client/src/people/targets.ts';
import type { Body } from '../../client/src/net/body/motion.ts';
import type { Held } from '../../client/src/net/body/arms.ts';
import type { Walking } from '../../client/src/net/gait.ts';
import type { Mode, Motion, ServerMessage, Stance, Weapon } from '../../client/src/net/protocol.ts';
import type { Pose } from '../../client/src/engine/page/people/pose-library.ts';

// Часть модулей старой игры при загрузке смотрит на страницу.
Object.assign(globalThis, { location: new URL('https://example.invalid/') });
const { PosedPerson } = await import('../../client/src/engine/page/people/skeleton.ts');
const { createOfficers } = await import('../../client/src/net/officers.ts');

type Dice = ReturnType<typeof createDice>;
type Digest = ReturnType<typeof createDigest>;

const MODES: Mode[] = ['walk', 'car', 'boat', 'tram', 'fly', 'sub', 'plane', 'glide', 'fall', 'jet'];
const STANCES: Stance[] = ['stand', 'crouch', 'slide', 'ride'];
const WEAPONS: Weapon[] = ['empty', 'rifle', 'pistol', 'shotgun', 'beretta', 'mp9', 'apc9', 'scar', 'aa12', 'mrad', 'barrett', 'ak12', 'akm', 'vityaz', 'pp2000', 'saiga', 'svch'];

const group = (names: string[], take: (name: string, digest: Digest, dice: Dice) => void) =>
  Object.fromEntries(names.map((name, seed) => {
    const digest = createDigest();
    take(name, digest, createDice(seed + 1));
    return [name, digest.hex];
  }));

const putMotion = (digest: Digest, { at, mode, stance, weapon, x, y, height, yaw, pitch, vx, vy, spin }: Motion) =>
  digest.numbers([at, MODES.indexOf(mode), STANCES.indexOf(stance), WEAPONS.indexOf(weapon), x, y, height, yaw, pitch, vx, vy, spin]);

/** Игрок, который едет, идёт или летит, иногда меняет способ и иногда переносится. */
const wanderer = (dice: Dice, modes: Mode[]) => {
  let motion: Motion = { at: 1000, mode: modes[0], stance: 'stand', weapon: 'empty', x: 100, y: -50, height: 3, yaw: 0.5, pitch: 0, vx: 0, vy: 0, spin: 0 };
  return () => {
    const pass = 30 + dice.unit() * 60;
    const seconds = pass / 1000;
    const jumps = dice.below(25) === 0 ? 40 : 1;
    const [vx, vy] = [motion.vx + dice.between(-3, 3), motion.vy + dice.between(-3, 3)];
    motion = {
      at: motion.at + pass,
      mode: modes[dice.below(12) ? modes.indexOf(motion.mode) : dice.below(modes.length)],
      stance: STANCES[dice.below(4)],
      weapon: WEAPONS[dice.below(WEAPONS.length)],
      x: motion.x + vx * seconds * jumps, y: motion.y + vy * seconds * jumps, height: motion.height + dice.between(-0.2, 0.2),
      yaw: dice.between(-3.1, 3.1), pitch: dice.between(-1, 1), vx, vy, spin: dice.between(-2, 2),
    };
    return motion;
  };
};

const TRACKS: Record<string, Mode[]> = { walk: ['walk'], car: ['car'], jet: ['jet'], air: ['glide', 'fall'], all: ['walk', 'car', 'glide'] };
const tracks = group(Object.keys(TRACKS), (name, digest, dice) => {
  const go = wanderer(dice, TRACKS[name]);
  const track = createTrack(name === 'all' ? 220 : undefined);
  let now = 1000;
  track.push(go());
  for (let i = 0; i < 400; i++) {
    if (dice.below(3) === 0) track.push(go());
    if (dice.below(20) === 0) track.nudge({ x: dice.between(-6, 6), y: dice.between(-6, 6), spin: dice.between(-2, 2) });
    const dt = dice.between(0, 0.04);
    now += dt * 1000;
    putMotion(digest, track.show(now, dt));
  }
});

const clocks = group(['clock'], (_, digest, dice) => {
  let local = 5;
  const clock = createClock(() => local);
  clock.start(90000);
  for (let i = 0; i < 60; i++) {
    const stamp = local;
    local += dice.between(5, 200);
    clock.learn({ stamp, time: 90000 + local - dice.between(0, 90) });
    digest.numbers([clock.now(), clock.trip!]);
  }
});

const BODY = ['vx', 'vy', 'pace', 'phase', 'cadence', 'going', 'running', 'turn', 'backing', 'shuffling', 'leanAhead', 'leanAside', 'air', 'dip', 'dipping', 'sinking', 'ready', 'calm', 'hurt', 'health', 'time', 'yaw', 'falls'] as const;
const POSE = ['tilt', 'roll', 'dy', 'torso', 'head', 'leftArm', 'rightArm', 'leftElbow', 'rightElbow', 'leftLeg', 'rightLeg', 'leftKnee', 'rightKnee', 'leftFoot', 'rightFoot', 'pelvisYaw', 'pelvisRoll', 'pelvisShift'] as const;
const GRIP = ['handPoint', 'fingerDirection', 'palmNormal', 'elbowDirection'] as const;

const putPose = (digest: Digest, pose: Pose) => {
  for (const name of POSE) digest.numbers([(pose as Record<string, number | number[] | undefined>)[name] ?? []].flat());
  for (const grip of [pose.leftGrip, pose.rightGrip]) for (const name of GRIP) digest.numbers(((grip as unknown as Record<string, number[]> | undefined)?.[name]) ?? []);
};
const putHeld = (digest: Digest, held: Held | null) => digest.numbers(held ? [...held.at, held.turn, held.lift] : []);
const putBody = (digest: Digest, body: Body) => digest.numbers(BODY.map((name) => Number(body[name])));

/** Человек ходит, бегает, пятится, приседает, прыгает и ловит пули. */
const walks = group(['calm', 'run', 'hop', 'strafe'], (name, digest, dice) => {
  const peer: Walking = { phase: 0, shown: null, health: 100, dead: 0, body: createBody(0.3) };
  let [x, y, height, yaw, vx, vy, sink] = [0, 0, 0, 0.3, 0, 0, 0];
  let stance: Stance = 'stand';
  const fastest = name === 'calm' ? 1.5 : name === 'run' ? 9 : 5;
  for (let i = 0; i < 500; i++) {
    const dt = dice.below(50) ? dice.between(0.004, 0.05) : 0;
    if (dice.below(15) === 0) [vx, vy] = [dice.between(-fastest, fastest), dice.between(-fastest, fastest)];
    if (dice.below(25) === 0) stance = STANCES[dice.below(4)];
    if (name === 'hop' && dice.below(20) === 0) sink = height > 0.5 ? 6 : -4;
    if (height <= 0 && sink > 0) sink = 0;
    yaw += dice.between(-0.2, 0.2);
    [x, y, height] = [x + vx * dt, y + vy * dt, Math.max(0, height - sink * dt)];
    if (dice.below(30) === 0) peer.kick = 1;
    if (dice.below(80) === 0) peer.health = Math.max(0, peer.health - 20);
    const weapon = WEAPONS[dice.below(WEAPONS.length)];
    walk(peer, { at: i, mode: dice.below(30) ? 'walk' : 'fall', stance, weapon, x, y, height, yaw, pitch: 0, vx, vy, spin: 0 }, dt);
    const { phase, dead, pace, prone, sink: down, crouched, sliding, lowered, kick, body } = peer;
    digest.numbers([phase, dead, pace!, prone!, down!, crouched!, sliding!, lowered!, kick!]);
    putBody(digest, body!);
    const { pose, held } = bodyPose(body!, { weapon, pitch: dice.between(-60, 60), kick: kick!, crouched: crouched!, sliding: sliding!, riding: stance === 'ride' });
    putPose(digest, pose);
    putHeld(digest, held);
  }
});

const deaths = group(['death'], (_, digest, dice) => {
  for (let i = 0; i < 200; i++) putPose(digest, deathPose(dice.between(0, 1.5), i, dice.below(2) ? 1 : -1));
});

/** Движение после упаковки в байты. */
const packed = (motion: Motion): Motion => {
  const turn = (value: number) => {
    const back = ((Math.round((value / (2 * Math.PI)) * 65536) & 65535) / 65536) * (2 * Math.PI);
    return back > Math.PI ? back - 2 * Math.PI : back;
  };
  const { x, y, height, yaw, pitch, vx, vy, spin } = motion;
  const [nx, ny, nh, nvx, nvy, ns] = [x, y, height, vx, vy, spin].map(Math.fround);
  return { ...motion, x: nx, y: ny, height: nh, vx: nvx, vy: nvy, spin: ns, yaw: turn(yaw), pitch: turn(pitch) };
};

/** Соседи целиком: от сообщений сервера до кадра. */
const neighbors = group(['peers'], (_, digest, dice) => {
  const peers = createPeers();
  const people = [1, 2, 3, 4].map((id) => ({ id, go: wanderer(dice, id === 3 ? ['car'] : ['walk', 'fall']) }));
  const say = (message: object) => peers.receive(message as ServerMessage);
  say({ type: 'welcome', id: 9, people: [{ id: 1, name: 'Аня' }, { id: 9, name: 'я' }] });
  say({ type: 'joined', id: 2, name: 'Боря', bot: false });
  let now = 1000;
  for (let i = 0; i < 200; i++) {
    if (dice.below(3) === 0) {
      const near = people.filter(({ id }) => id !== 4 || i % 50 < 30);
      say({ type: 'snapshot', time: now, neighbors: near.map(({ id, go }) => ({ id, health: dice.below(20) ? 80 : 0, stars: dice.below(3), motion: packed(go()) })) });
    }
    if (dice.below(15) === 0) peers.recoil(1);
    if (dice.below(15) === 0) peers.nudge(3, { x: 2, y: -3, spin: 0.4 });
    const dt = dice.between(0, 0.05);
    now += dt * 1000;
    for (const peer of peers.step(now, dt)) {
      putMotion(digest, peer);
      digest.text(peer.name);
      digest.numbers([peer.id, peer.health, peer.dead, peer.pace, peer.phase, peer.kick, peer.lowered!]);
    }
    for (const { id, x, y, eyes, yaw, vx, vy, speed } of peers.wanted()) digest.numbers([id, x, y, eyes, yaw, vx, vy, speed]);
  }
});

/** Площадка без рисования в начале координат, повёрнута к зрителю, как в игре. Кости людей настоящие. */
const buildPlace = (place: { build: (stage: object) => unknown }) => {
  const [cos, sin] = [Math.cos(Math.PI), Math.sin(Math.PI)];
  const people: InstanceType<typeof PosedPerson>[] = [];
  const stage = {
    people,
    man(look: PersonSpec) {
      people.push(new PosedPerson({ set() {} }, look));
      return people.at(-1);
    },
    mesh() {},
    panel() {},
    paintTexture() {},
    at: (x: number, y: number) => [x * cos + y * sin, x * sin - y * cos],
    world: (x: number, z: number) => [x * cos + z * sin, x * sin - z * cos],
  };
  place.build(stage);
  return stage;
};

/** Ниже этого фигуры ждут под землёй. */
const DOWN = -10;

const putTargets = (digest: Digest, targets: GuestTarget[]) => {
  for (const { id, x, z, bottom, height, radius } of targets) digest.numbers([id as number, x, z, bottom, height, radius]);
};

/** Полицейские чужой погони: кости стоящих, целящихся и лежащих. */
const officers = group(['officers'], (_, digest, dice) => {
  const game = createGame({ sceneManager: { entries: [] }, still: [] });
  let [now, falls] = [1000, 0];
  const officers = createOfficers(game, { onFall: () => falls++, local: () => now } as Parameters<typeof createOfficers>[1]);
  const cops = [1, 2, 3, 17].map((number) => ({ number, go: wanderer(dice, ['walk']) }));
  for (let i = 0; i < 400; i++) {
    if (i === 0 || dice.below(3) === 0)
      officers.receive({ id: 7, officers: cops.map(({ number, go }) => ({ number, health: i % 90 < 60 || number > 2 ? 80 : 0, motion: packed(go()) })) } as Parameters<typeof officers.receive>[0]);
    if (dice.below(15) === 0) officers.recoil(7, 1);
    const dt = dice.between(0, 0.05);
    now += dt * 1000;
    if (i === 0) {
      officers.step(now, 0);
      game.sceneManager.entries[0].stage = buildPlace(game.sceneManager.entries[0].description as never) as never;
    }
    officers.step(now, dt);
    (game.sceneManager.entries[0].stage as unknown as ReturnType<typeof buildPlace>).people.forEach((man, slot) => {
      if (man.y < DOWN) return;
      digest.numbers([slot]);
      for (const bone of man.boneMatrices) digest.numbers(bone.elements);
    });
    putTargets(digest, officers.targets());
    for (const { number } of cops) digest.numbers((officers.muzzle(7, number) as number[] | null) ?? []);
    digest.numbers([falls]);
  }
});

const path = new URL('../crates/play/tests/net/reference.json', import.meta.url);
writeFileSync(path, `${JSON.stringify({ clocks, tracks, walks, deaths, neighbors, officers }, null, 2)}\n`);
console.log('готово');
