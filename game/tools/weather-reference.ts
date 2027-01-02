/** Снимает отпечатки неба, волн и погоды: node --import ./client/scripts/wgsl-hook.ts game/tools/weather-reference.ts */
import { execFileSync } from 'node:child_process';
import { writeFileSync } from 'node:fs';
import * as THREE from '../../client/node_modules/three/build/three.module.js';
import { sharedUniforms, startSharedUniforms } from '../../client/src/engine/page/render/shared-uniforms.ts';
import { timeOfDayPresets } from '../../client/src/engine/page/render/time-of-day.ts';
import { createWeather } from '../../client/src/engine/page/weather/system.ts';
import { skyUnderWeather } from '../../client/src/engine/page/weather/system/weather-sky.ts';
import { getWakeHeight, setWakeBoats } from '../../client/src/engine/page/water/wake.ts';
import { addBigWave, buildSeaMap, flowAt, iceCoverAt, sea, seaOpenness, sinHash, waveHeight, waveShader } from '../../client/src/engine/page/water/waves.ts';
import { createRandom } from '../../client/tests/support/world.ts';
import { createDice, createDigest } from './lib/digest.ts';
import { createRecorder, dump } from './lib/frames.ts';

const KINDS = ['clear', 'cloud', 'rain', 'storm', 'snow', 'aurora'];
const TIMES = ['dawn', 'day', 'dusk', 'autumn', 'white', 'night', 'winter', 'frost'];
const COLORS = ['uSunC', 'uZen', 'uHor', 'uHr2', 'uGlow', 'uAmbT', 'uAmbB'];
const SKY = ['azimuthDegrees', 'elevationDegrees', 'sun', 'zenith', 'horizon', 'antiSunHorizon', 'glow', 'top', 'bottom', 'night', 'lit', 'exp', 'key', 'cloud', 'win', 'wet', 'highlightTint', 'shadowTint', 'saturation'];

const prints: Record<string, string> = {};
const presets = timeOfDayPresets as any;

const sky = createDigest();
for (const time of TIMES) {
  for (const kind of KINDS) {
    for (const isDrying of [false, true]) {
      const result = skyUnderWeather(presets[time], kind as never, isDrying) as any;
      dump(`${time} ${kind} ${isDrying}`, SKY.flatMap((field) => result[field]));
      sky.numbers(SKY.flatMap((field) => result[field]));
    }
  }
}
prints.sky = sky.hex;

const wake = createDigest();
const wakeDice = createDice(2);
for (let round = 0; round < 3000; round++) {
  setWakeBoats(Array.from({ length: 3 }, () => ({ x: wakeDice.between(-60, 60), y: wakeDice.between(-60, 60), heading: wakeDice.between(-9, 9), speed: wakeDice.between(0, 14) })));
  wake.number(getWakeHeight(wakeDice.between(-60, 60), wakeDice.between(-60, 60)));
}
prints.wake = wake.hex;

prints.waveShader = createDigest().text(waveShader).hex;

const waves = createDigest();
const dice = createDice(3);
const readWaves = (rounds: number, reach: number) => {
  for (let round = 0; round < rounds; round++) {
    const [x, y] = [dice.between(-reach, reach), dice.between(-reach, reach)];
    if (round % 40 === 0) addBigWave(x + 30, y - 20, dice.between(0.2, 3));
    if (round % 10 === 0) sea.time += dice.between(0, 2);
    waves.numbers([waveHeight(x, y), waveHeight(x, y, round), iceCoverAt(x, y), seaOpenness(x, y), sinHash(x, y), ...flowAt(x, y, [0, 0])]);
  }
};
readWaves(200, 400);
const [maskWidth, maskHeight] = [1300, 1340];
const mask = Uint8Array.from({ length: maskWidth * maskHeight }, (_, at) => {
  const [column, row] = [at % maskWidth, Math.floor(at / maskWidth)];
  return Math.hypot(column - 300, row - 500) < 260 || Math.abs(row - 700 - column * 0.2) < 9 ? 255 : (column * row) % 7 ? 0 : 60;
});
const rivers = Array.from({ length: 12 }, () => {
  let [x, y] = [dice.between(-15500, 17000), dice.between(-16500, 16500)];
  return { points: Array.from({ length: 20 }, () => [(x += dice.between(-700, 700)), (y += dice.between(-700, 700))]).flat() };
});
rivers.push({ points: [0, 0, 0, 0, 10, 10] });
waves.numbers(buildSeaMap(mask, maskWidth, maskHeight, rivers));
sea.floodAmount = 0.7;
sea.waveStrength = 1.3;
readWaves(3000, 17500);
prints.waves = waves.hex;

let now = 3;
let random = createRandom(7);
Object.defineProperty(globalThis, 'performance', { value: { now: () => now * 1000 }, configurable: true });
// номера объектов three в счёт не идут: в Rust их нет
const fromThree = () => new Error().stack!.includes('generateUUID');
Math.random = () => (fromThree() ? 0 : random());
Object.assign(globalThis, { innerWidth: 1600, innerHeight: 900 });

type Step = { frames: number; kind?: string; time?: string; quality?: number; clouds?: number; lens?: number; car?: boolean; lite?: boolean; eye?: number; fast?: boolean; bakes?: number };

/** Погода целиком: значения шейдеров, проходы и сетки каждого кадра. */
const play = (name: string, seed: number, steps: Step[]) => {
  startSharedUniforms();
  now = 3;
  random = createRandom(seed);
  const moves = createDice(seed);
  const digest = createDigest();
  const shared = sharedUniforms as any;
  const scene = new THREE.Scene();
  const player = { x: 100, y: 200, yaw: 0, pitch: 0, g: 1, eyeHeight: 1.7 };
  const settings = { clouds: 0, lens: 1 };
  let [quality, bakes, isLite, eyeHeight] = [2, 0, false, 10];
  const frames: string[] = [];
  const recorder = createRecorder(shared, (material) => (material.id * 3 < frames.length));
  const thunder: number[] = [];
  const weather = createWeather({
    three: THREE, createMaterial: recorder.createMaterial, sharedUniforms: shared, renderer: {}, pass: recorder.pass, fullscreenVertex: '',
    graphicsSettings: settings, qualityLevel: () => quality, citySound: { thunder: (distance: number) => thunder.push(distance) }, scene,
    waterLevel: () => -2.2, player, lite: () => isLite, getBakesLeft: () => bakes,
  } as any);
  let time = 'day';
  let goal: any;
  let fastUntil = -1;
  const aim = () => (goal = weather.goal(presets[time]));
  weather.redo = aim;
  aim();
  for (const step of steps) {
    if (step.kind) weather.set(step.kind as never);
    time = step.time ?? time;
    if (step.fast) {
      fastUntil = now + 0.4;
      weather.hot(9);
    }
    ({ quality = quality, clouds: settings.clouds = settings.clouds, lens: settings.lens = settings.lens, car: weather.car = weather.car } = step);
    ({ lite: isLite = isLite, eye: eyeHeight = eyeHeight, bakes = bakes } = step);
    aim();
    for (let i = 0; i < step.frames; i++) {
      const dt = moves.between(0.004, 0.05);
      now += dt;
      weather.fast = now < fastUntil ? 1 : 0;
      player.x += moves.between(-3, 9);
      player.y += moves.between(-9, 3);
      player.yaw = moves.between(-3, 3);
      player.pitch = moves.between(-1, 1);
      player.eyeHeight = i % 90 < 60 ? 1.7 : 80;
      COLORS.forEach((uniform, at) => shared[uniform].value.fromArray(goal[['sun', 'zenith', 'horizon', 'antiSunHorizon', 'glow', 'top', 'bottom'][at]]));
      shared.uSun.value.set(0.3 + 0.0002 * i, goal.elevationDegrees / 90, -0.4);
      shared.uNight.value = goal.night;
      shared.uWinter.value = goal.win;
      weather.step(dt, new THREE.Vector3(player.x, eyeHeight, -player.y));
      weather.lit!();
      weather.show!(i % 2 === 0);
      const frame = createDigest();
      recorder.frame(frame, `${frames.length}`);
      for (const child of scene.children as THREE.Mesh[]) {
        recorder.note(frame, 'child', [+child.visible, child.renderOrder, child.geometry.drawRange.start, child.geometry.drawRange.count]);
      }
      recorder.note(frame, 'weather', [weather.pour, weather.flash, goal.wet, thunder.length, ...thunder]);
      thunder.length = 0;
      frames.push(frame.hex);
      digest.text(frame.hex);
    }
  }
  const shapes = createDigest();
  for (const child of scene.children as THREE.Mesh[]) {
    for (const attribute of Object.values(child.geometry.attributes)) shapes.numbers(attribute.array);
    shapes.numbers(child.geometry.index?.array ?? []);
  }
  for (const { vertexShader, fragmentShader } of recorder.materials) shapes.text(vertexShader || 'screen').text(fragmentShader);
  prints[`${name}Shapes`] = shapes.hex;
  prints[name] = digest.hex;
  prints[`${name}Frames`] = `${frames.length}`;
};

const plays: Record<string, () => void> = {
  full: () => play('full', 11, [
  { frames: 5 }, { frames: 60, kind: 'cloud' }, { frames: 200, kind: 'storm', clouds: 1 }, { frames: 300 }, { frames: 120, eye: 1300 },
  { frames: 60, eye: 1700, quality: 3 }, { frames: 60, eye: 20, kind: 'clear', time: 'night' }, { frames: 40, fast: true, kind: 'aurora', time: 'winter' },
  { frames: 90, kind: 'snow', quality: 1 }, { frames: 90, kind: 'rain', time: 'dusk', car: true }, { frames: 60, quality: 0, car: false, clouds: 0, eye: 1500 },
  { frames: 60, lens: 0, quality: 2, eye: 30 }, { frames: 3000, kind: 'clear' },
  ]),
  lite: () => play('lite', 12, [
  { frames: 3, lite: true }, { frames: 80, kind: 'cloud' }, { frames: 120, kind: 'storm', time: 'white', quality: 0 }, { frames: 60, bakes: 3 },
  { frames: 60, bakes: 0 }, { frames: 40, fast: true, kind: 'snow', time: 'frost' }, { frames: 60, kind: 'aurora', time: 'winter' }, { frames: 200, kind: 'clear', time: 'dawn' },
  { frames: 50, lite: false },
  ]),
};

// погода копит ветер в самом модуле, поэтому каждый показ идёт в своём процессе
const only = process.argv[2];
if (only) {
  plays[only]();
  const names = Object.keys(prints).filter((name) => name.startsWith(only));
  writeFileSync(1, JSON.stringify(Object.fromEntries(names.map((name) => [name, prints[name]]))));
  process.exit();
}
for (const name of Object.keys(plays)) {
  const args = ['--import', './client/scripts/wgsl-hook.ts', import.meta.filename, name];
  Object.assign(prints, JSON.parse(execFileSync(process.execPath, args, { cwd: new URL('../..', import.meta.url), encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] })));
}
writeFileSync(new URL('../crates/render/tests/weather.json', import.meta.url), `${JSON.stringify({ prints }, null, 2)}\n`);
console.log(prints);
