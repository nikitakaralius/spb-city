import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import type { Game } from '../../src/engine/page/boot/startup/game-object.ts';
import type { CarGame, PlayerCar } from '../../src/engine/page/player/car-drive.ts';
import type { Sky } from '../../src/engine/page/render/time-of-day.ts';
import type { TramList } from '../../src/engine/page/traffic/cars.ts';
import type { StandingCar, TrafficCar } from '../../src/engine/page/traffic/cars/car-record.ts';
import type { FacadeLayer } from '../../src/engine/worker/facades/layer.ts';

/** машина игрока, у которой тест сам решает, есть ли место */
type TestCar = Omit<PlayerCar, 'hit'> & { hit: (...place: number[]) => boolean };
type CarPlacementParts = Parameters<typeof createCarPlacement>[0];

const { startCar } = await import('../../src/car/index.ts');
const { decodeCity } = await import('../../src/engine/shared/city/decode.ts');
const { roadNet } = await import('../../src/engine/shared/driving/roads.ts');
const { vehicles } = await import('../../src/engine/shared/driving/vehicles.ts');
const { dynamics } = await import('../../src/engine/shared/driving/drive.ts');
const { createCarState } = await import('../../src/engine/page/player/car-drive/state.ts');
const { createCarPlacement } = await import('../../src/engine/page/player/car-drive/car-placement.ts');
const { createSpawnSpotFinder } = await import('../../src/engine/page/player/car-drive/spawn-spot.ts');
const { createCarDelivery, isBesideCar } = await import('../../src/engine/page/player/car-drive/delivery.ts');
const { selectVehicle, hull } = await import('../../src/engine/page/driving/garage.ts');
const { createCarTraffic, nodeKey } = await import('../../src/engine/page/traffic/cars.ts');
const { buildTrafficSignals } = await import('../../src/engine/shared/traffic/signals.ts');
const { voLayer } = await import('../../src/engine/worker/facades/layer.ts');
const read = (file: string) => readFileSync(new URL('../../' + file, import.meta.url));
const city = decodeCity(new Uint8Array(Buffer.concat([read('data/city.bin'), read('data/roads/routes.json')])), false);
const garage = () => ({ playerCar: { carState: createCarState(), on: true, hit: () => false, changeVehicle() {} } });

test('Each vehicle uses its own hull and refuses a switch without enough room', () => {
  const game = garage();
  for (const profile of vehicles) {
    assert.ok(selectVehicle(game as unknown as Game, profile));
    assert.deepEqual(hull, profile.hull);
  }
  game.playerCar.hit = () => true;
  assert.equal(selectVehicle(game as unknown as Game, vehicles[0]), false);
  assert.deepEqual(hull, vehicles.at(-1)!.hull);
});

test('Controls roll, steer and stop through the car hook without selecting reverse while stopping', (t) => {
  globalThis.addEventListener = () => {};
  t.after(() => { delete (globalThis as Partial<typeof globalThis>).addEventListener; });
  for (const profile of vehicles) {
    for (const gas of [0, 1]) {
      const game = garage();
      selectVehicle(game as unknown as Game, profile);
      const car = game.playerCar.carState;
      car.speed = 80 / 3.6;
      const driver = startCar({ game: game as unknown as Game } as Parameters<typeof startCar>[0]);
      const step = (axis: number, steering: number, handbrake = false) => driver.drive(car, 1 / 60, {
        ...dynamics.pedals(car, axis, {}, true), cap: 50, grip: 1, steering, handbrake, slope: 0,
      });
      for (let i = 0; i < 60; i++) step(gas, 1);
      assert(Math.abs(car.a + Math.atan2(car.sideSpeed, car.speed)) > .3);
      assert.equal(car.vehicleProfile, profile);
      step(0, 0, true);
      assert.equal(car.isHandbrakeOn, 1);
      for (let i = 0; i < 300; i++) step(-1, 0);
      assert.equal(car.speed, 0);
      assert(car.gear > 0);
      step(0, 0);
      for (let i = 0; i < 60; i++) step(-1, 0);
      assert(car.speed < 0);
    }
  }
});

test('Street faces, returns and centre extensions resolve against the actual upstream building table', () => {
  const buildings = city.buildings;
  const outer = (id: number) => {
    const ring = [], start = buildings.firstRing[id];
    for (let j = buildings.ring[start]; j < buildings.ring[start + 1]; j++) ring.push(buildings.pointX[j], buildings.pointY[j]);
    return ring;
  };
  const registry = JSON.parse(read('data/facades/credits.json') as unknown as string);
  assert.equal(new Set([...registry.models, ...registry.center].map((r) => r.osm)).size, 672);
  assert.equal(registry.corners.length, 211);
  for (const { host } of JSON.parse(read('src/engine/worker/facades/island.json') as unknown as string))
    assert((voLayer as FacadeLayer).owner(buildings, host, outer(host)), String(host));
  for (const { host, edges } of registry.corners)
    for (const edge of edges) assert((voLayer as FacadeLayer).owner(buildings, host, outer(host), edge));
  for (const { host } of JSON.parse(read('src/engine/worker/facades/center.json') as unknown as string))
    assert((voLayer as FacadeLayer).owner(buildings, host.id, outer(host.id), host.edge));
});

test('Local traffic spawns and drives in permitted directions on real island streets', () => {
  assert.equal(city.roads.filter((r) => r.rules).length, 27035);
  const pl = { x: -1775, y: 80, g: 0, eyeHeight: 2, yaw: 0 };
  const near = city.roads.filter((r) => r.roadClass < 5 && r.points.some((x: number, i: number) => i % 2 === 0 && Math.hypot(x - pl.x, r.points[i + 1] - pl.y) < 1500));
  const nodeIx = new Map(), cars: TrafficCar[] = [];
  for (const road of near) for (let k = 0; k < road.points.length; k += 2) {
    const id = nodeKey(road.points[k], road.points[k + 1]);
    if (!nodeIx.has(id)) nodeIx.set(id, []);
    nodeIx.get(id).push([road, k / 2]);
  }
  let elapsed = 0;
  const traffic = createCarTraffic({
    city, trafficSignals: buildTrafficSignals(city), nodeIx, cars, people: [], still: [], player: pl,
    trams: () => [] as unknown as TramList, tramPassengers: () => null, playerCar: () => ({ ...pl, a: 0, speed: 11, sideSpeed: 0 }),
    getConditions: () => ({ night: 0, win: 0 }) as Sky, time: () => elapsed, walk: () => false,
    shut: () => false, densityFactor: () => .65, roads: () => near, kind: () => 0,
  });
  for (let i = 0; i < 160; i++) {
    elapsed += .025;
    traffic.step(.025);
    for (const car of cars) {
      assert(Number.isFinite(car.x + car.y + car.speed));
      if (car.arc?.r) assert(roadNet.permits(car.arc.r, car.arc.direction));
    }
  }
  assert(cars.length > 0);
});

test('Curb delivery, parked model changes and boarding respect road direction, elevation and player position', () => {
  const car = { carState: createCarState(), on: false } as unknown as TestCar;
  const road = { points: [0, -50, 0, 50], z: [5, 5], roadClass: 1, w: 12, isOneWay: true, laneCount: 3,
    rules: { direction: -1, forward: 0, backward: 3, psvBackward: 1 } };
  const game = { playerCar: car, player: { x: 8, y: 0, g: 5.15 }, still: [], roadsNear: () => [road], ground: () => 5.15 } as unknown as CarGame;
  const findSpawnSpot = createSpawnSpotFinder({ game, canPlaceCar: () => true });
  const placement = createCarPlacement({
    game, car, driving: {} as CarPlacementParts['driving'], findSpawnSpot, view: { syncPlayerToCar() {} } as unknown as CarPlacementParts['view'],
    cockpit: { setVisible() {} } as unknown as CarPlacementParts['cockpit'], sound: { update() {} } as unknown as CarPlacementParts['sound'],
  } as unknown as CarPlacementParts);
  const deliver = createCarDelivery({
    getParkedCar: () => car.parkedCar, isReady: () => true, onDelivered() {},
    parkNear: ({ x, y }) => placement.parkNear(x, y, 0, game.player.g),
  });
  deliver(.5, { mode: 'walk', x: game.player.x, y: game.player.y });
  const parked = car.parkedCar!;
  assert.equal(parked.x, -4.8);
  assert.equal(Math.abs(parked.yaw), Math.PI);
  assert.equal(findSpawnSpot(8, 0, 0, 5.15)![0], 0); // Active lane skips the bus lane.
  assert.equal(isBesideCar(parked, game.player), false);
  let probe;
  car.hit = (...args) => { probe = args; return true; };
  const next = vehicles.find((v) => v.hull[0] !== hull[0])!;
  assert.equal(selectVehicle(game as unknown as Game, next), false);
  assert.deepEqual(probe, [parked.x, parked.y, parked.yaw, 5.15]);
  car.hit = () => false;
  assert.equal(selectVehicle(game as unknown as Game, next), true);
  assert.equal(game.player.x, 8);
  assert.equal(car.parkedCar, parked);
  assert.equal(car.on, false);
  game.player.x = parked.x + 1.6;
  assert(isBesideCar(parked, game.player));
  car.carState.isHandbrakeOn = car.carState.throttle = car.carState.isBraking = 1;
  placement.board();
  assert.equal(game.still.length, 0);
  assert.equal(car.parkedCar, null);
  assert.equal(car.carState.vehicleProfile, next);
  assert.deepEqual([car.carState.x, car.carState.g, car.carState.isHandbrakeOn, car.carState.throttle, car.carState.isBraking], [-4.8, 5.15, 0, 0, 0]);
  placement.leave();
  assert.deepEqual(game.still, [car.parkedCar]);
  assert.equal((car.parkedCar as unknown as StandingCar).x, parked.x);
});
