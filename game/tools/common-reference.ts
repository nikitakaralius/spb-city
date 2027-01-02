/** Снимает отпечатки мелких общих расчётов: позы, пружины, экран, миникарта, витрины. Кладёт в crates/shared/tests/common.json. */
import { writeFileSync } from 'node:fs';
import { Matrix4 } from '../../client/node_modules/three/src/math/Matrix4.js';
import { Vector3 } from '../../client/node_modules/three/src/math/Vector3.js';
import { shopWindowPainters, shopWindowsState } from '../../client/src/engine/shared/props/shop-windows.ts';
import { fillSlots, withDefines } from '../../client/src/engine/shared/shader-text.ts';
import { pickAt } from '../../client/src/engine/shared/people/crowd.ts';
import type { Pose } from '../../client/src/engine/page/people/pose-library.ts';
import { aimPose } from '../../client/src/shared/aim-pose.ts';
import { airMode } from '../../client/src/shared/air-mode.ts';
import { markPlace, toCamera, toClip } from '../../client/src/shared/clip.ts';
import { fallShape } from '../../client/src/shared/fall-shape.ts';
import { createFollower } from '../../client/src/shared/follower.ts';
import { headingOf } from '../../client/src/shared/heading.ts';
import { createMapPlace, drawTriangle, fillMark } from '../../client/src/shared/map-place.ts';
import { drawTile } from '../../client/src/shared/map-tile.ts';
import { clamp, mix } from '../../client/src/shared/math.ts';
import { mixPose } from '../../client/src/shared/mix-pose.ts';
import { project } from '../../client/src/shared/project.ts';
import { between, randomSide, spread } from '../../client/src/shared/random.ts';
import { ridePose } from '../../client/src/shared/ride-pose.ts';
import { ENGINE_RUN, RUN } from '../../client/src/shared/run.ts';
import { approach, smooth } from '../../client/src/shared/smoothing.ts';
import { LOWERED, bodyHeight } from '../../client/src/shared/stance.ts';
import { walkPose } from '../../client/src/shared/walk-pose.ts';
import { createRandom } from '../../client/tests/support/world.ts';
import { createDice, createDigest } from './lib/digest.ts';

type Dice = ReturnType<typeof createDice>;
type Digest = ReturnType<typeof createDigest>;

const prints: Record<string, string> = {};
let seed = 200;
const record = (name: string, rounds: number, run: (dice: Dice, digest: Digest, round: number) => void) => {
  const dice = createDice(++seed);
  const digest = createDigest();
  for (let round = 0; round < rounds; round++) run(dice, digest, round);
  prints[name] = digest.hex;
};

const KEYS = ['tilt', 'roll', 'dy', 'torso', 'head', 'leftArm', 'rightArm', 'leftElbow', 'rightElbow', 'leftLeg', 'rightLeg', 'leftKnee', 'rightKnee', 'leftFoot', 'rightFoot', 'pelvisYaw', 'pelvisRoll', 'pelvisShift'] as const;
const digestPose = (digest: Digest, pose: Pose) => {
  for (const key of KEYS) digest.numbers([pose[key] ?? []].flat());
  digest.numbers(pose.free === undefined ? [] : [+!!pose.free]);
  for (const grip of [pose.leftGrip, pose.rightGrip]) {
    if (grip) digest.numbers([...grip.handPoint, ...grip.fingerDirection, ...grip.palmNormal, ...grip.elbowDirection!, +!!grip.root, +!!grip.hip]);
    else digest.numbers([]);
  }
};

record('poses', 2000, (dice, digest) => {
  const gait = { phase: dice.between(-20, 20), pace: dice.between(-0.2, 7) };
  const pitch = dice.between(-80, 80);
  const [walk, aim, ride] = [walkPose(gait), aimPose({ ...gait, pitch, kick: dice.unit() }), ridePose(pitch)];
  const part = dice.unit();
  const lying = { free: 1 as const, tilt: 78, dy: 0.5, torso: [-8, 0, 0] };
  for (const pose of [walk, aim, ride, mixPose<Pose>(walk, aim, part), mixPose<Pose>(walk, ride, part), mixPose<Pose>(mixPose<Pose>(aim, lying, part), { ...lying, tilt: 152 }, part)]) digestPose(digest, pose);
});

const follower = createFollower();
record('motion', 2000, (dice, digest, round) => {
  const dt = dice.between(0, 0.05);
  const fall = { vx: dice.between(-60, 60), vy: dice.between(-60, 60), yaw: dice.between(-9, 9), sink: dice.between(20, 90) };
  const slow = { ...fall, vx: dice.between(-2, 2), vy: dice.between(-2, 2) };
  if (round % 50 < 25) follower.step(3, dt);
  else follower.step(-1, dt);
  const { reach, aside, dive } = fallShape(fall);
  digest.numbers([follower.value, reach, aside, dive, approach(dt, 8), smooth(dt), clamp(fall.vx, -10, 20), ...mix([1, 2, 3], [fall.vx, fall.vy, 0], dt)]);
  digest.numbers([headingOf({ ...slow, mode: 'walk' }), headingOf({ ...slow, mode: 'fall' })]);
  digest.number(pickAt([1, 2, 3, 4, 5], round / 1999));
});

record('view', 2000, (dice, digest) => {
  const turn = new Matrix4().makeRotationAxis(new Vector3(0.6, 0, 0.8), dice.between(-4, 4));
  const at = [dice.between(-50, 50), dice.between(0, 50), dice.between(-50, 50)];
  const camera = {
    matrixWorld: turn.setPosition(at[0], at[1], at[2]),
    projectionMatrix: new Matrix4().makePerspective(-1, 1.2, 0.6, -0.7, 1, 400),
  };
  const point = [dice.between(-90, 90), dice.between(0, 90), dice.between(-90, 90)];
  const clip = toClip(camera, point);
  digest.numbers(toCamera(camera, point)).numbers(clip).numbers(markPlace(clip)).numbers(project(camera, point) ?? []);
  const place = createMapPlace({ x: at[0], y: at[2], yaw: dice.between(-4, 4) }, 1.7, 120);
  digest.numbers(place({ x: point[0], y: point[2] })).numbers(place({ x: at[0], y: at[2] }));
});

record('random', 1, (_, digest) => {
  const system = Math.random;
  Math.random = createRandom(5);
  for (let i = 0; i < 500; i++) digest.numbers([between(-3, 8), randomSide(), spread(2), Math.random()]);
  Math.random = system;
});

/** записывает каждый вызов холста */
const recordingCanvas = (digest: Digest) =>
  new Proxy({}, {
    get: (_, name: string) => (...args: number[]) => {
      digest.text(name).numbers(args);
    },
    set: (_, name: string, value: string | number) => {
      digest.text(name).text(String(value));
      return true;
    },
  }) as CanvasRenderingContext2D;

record('drawings', 40, (dice, digest, round) => {
  const canvas = recordingCanvas(digest);
  shopWindowsState.shopArtSeed = round * 7919 + 13;
  for (const paint of shopWindowPainters) paint(canvas);
  const place = [dice.between(0, 300), dice.between(0, 300)];
  drawTriangle(canvas, place, dice.between(-4, 4));
  fillMark(canvas, '#4aa8ff');
  for (const tile of ['gun', 'kit', 'module', 'bag'] as const) drawTile(canvas, place, tile);
});

const shader = withDefines(fillSlots('a\n#include <light>\nb\n#include <light>\n#include <fog>\nc', { light: 'x = 1;', fog: 'y;' }), { SIZE: 12288, SHARE: 0.1, TINY: 1e-7, NAME: 'vec3(1.0)' });
const constants = [
  ENGINE_RUN, RUN.city.run, RUN.city.dash, RUN.battle.run, RUN.battle.dash,
  LOWERED.stand, LOWERED.crouch, LOWERED.slide, LOWERED.ride, bodyHeight(), bodyHeight(0.62),
];
const seen = [airMode({ mode: 'glide', glider: { isOpen: 0 } as never }), airMode({ mode: 'glide', glider: null }), airMode({ mode: 'walk', glider: { isOpen: 0 } as never })];

writeFileSync(new URL('../crates/shared/tests/common.json', import.meta.url), `${JSON.stringify({ prints, shader, constants, seen }, null, 2)}\n`);
