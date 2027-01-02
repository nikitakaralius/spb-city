import test from 'node:test';
import assert from 'node:assert/strict';
import { BufferAttribute, InstancedBufferGeometry } from 'three';
import { createCars } from '../../src/net/cars.ts';
import { createCrew } from '../../src/net/crew.ts';
import { createGarage } from '../../src/engine/page/driving/garage.ts';
import { seatOf } from '../../src/engine/page/driving/cabin.ts';
import { vehicles } from '../../src/engine/shared/driving/vehicles.ts';
import { createCarDrawing } from '../../src/engine/page/traffic/vehicle-render/cars.ts';
import { createWorld } from '../support/world.ts';
import type { Game } from '../../src/engine/page/boot/startup/game-object.ts';
import type { VehicleKit } from '../../src/engine/page/driving/vehicle-render.ts';

type Add = VehicleKit['add'];
type Mesh = { userData: { on?: boolean }; uniforms: Parameters<Add>[3]; options: Parameters<Add>[5] };

test('Bot driver shares a single glass car with its proxy, even without seat packets', (t) => {
  createWorld();
  const game = { mode: 'walk', player: { x: 0, y: 0, g: 0 }, playerCar: { on: false, carState: {} }, still: [] } as unknown as Game;
  const cabin = createCrew(game, () => {});
  cabin.welcome(1);
  t.after(() => cabin.drop());
  cabin.update([]);
  const cars = createCars(game);
  const garage = createGarage({ state: { spin: 0 }, reset() {} }, { chase() {} });
  const meshes: Mesh[] = [];
  const kit: VehicleKit = {
    Geometry: InstancedBufferGeometry, Attribute: BufferAttribute, isInSight: () => true,
    add(_, _vertex, _fragment, uniforms, _defines, options) {
      const mesh = { userData: {}, uniforms, options };
      meshes.push(mesh);
      return mesh as unknown as ReturnType<Add>;
    },
  };
  let proxies = 0;
  const drawProxy = createCarDrawing({
    context: { player: game.player, roll: () => 0 }, frame: { altitudePenaltySq: 0 },
    pushVehicle() { proxies++; }, lamps: { pushLights() {} },
  } as unknown as Parameters<typeof createCarDrawing>[0]);
  const bot = { id: 21, mode: 'car', x: 6, y: 2, height: 1.25, yaw: .1, vx: 0, vy: 5, spin: .2 };
  const frame = (peers: typeof bot[]) => {
    const drivers = cabin.visible(peers).filter(p => p.mode === 'car');
    cabin.frame(drivers, 100);
    cars.show(drivers);
    garage.frame(kit, game.playerCar, false);
    proxies = 0;
    for (const body of game.still) drawProxy(body, false);
    return meshes.filter(m => m.userData.on);
  };

  const near = frame([bot]);
  assert.equal(near.length, 4);
  assert.equal(proxies, 0);
  const [shell, , glass, driver] = near;
  assert.equal(glass.options.transparent, true);
  assert.equal(glass.options.depthWrite, false);
  const { right, up, forward } = seatOf(vehicles[0], 0);
  assert.deepEqual([...driver.uniforms.uSeat.value], [right, up, forward, 1].map(Math.fround));
  const turn = { ...bot, x: -9, y: 8, yaw: Math.PI / 2 };
  assert.equal(frame([turn])[3], driver);
  assert.equal(meshes.length, 4);
  assert.deepEqual(driver.uniforms.uVehicle.value, shell.uniforms.uVehicle.value);
  assert.deepEqual([...driver.uniforms.uVehicle.value], [-9, 1.15, -8, turn.yaw].map(Math.fround));

  assert.equal(frame([{ ...bot, x: 106 }]).length, 0);
  assert.equal(proxies, 1);
  assert.equal(frame([bot])[3], driver);
  assert.equal(frame([{ ...bot, mode: 'walk' }]).length, 0);
  assert.equal(proxies, 0);
  assert.equal(game.still.length, 0);
  const convoy = Array.from({ length: 10 }, (_, n) => ({ ...bot, id: 100 + n, x: 90 - n * 8 }));
  for (let i = 0; i < 8; i++) {
    const next = frame(convoy).filter(m => m.uniforms.uSeat.value[3] > 0);
    // One outfit is cached from the solo driver. Others load nearest-first.
    assert.equal(next.length, Math.min(8, i + 2));
    assert.deepEqual(next.map(m => m.uniforms.uVehicle.value[0]).sort((a, b) => a - b),
      convoy.slice(-next.length).reverse().map(p => p.x));
    assert.equal(next.length + proxies, convoy.length);
  }
  assert.equal(proxies, 2);
  assert.equal(frame([]).length, 0);
  assert.equal(game.still.length, 0);
});
