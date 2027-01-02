/**
 * Поездки старой игры по настоящему городу: те же нажатия в Rust должны дать тот же путь.
 * node --import ./client/scripts/wgsl-hook.ts game/tools/rides-reference.ts
 */
import { readFileSync, writeFileSync } from 'node:fs';
import { stripTypeScriptTypes } from 'node:module';

import * as THREE from '../../client/node_modules/three/build/three.module.js';

import { startWorker } from '../../client/scripts/worker-in-node.ts';
import { CITY_MIN_X, CITY_MIN_Y, TILE_COLUMNS, TILE_ROWS, TILE_SIZE, tileIndexAt } from '../../client/src/engine/shared/city/grid.ts';
import { packedMetroData } from '../../client/src/engine/page/traffic/metro.ts';
import { decodeCity } from '../../client/src/engine/shared/city/decode.ts';
import { vectorLength } from '../../client/src/engine/shared/math/vector-length.ts';
import { clamp } from '../../client/src/engine/shared/math/scalar.ts';
import { createDice } from './lib/digest.ts';
import { standIn } from './lib/stand-ins.ts';

const client = new URL('../../client/', import.meta.url);
const read = (file: string) => readFileSync(new URL(file, client));
const raw = () => new Uint8Array(Buffer.concat([read('data/city.bin'), read('data/roads/routes.json')]));
const city = decodeCity(raw(), false);

const nothing = () => {};
const clock = { now: 1000 };
Object.assign(globalThis, { addEventListener: nothing });
performance.now = () => clock.now;

const player = { x: 0, y: 0, yaw: 0, pitch: 0, g: 0.15, eyeHeight: 1.87, cameraHeight: 1.87 };
const detailTiles = new Map<number, any>();
const tiles = new Map<number, any>();
const tileStreamingState = { city };
const hooks: Record<string, any> = {};
const race = { race: { enabled: false }, gridJump: Symbol('grid') };

standIn('city/ground-height.ts', {
  '../boot/page-context.ts': { queryElement: nothing },
  '../tiles/tile-streaming.ts': { tileStreamingState },
  '../player/placement.ts': { placePlayer: nothing, placementState: {}, player, setPlayerMode: nothing },
  '../ui/hud.ts': { showToast: nothing },
  '../render/street-lights.ts': { streetLightsState: {}, towerLightSpots: [] },
  '../places/river-festival.ts': { launchShip: nothing, riverFestivalState: {} },
});
standIn('player/collision.ts', {
  '../../../game.ts': { hooks },
  '../people/tram-passengers.ts': { TRAM_DOOR_Z: [-3.3, 1.9] },
  '../tiles/tile-streaming.ts': { detailTiles, tileStreamingState },
  '../traffic/street-traffic.ts': { streetTrafficState: { trams: [] } },
  './placement.ts': { player },
  '../water/flood.ts': { floodState: { waterLevel: -2.2 } },
  './tram-mode.ts': { boardTram: nothing, salonPosition: [0, 0] },
});
standIn('driving/garage.ts', { './vehicle-render.ts': { vehicleRender: {} } });
standIn('player/car-drive.ts', {
  '../race/mode.ts': race,
  '../../../game.ts': { hooks },
  './car-drive/cockpit-build.ts': { createCockpit: () => ({ prepare: () => true, buildTime: () => 0, setVisible: nothing }) },
  './car-drive/cockpit-draw.ts': { createCockpitDrawing: () => ({ draw: nothing, updateViewProjection: nothing }) },
  './car-drive/car-sound.ts': { createCarSound: () => ({ update: nothing, honk: nothing, step: nothing, playBumpThud: (strength: number) => events.push(['rail', strength]), playBlinkerClick: nothing }) },
});
standIn('car-drive/car-placement.ts', { '../../race/mode.ts': race });
for (const file of ['step-car', 'gather-collision', 'street-obstacles', 'body-contact', 'suspension', 'driver-view'])
  standIn(`car-drive/${file}.ts`, { '../../../../game.ts': { hooks } });
const events: unknown[] = [];

const { tilesAlongRoad } = await import('../../client/src/engine/page/boot/startup/road-tiles.ts');
const ground = await import('../../client/src/engine/page/city/ground-height.ts');
const collision = await import('../../client/src/engine/page/player/collision.ts');
const { createPlayerCar } = await import('../../client/src/engine/page/player/car-drive.ts');
const garage = await import('../../client/src/engine/page/driving/garage.ts');
const { vehicles } = await import('../../client/src/engine/shared/driving/vehicles.ts');
const { startCar } = await import('../../client/src/car/index.ts');
const { startCrash } = await import('../../client/src/car/crash.ts');
const { unpackTrees } = await import('../../client/src/engine/page/city/spatial-queries.ts');
const propFootprints = JSON.parse(readFileSync(new URL('../crates/play/src/car/obstacles/footprints.json', import.meta.url), 'utf8'));

/** функции улицы живут в модуле, который тянет за собой всю страницу: берём их текстом */
const streetSource = readFileSync(new URL('src/engine/page/traffic/street-traffic.ts', client), 'utf8');
const between = (from: string, to: string) =>
  stripTypeScriptTypes(streetSource.slice(streetSource.indexOf(from), streetSource.indexOf(to)).replaceAll('export ', ''));
const street = new Function(
  'vectorLength', 'clamp', 'tileStreamingState', 'streetTrafficState', 'roadsNear', 'player',
  `let tramRailsByCell; ${between('export const isOnTramRails', 'let crossingsByCell')}
   ${between('let crossingsByCell', '/** машина игрока, как её рисуют')}
   ${between('const isNearSegment', '/** вызывает кортеж рядом')}
   return { isOnTramRails, updateRoadsNear, roadDirectionAt };`,
)(vectorLength, clamp, tileStreamingState, {}, ground.roadsNear, player);

for (const road of city.roads)
  for (const tile of tilesAlongRoad(road.points))
    for (const [index, isHere] of [[ground.roadsByTile, true], [ground.elevatedRoadsByTile, road.isBridge || road.z]] as const) {
      if (!isHere) continue;
      if (!index.has(tile)) index.set(tile, []);
      index.get(tile)!.push(road);
    }

const worker = await startWorker(client);
worker.send({ ...JSON.parse(read('tests/engine/requests/city.json').toString()), raw: raw().buffer, sub: packedMetroData });
await worker.settle((answers) => answers.length > 0);

const openTile = async (tileIndex: number) => {
  if (tiles.has(tileIndex)) return;
  for (const kind of [0, 1]) {
    worker.send({ tileIndex, kind });
    const [payload] = (await worker.settle((answers) => answers.length > 0)) as any[];
    if (kind) {
      const { originX, originY, park, inst, solidCells } = payload;
      detailTiles.set(tileIndex, { origin: [originX, originY], park, inst, solidCells });
      continue;
    }
    if (payload.fences.length) collision.yardSegmentsByTile.set(tileIndex, payload.fences);
    const { originX, originY, lamps, parapets, waterStairs } = payload;
    tiles.set(tileIndex, { originX, originY, lamps, parapets, waterStairs, ...unpackTrees(payload.trees) });
  }
};

const areTilesReady = (x: number, y: number, farRadius: number, nearRadius: number) => {
  const reach = Math.ceil(farRadius / TILE_SIZE);
  const [column, row] = [Math.floor((x - CITY_MIN_X) / TILE_SIZE), Math.floor((y - CITY_MIN_Y) / TILE_SIZE)];
  for (let r = Math.max(0, row - reach); r <= Math.min(TILE_ROWS - 1, row + reach); r++)
    for (let c = Math.max(0, column - reach); c <= Math.min(TILE_COLUMNS - 1, column + reach); c++) {
      const [dx, dy] = [CITY_MIN_X + (c + 0.5) * TILE_SIZE - x, CITY_MIN_Y + (r + 0.5) * TILE_SIZE - y];
      const tile = r * TILE_COLUMNS + c;
      if (vectorLength(dx, dy) < farRadius && !tiles.has(tile)) return false;
      if (Math.max(Math.abs(dx), Math.abs(dy)) < nearRadius && !detailTiles.has(tile)) return false;
    }
  return true;
};

/** в footprints.json лежит готовый прямоугольник: отдаём игре сетку с ровно такими краями */
const boxGeometry = ([x, z, halfWidth, halfLength]: number[]) => ({
  attributes: { position: { array: [x - halfWidth, 1, z - halfLength, x + halfWidth, 1, z - halfLength, x + halfWidth, 1, z + halfLength, x - halfWidth, 1, z + halfLength] } },
  index: { array: [0, 1, 2, 0, 2, 3] },
});
const propGeometries = Object.fromEntries(Object.entries(propFootprints).map(([kind, footprint]) => [kind, boxGeometry(footprint as number[])]));

const rides = [
  { name: 'Невский', road: 'Невский проспект', part: 0.3, model: 0 },
  { name: 'Садовая с трамваем', road: 'Садовая улица', part: 0.5, model: 1 },
  { name: 'Дворцовая набережная', road: 'Дворцовая набережная', part: 0.5, model: 2 },
  { name: 'Троицкий мост', road: 'Троицкий мост', part: 0.5, model: 3 },
  { name: 'Дворы Купчина', road: 'Бухарестская улица', part: 0.5, model: 4 },
  { name: 'Эстакада', road: '', part: 0.5, model: 0 },
  { name: 'Зимний Литейный', road: 'Литейный проспект', part: 0.5, model: 0, winter: 1 },
  { name: 'Быстро по Московскому', road: 'Московский проспект', part: 0.5, model: 2, free: 1 },
  { name: 'Быстро через Литейный мост', road: 'Литейный мост', part: 0.5, model: 0, free: 1 },
  { name: 'Трамвайные пути', road: 'Садовая улица', part: 0.2, model: 1, free: 1 },
];

const numbers = (values: unknown[]) => values.map((value) => Number(value));
const answers: unknown[] = [];
for (const [index, { name, road: roadName, part, model, winter = 0, free = 0 }] of rides.entries()) {
  const dice = createDice(100 + index);
  const named = city.roads.filter((road) => road.points.length >= 4 && (roadName
    ? road.nameIndex && city.names[road.nameIndex - 1] === roadName
    : road.roadClass < 3 && road.z && Math.min(...road.z) > 9));
  const road = named[Math.floor(named.length * part)];
  const middle = (road.points.length >> 2) * 2;
  const [x, y] = [(road.points[middle - 2] + road.points[middle]) / 2, (road.points[middle - 1] + road.points[middle + 1]) / 2];
  const level = (road.z?.[middle / 2] ?? 0) + 0.15;
  const tileIndex = tileIndexAt(x, y);
  const opened = [-1, 0, 1].flatMap((r) => [-1, 0, 1].map((c) => tileIndex + r * TILE_COLUMNS + c));
  tiles.clear();
  detailTiles.clear();
  for (const tile of opened) await openTile(tile);

  const cars: any[] = [];
  const still: any[] = [];
  const sharedUniforms = { uWet: { value: winter ? 0 : 0.3 }, uWinter: { value: winter }, uTime: { value: 0 } };
  const parts: any = {
    THREE, sharedUniforms, player, propGeometries, detailTiles, tiles, cars, still, people: [],
    roadsNear: ground.roadsNear, ground: ground.vehicleGroundAt, isInsideBuilding: collision.isInsideBuilding,
    tileOf: tileIndexAt, segs: collision.wallSegmentsOf, trams: () => null, near: areTilesReady,
    roadDirectionAt: street.roadDirectionAt, isOnTramRails: street.isOnTramRails, own: nothing, gatherSceneryPosts: nothing,
    toast: nothing, updateHud: () => events.push(['hud']), bump: (strength: number) => events.push(['bump', strength]), honk: () => events.push(['honk']), isSoundOn: () => false,
  };
  const kill = (at: number) => cars.splice(at, 1);
  const game: any = { player, sharedUniforms, isInsideBuilding: collision.isInsideBuilding, carTraffic: { kill }, particles: { emit: nothing }, citySound: { hit: nothing } };
  const people = { trace: () => null, hit: nothing };
  hooks.crash = startCrash({ game, people, createCrashSound: nothing } as any);
  hooks.car = startCar({ game, people, crash: hooks.crash, createCarSound: nothing } as any);
  const { state: drive } = hooks.car;
  Object.defineProperties(hooks.car, { bodyPitch: { get: () => drive.pitch }, bodyRoll: { get: () => drive.roll } });
  const car = createPlayerCar(parts);
  Object.assign(player, { x, y, g: level, yaw: 0, pitch: 0 });
  street.updateRoadsNear();
  const heading = dice.between(-3, 3);
  const isParked = car.park(x, y, heading, level);
  if (!isParked) throw new Error(`${name}: машину некуда поставить`);
  const spot = car.parkedCar!;
  const parked = numbers([spot.x, spot.y, spot.yaw, spot.z]);
  car.isReady = true;
  car.board();
  garage.takeVehicle(car, model, { x: spot.x, y: spot.y, yaw: spot.yaw, height: spot.z! + 0.15 } as any);
  hooks.car.nextView();
  const [s, c] = [Math.sin(spot.yaw!), Math.cos(spot.yaw!)];
  const traffic = (free ? [] : [[18, 0.4, 0, 0.1], [34, -0.8, 4, 0], [60, 2.5, 0, 1.2]]).map(([along, aside, speed, turn]) => ({
    x: spot.x + s * along + c * aside, y: spot.y + c * along - s * aside, z: spot.z, yaw: spot.yaw! + turn, speed, halfLength: 2.2, halfWidth: 0.95, kind: 9, colorSeed: 0.3,
  }));
  cars.push(...traffic.map((one) => ({ ...one })));
  const waiting = { x: spot.x - s * 9, y: spot.y - c * 9, z: spot.z, yaw: spot.yaw, kind: 9, colorSeed: 0.5, lit: 0, on: 1 };
  still.push({ ...waiting });

  const probes = Array.from({ length: 300 }, () => {
    const at = [spot.x + dice.between(-60, 60), spot.y + dice.between(-60, 60), dice.between(-3, 3)];
    return [...at, car.hit(at[0], at[1], at[2], spot.z! + 0.15)];
  });

  const legs: number[][] = [];
  const track: number[][] = [];
  events.length = 0;
  const row = () => {
    const state = car.carState;
    return numbers([
      state.x, state.y, state.a, state.speed, state.sideSpeed, state.w, state.g, state.pitch, state.r, state.heave, state.slopePitch, state.slopeRoll,
      car.cap, car.dist, car.hits, car.stuck, player.yaw, player.pitch, player.cameraHeight, cars.length,
    ]);
  };
  let frame = 0;
  for (let leg = 0; leg < 24; leg++) {
    const gas = free && leg < 20 ? 1 : [1, 1, 1, 1, 0.5, 1, -1, 0][dice.below(8)];
    const steering = free && leg < 20 ? [0, 0, 0.015, -0.015][dice.below(4)] : [0, 0, 0.06, -0.06, 0.06, -0.06, 0.4, -1][dice.below(8)];
    const handbrake = +(dice.below(8) === 0 && (!free || leg > 20));
    const clutch = +(dice.below(8) === 0);
    const glance = dice.below(6) === 0 ? 0.3 : 0;
    const back = +(leg === (free ? 21 : 9));
    const frames = 20 + dice.below(70);
    const dt = [1 / 60, 1 / 60, 1 / 144, 1 / 30][free ? 0 : dice.below(4)];
    legs.push([frames, dt, gas, steering, handbrake, clutch, glance, back]);
    if (back) car.back();
    player.yaw += glance;
    const keys: Record<string, any> = { Space: handbrake, clutchKick: clutch, KeyS: gas < 0 };
    for (let i = 0; i < frames; i++) {
      clock.now += dt * 1000;
      street.updateRoadsNear();
      car.step(dt, gas, steering, keys);
      hooks.crash.step();
      if (++frame % 20 === 0) track.push(row());
    }
  }
  const exit = car.stand();
  car.leave();
  const left = numbers([car.parkedCar!.x, car.parkedCar!.y, car.parkedCar!.yaw, car.parkedCar!.z]);
  const bodies = still.map((body) => numbers([body.x, body.y, body.yaw, body.z]));
  answers.push({ name, at: [x, y, level], heading, model, winter, tiles: opened, parked, traffic: traffic.map((one) => numbers([one.x, one.y, one.z, one.yaw, one.speed])), waiting: numbers([waiting.x, waiting.y, waiting.z, waiting.yaw]), probes, legs, track, events: [...events], exit, left, bodies });
  console.log(name, 'кадров', frame, 'ударов', car.hits, 'проехала', Math.round(car.dist), 'битых', bodies.length, 'занято', probes.filter((probe) => probe[3]).length, 'событий', events.length);
}
writeFileSync(new URL('../crates/play/tests/car/rides.json', import.meta.url), `[\n${answers.map((answer) => JSON.stringify(answer)).join(',\n')}\n]\n`);
