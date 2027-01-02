/** Снимает отпечатки езды, высот, разметки и знаков. Кладёт в crates/shared/tests/driving.json. */
import { readFileSync, writeFileSync } from 'node:fs';
import { buildBridgeCeiling } from '../../client/src/engine/shared/city/road-fixes.ts';
import { decodeCity } from '../../client/src/engine/shared/city/decode.ts';
import { dynamics } from '../../client/src/engine/shared/driving/drive.ts';
import type { DrivenCar } from '../../client/src/engine/shared/driving/drive.ts';
import { followRoad, roadSurface } from '../../client/src/engine/shared/driving/road-surface.ts';
import { vehicles } from '../../client/src/engine/shared/driving/vehicles.ts';
import { createDice, createDigest } from './lib/digest.ts';

const client = new URL('../../client/', import.meta.url);
const pack = new Uint8Array(Buffer.concat(['data/city.bin', 'data/roads/routes.json'].map((file) => readFileSync(new URL(file, client)))));
const city = decodeCity(pack, true);

const prints: Record<string, string> = {};
type Digest = ReturnType<typeof createDigest>;
const record = (name: string, run: (digest: Digest) => void) => {
  const digest = createDigest();
  run(digest);
  prints[name] = digest.hex;
};
const flag = (value: unknown) => +!!value;

for (const profile of [undefined, ...vehicles]) {
  record(`drive.${profile?.id ?? 'stock'}`, (digest) => {
    const dice = createDice(71);
    for (let trip = 0; trip < 12; trip++) {
      const drive = dynamics.createDrive();
      const car = { a: 0, speed: 0, sideSpeed: 0, w: 0, steerAngle: 0, forwardAcceleration: 0, throttle: 0, gear: 1, rpm: 900, vehicleProfile: profile } as DrivenCar;
      for (let leg = 0; leg < 40; leg++) {
        const axis = [1, 1, 1, 0.5, 0, -1][dice.below(6)];
        const steering = [0, 0, 1, -1, 0.4, -0.7][dice.below(6)];
        const handbrake = dice.below(7) === 0;
        const clutch = dice.below(7) === 0;
        const shift = dice.below(4) === 0;
        const grip = [1, 1, 0.78, 0.58][dice.below(4)];
        const slope = [0, 0, 0.1, -0.15][dice.below(4)];
        const frames = 5 + dice.below(120);
        for (let frame = 0; frame < frames; frame++) {
          const pedals = dynamics.pedals(car, axis, { KeyS: axis <= 0 && shift, ShiftLeft: shift }, leg % 5 !== 0);
          drive.step(car, [1 / 60, 0.004, 0.03, 0.011][dice.below(4)], { ...pedals, throttle: pedals.throttle * (profile?.power ?? 1), steering, handbrake, clutch, grip, slope });
          digest.numbers([car.a, car.speed, car.sideSpeed, car.w, car.steerAngle, car.rpm, car.gear, car.shiftTime, car.throttle, car.isBraking, car.isHandbrakeOn, car.forwardAcceleration, car.sideAcceleration!]);
          const { slipRear, slipFront, spin, angle, pitch, roll, kick } = drive.state;
          digest.numbers([slipRear, slipFront, spin, angle, pitch, roll, kick]);
        }
        for (const event of drive.state.events.splice(0)) digest.numbers([flag(event.kind === 'up'), event.from, event.to, event.rpm, event.throttle]);
      }
    }
  });
}

const raised = { startBank: [-20, 0], endBank: [20, 0], bridgeLength: 40, leafStart: 15, leafEnd: 25 };
const palace = city.roads.filter((road) => road.nameIndex === city.names.indexOf('Дворцовый мост') + 1).toSorted((a, b) => b.points.length - a.points.length)[0];
raised.startBank = [palace.points[0], palace.points[1]];
raised.endBank = [palace.points.at(-2)!, palace.points.at(-1)!];
raised.bridgeLength = Math.hypot(raised.endBank[0] - raised.startBank[0], raised.endBank[1] - raised.startBank[1]);
raised.leafStart = raised.bridgeLength * 0.4;
raised.leafEnd = raised.bridgeLength * 0.6;
const isWater = (x: number, y: number) => (Math.floor(x) + Math.floor(y)) % 3 === 0;
const ground = roadSurface(city, buildBridgeCeiling(city.roads)!);
const lifted = city.roads.filter((road) => road.isBridge || road.z);

record('surface', (digest) => {
  const dice = createDice(5);
  for (let i = 0; i < 300000; i++) {
    const road = i % 20 ? lifted[dice.below(lifted.length)] : palace;
    const at = dice.below(road.points.length / 2);
    const x = road.points[2 * at] + dice.between(-12, 12);
    const y = road.points[2 * at + 1] + dice.between(-12, 12);
    const level = (road.z?.[at] ?? 0) + dice.between(-0.6, 0.9);
    digest.number(ground(x, y, level, isWater, i % 2 ? raised : null) ?? -1000);
  }
});

record('follow', (digest) => {
  const dice = createDice(6);
  for (let i = 0; i < 40000; i++) {
    const road = lifted[dice.below(lifted.length)];
    const at = dice.below(road.points.length / 2);
    const car = { x: road.points[2 * at] + dice.between(-3, 3), y: road.points[2 * at + 1] + dice.between(-3, 3), a: dice.between(-4, 4), g: (road.z?.[at] ?? 0) + dice.between(0, 0.3), slopePitch: 9, slopeRoll: 9 };
    followRoad(car, vehicles[i % vehicles.length], (x, y, level) => ground(x, y, level, isWater));
    digest.numbers([car.g, car.slopePitch, car.slopeRoll]);
  }
});

writeFileSync(new URL('../crates/shared/tests/driving.json', import.meta.url), `${JSON.stringify(prints, null, 1)}\n`);
