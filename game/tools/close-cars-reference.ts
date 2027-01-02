/**
 * Снимает сетки машин гаража, салонов и сидящих людей, а за ними числа, с которыми старая игра ставит машины вблизи.
 * Отпечатки кладёт в crates/world/tests/close_cars.json.
 */
import { writeFileSync } from 'node:fs';
import { packVehicles } from '../../client/scripts/car-models.ts';

const packed = packVehicles(new URL('../../client/', import.meta.url));
(globalThis as any).__SPB_MODELS__ = packed;

const { vehicles } = await import('../../client/src/engine/shared/driving/vehicles.ts');
const { classicBody, interior, separatePanes } = await import('../../client/src/engine/page/driving/cabin-geometry.ts');
const { crew } = await import('../../client/src/engine/page/driving/cabin.ts');
const { seatedPlayer } = await import('../../client/src/engine/page/driving/seated-player.ts');
const { vehicleRender } = await import('../../client/src/engine/page/driving/vehicle-render.ts');
const { createDigest } = await import('./lib/digest.ts');

const print = ({ position, normal, color, aHub, index }: any) => [
  position.length / 3,
  index.length,
  ...[position, normal, color, aHub, index].map((values) => createDigest().numbers(values).hex),
];
const prints: Record<string, unknown> = {};
for (const profile of vehicles) {
  const body = profile.stock ? classicBody(profile) : vehicleRender.unpack(profile, packed[profile.id]);
  prints[`кузов ${profile.id}`] = print(body);
  const { solid, glass } = separatePanes(body as any);
  prints[`стёкла ${profile.id}`] = [solid.length, glass.length, createDigest().numbers(solid).numbers(glass).hex];
  prints[`салон ${profile.id}`] = print(interior(profile));
}
for (let look = 0; look < 8; look++) {
  prints[`водитель ${look}`] = print(seatedPlayer(look, true));
  prints[`пассажир ${look}`] = print(seatedPlayer(look, false));
}

class Geometry {
  attributes: any = {};
  index: any;
  setAttribute(name: string, attribute: any) {
    this.attributes[name] = attribute;
  }
  setIndex(index: any) {
    this.index = index;
  }
}
class Attribute {
  array: any;
  constructor(array: any) {
    this.array = array;
  }
}
const meshes: any[] = [];
const render = vehicleRender.createRenderer({
  add: (geometry: any, _vertex: string, _fragment: string, uniforms: any) => {
    const mesh = { geometry, uniforms, userData: { on: true, sortRank: 0 } };
    meshes.push(mesh);
    return mesh;
  },
  Geometry,
  Attribute,
  isInSight: () => true,
} as any);

/** включённые сетки: сколько точек и номеров, место в очереди и числа шейдера; порядок по числам */
const shown = () =>
  meshes
    .filter(({ userData }) => userData.on)
    .map(({ geometry, uniforms, userData }) =>
      [
        geometry.attributes.position.array.length / 3,
        geometry.index.array.length,
        userData.sortRank,
        ...['uVehicle', 'uChassis', 'uWheels', 'uLights', 'uSeat'].flatMap((name) => [...uniforms[name].value]),
      ].map((value) => value + 0),
    )
    .sort((a, b) => a[a.findIndex((value, i) => value !== b[i])] - b[a.findIndex((value, i) => value !== b[i])] || 0);

const frames: unknown[] = [];
crew.me = 1;
for (let id = 1; id <= 12; id++) crew.proxies.set(id, {});
crew.proxies.delete(5);
for (let step = 0; step < 240; step++) {
  const time = step / 30;
  crew.eye = { x: step * 0.5, y: 3 };
  const isRiding = step >= 160;
  crew.rows = [
    { id: 1, driver: isRiding ? 3 : 1, seat: isRiding ? 2 : 0, model: 1 },
    { id: 20, driver: 1, seat: 1, model: 1 },
    ...Array.from({ length: 11 }, (_, i) => ({ id: i + 2, driver: i + 2, seat: 0, model: i % 5 })),
    { id: 21, driver: 4, seat: 3, model: 2 },
    { id: 22, driver: 4, seat: 4, model: 2 },
  ];
  crew.project(
    Array.from({ length: 11 }, (_, i) => ({ id: i + 2, x: i * 11 + time * (i - 4), y: Math.sin(time + i) * 9, height: 0.15 + i * 0.01, yaw: i * 0.6 + time * 0.2 })),
  );
  const mode = Math.floor(step / 40) % 4;
  const carState = {
    x: step * 0.5, y: 3, g: 0.2, a: time * 0.3, slopePitch: 0.03, slopeRoll: -0.02, r: 0.01, pitch: 0.015, heave: 0.02,
    steerAngle: 0.3 * Math.sin(time), isBraking: step % 20 > 10 ? 1 : 0, gear: step % 50 > 40 ? -1 : 2,
  };
  const parkedCar = { on: 1, x: 5, y: -4, z: 0.1, yaw: 1.2 };
  const isDriven = mode === 0 || mode === 1 || isRiding;
  const vehicle = { on: isDriven, parkedCar: mode === 2 ? parkedCar : null, carState, turnSignal: [0, 2, 4][step % 3] };
  render(vehicle as any, vehicles[step % 120 < 60 ? 0 : 3], mode === 1, { front: time, rear: time * 1.1 }, time);
  const hidden = [...crew.proxies].filter(([, body]) => body.isBodyHidden).map(([id]) => id);
  frames.push([shown().length, createDigest().numbers(shown().flat()).numbers(hidden).hex]);
}
prints['кадры'] = frames;
writeFileSync(new URL('../crates/world/tests/close_cars.json', import.meta.url), `${JSON.stringify(prints, null, 1)}\n`);
console.log(Object.keys(prints).length, meshes.length);
