/** Снимает салон «Классики»: отпечатки сетки, стекла и атласа, а за ними 480 кадров езды в салоне. Кладёт в crates/play/tests/car/cockpit.json. */
import { writeFileSync } from 'node:fs';

import * as THREE from '../../client/node_modules/three/build/three.module.js';
import { createDice, createDigest } from './lib/digest.ts';
import { FakeCanvas } from './lib/fake-canvas.ts';
import { standIn } from './lib/stand-ins.ts';

const nothing = () => {};
const hooks = { car: { inside: true, draw: nothing } };
for (const file of ['car-drive/cockpit-draw.ts', 'car-drive/driver-view.ts']) standIn(file, { '../../../../game.ts': { hooks } });
const { buildCarCockpitGeometry, buildWindshieldGlassGeometry } = await import('../../client/src/engine/page/player/car-cockpit.ts');
const { drawDashboardAtlas } = await import('../../client/src/engine/page/player/car-interior.ts');
const { createCockpitDrawing } = await import('../../client/src/engine/page/player/car-drive/cockpit-draw.ts');
const { createDriverView } = await import('../../client/src/engine/page/player/car-drive/driver-view.ts');
const { createCarState } = await import('../../client/src/engine/page/player/car-drive/state.ts');

const finish = (steps: Generator<unknown, any>) => {
  for (;;) {
    const step = steps.next();
    if (step.done) return step.value;
  }
};
const print = (geometry: any) => ({
  vertices: geometry.attributes.position.count,
  ...Object.fromEntries(Object.entries(geometry.attributes).map(([name, { array }]: [string, any]) => [name, createDigest().numbers(array).hex])),
  index: createDigest().numbers(geometry.index.array).hex,
});

/** Настоящий холст сам переводит число в текст и в признак, а холст для сверки записал бы его числом. */
const createCanvas = () => {
  const canvas = new FakeCanvas(0, 0) as any;
  const context = canvas.getContext('2d');
  const fillText = (text: unknown, x: number, y: number) => context.fillText(String(text), x, y);
  const arc = (...args: unknown[]) => context.arc(...args.slice(0, 5), ...args.slice(5).map(Boolean));
  const own: Record<string | symbol, unknown> = { fillText, arc };
  const spelled = new Proxy(context, { get: (_, name) => own[name] ?? context[name], set: (_, name, value) => ((context[name] = value), true) });
  canvas.getContext = () => spelled;
  return canvas;
};

const RealDate = Date;
Object.assign(globalThis, {
  document: { createElement: createCanvas },
  Date: class extends RealDate {
    getHours() {
      return 16;
    }
    getMinutes() {
      return 25;
    }
  },
});
const atlas = createDigest().numbers(finish(drawDashboardAtlas() as any).data).hex;
globalThis.Date = RealDate;

const dice = createDice(404);
const carState = createCarState() as any;
const player = { x: 0, y: 0, g: 0, yaw: 0 };
const view = createDriverView({ game: { THREE, player } as any, carState });
const value = (start: unknown) => ({ value: start });
const sharedUniforms = { uCam: value(new THREE.Vector3()), uVP: value(new THREE.Matrix4()), uNight: value(0), uTime: value(0), uPour: value(0), uSnow: value(0) };
const inputs = {
  parts: value(Array.from({ length: 10 }, () => new THREE.Matrix4())),
  viewProjection: value(new THREE.Matrix4()),
  atlas: value(null),
  dashLights: value(new THREE.Vector4()),
  mirrorCars: value([0, 1, 2].map(() => new THREE.Vector4())),
  wiper: value(new THREE.Vector4(-1, 1, 0, 0)),
  time: value(0),
  speed: value(0),
} as any;
const car = { carState, mesh: { userData: {} }, turnSignal: 0 } as any;
let clicks: number[] = [];
const cars = Array.from({ length: 8 }, () => ({ x: 0, y: 0, colorSeed: dice.unit(), bus: +(dice.below(4) === 0) }));
const cockpit = { inputs, geometry: null, rainGlassMesh: null, setVisible: nothing } as any;
const game = { THREE, player, sharedUniforms, cars, scene: { add: nothing }, createMaterial: () => new THREE.Material() } as any;
const drawing = createCockpitDrawing({ game, car, view, cockpit, sound: { playBlinkerClick: (isOn: boolean) => clicks.push(+isOn) } as any });

const FIELDS = ['x', 'y', 'g', 'a', 'pitch', 'r', 'slopePitch', 'slopeRoll', 'heave', 'speed', 'rpm', 'steerAngle', 'gear', 'shiftTime', 'forwardAcceleration', 'w'];
const frames: unknown[] = [];
let signal = 0;
for (let frame = 0; frame < 480; frame++) {
  const dt = [1 / 60, 1 / 30, 1 / 120, 0.05][dice.below(4)];
  const wave = (speed: number, size: number, shift = 0) => Math.sin(frame * speed + shift) * size;
  Object.assign(carState, {
    x: 500 + wave(0.02, 60), y: -900 + wave(0.017, 80, 1), g: 2 + wave(0.05, 0.6), a: wave(0.03, 3), pitch: wave(0.11, 0.05), r: wave(0.13, 0.04),
    slopePitch: wave(0.02, 0.06), slopeRoll: wave(0.023, 0.05), heave: wave(0.2, 0.03), speed: wave(0.015, 38), rpm: 900 + 2600 * (1 + wave(0.04, 1)),
    steerAngle: wave(0.06, 0.5), gear: [-1, 1, 2, 3, 4, 5][dice.below(6)], shiftTime: dice.below(5) ? 0 : 0.1, forwardAcceleration: wave(0.09, 9), w: wave(0.07, 1.1),
    isHandbrakeOn: +(dice.below(6) === 0),
  });
  if (frame % 40 === 0) signal = [0, 2, 4][dice.below(3)];
  car.turnSignal = signal;
  const isStorm = frame % 240 < 90;
  sharedUniforms.uPour.value = isStorm ? [0.4, 0.9, 0.01][(frame / 30 | 0) % 3] : 0;
  sharedUniforms.uSnow.value = frame > 400 ? 0.5 : 0;
  sharedUniforms.uNight.value = (frame % 100) / 100;
  sharedUniforms.uTime.value = frame * 0.031;
  cars.forEach((other, i) => Object.assign(other, { x: carState.x + Math.sin(i * 2.4 + frame * 0.01) * (5 + i * 5), y: carState.y + Math.cos(i * 2.4 + frame * 0.01) * (5 + i * 5) }));
  view.syncPlayerToCar();
  const at = new THREE.Vector3(carState.x + 0.3, carState.g + 1.2, -carState.y - 0.2);
  sharedUniforms.uCam.value.copy(at);
  sharedUniforms.uVP.value.makePerspective(-0.1, 0.1, 0.07, -0.07, 0.15, 9000, THREE.WebGPUCoordinateSystem).multiply(new THREE.Matrix4().makeRotationY(0.4 + frame * 0.01));
  clicks = [];
  const given = { car: FIELDS.map((name) => carState[name]), hand: carState.isHandbrakeOn, signal, dt, cars: cars.map(({ x, y, colorSeed, bus }) => [x, y, colorSeed, bus]),
    weather: [sharedUniforms.uPour.value, sharedUniforms.uSnow.value, sharedUniforms.uNight.value, sharedUniforms.uTime.value], camera: at.toArray() };
  drawing.draw(dt, { position: at } as any);
  drawing.updateViewProjection();
  const isShown = frame % 16 === 0 || (frame > 86 && frame < 92);
  frames.push({
    ...given,
    clicks,
    ...(isShown && {
      parts: inputs.parts.value.slice(0, 8).flatMap((matrix: any) => matrix.elements),
      numbers: [...inputs.dashLights.value.toArray(), ...inputs.mirrorCars.value.flatMap((slot: any) => (slot.w ? slot.toArray() : [0, 0, 0, 0])), inputs.time.value, inputs.speed.value],
      rain: cockpit.rainGlassMesh?.visible ? inputs.wiper.value.toArray() : null,
      from_screen: [...inputs.viewProjection.value.elements],
      to_screen: [...sharedUniforms.uVP.value.elements],
    }),
  });
}
const reference = { cabin: print(finish(buildCarCockpitGeometry(THREE as any) as any)), glass: print(buildWindshieldGlassGeometry(THREE as any)), atlas };
writeFileSync(new URL('../crates/play/tests/car/cockpit.json', import.meta.url), `{\n"prints":${JSON.stringify(reference)},\n"frames":[\n${frames.map((frame) => JSON.stringify(frame)).join(',\n')}\n]}\n`);
console.log(reference, 'кадров', frames.length, 'щелчков', frames.flatMap((frame: any) => frame.clicks).length);
