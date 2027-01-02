/** Снимает отпечатки пешеходов на придуманных улицах: появление, шаг, переходы, обход машин и стен. node --import ./client/scripts/wgsl-hook.ts game/tools/walkers-reference.ts */
import { writeFileSync } from 'node:fs';
import { PosedPerson } from '../../client/src/engine/page/people/skeleton.ts';
import * as density from '../../client/src/engine/page/traffic/density.ts';
import { createRandom } from '../../client/tests/support/world.ts';
import { createDigest } from './lib/digest.ts';
import { dump } from './lib/frames.ts';
import { standIn } from './lib/stand-ins.ts';

const PEOPLE = '../../client/src/engine/page/people';
const town = { roads: [] as any[], yards: [] as any[], cars: [] as any[] };
const STEP = 90;

// улицы сеткой, через реку мостами; последняя половина моста и дворы отдельно
const addRoad = (roadClass: number, width: number, points: number[], more: object = {}) =>
  town.roads.push({ roadClass, w: width, points: new Float32Array(points), z: null, isBridge: 0, nameIndex: 0, ...more });
const range = (from: number, to: number) => Array.from({ length: to - from + 1 }, (_, i) => from + i);
for (const row of range(-2, 2)) {
  const y = row * STEP + 3.3;
  const style = [3, 9.5, 2, 14, 1, 18];
  const at = ((row + 2) % 3) * 2;
  addRoad(style[at], style[at + 1], range(-3, 2).flatMap((column) => [column * STEP, y]), row == 1 ? { maxSidewalkOffset: 1.2 } : {});
  addRoad(style[at], 12, [180, y, 210, y, 240, y, 270, y], { isBridge: 1, z: new Float32Array([0, 2.5, 2.5, 0]) });
  addRoad(style[at], style[at + 1], [270, y, 360, y]);
}
addRoad(1, 16, [180, 100, 210, 100, 240, 100, 270, 100], { isBridge: 1, in: 1, z: new Float32Array([0.1, 2.2, 2.5, 0.1]) });
addRoad(2, 10, [180, 95, 215, 95, 245, 95, 270, 95], { isBridge: 1, z: new Float32Array([0, 2.4, 2.4, 0]) });
for (const column of range(-3, 4)) addRoad(column % 2 ? 3 : 2, 8 + (column & 3), range(-2, 2).flatMap((row) => [column * STEP, row * STEP + 3.3]));
addRoad(0, 20, [-300, -230, 400, -230]);
addRoad(5, 4, [-300, 60, 400, 60]);
const yard = (points: number[]) => ({ roadClass: 4, w: 3, laneCount: 0, nameIndex: 0, z: null, points: new Float32Array(points) });
const firstYards = [yard([12, 20, 45, 22, 70, 20]), yard([45, 22, 46, 70]), yard([-70, -60, -40, -58, -20, -62, -15, -20]), yard([-40, -58, -41, -12])];
const secondYards = [firstYards[0], yard([-75, 20, -30, 25, -28, 70]), yard([45, 22, 44, 75, 20, 76])];
town.yards = firstYards;

const isInsideBuilding = (x: number, y: number) => {
  const column = Math.floor(x / STEP);
  const row = Math.floor((y - 3.3) / STEP);
  const dx = x - column * STEP;
  const dy = y - 3.3 - row * STEP;
  // углы домов местами вылезают на тротуар, во дворах стоят сараи
  const edge = (column * 7 + row * 3) % 4 == 0 ? 6.4 : 11;
  const isWall = dx > edge && dx < STEP - edge && dy > edge && dy < STEP - edge;
  const isYard = dx > edge + 9 && dx < STEP - edge - 9 && dy > edge + 9 && dy < STEP - edge - 9;
  return (isWall && !isYard) || (isYard && Math.abs(dx - 52) < 3 && Math.abs(dy - 40) < 3);
};
const isWaterAt = (x: number, y: number) => x > 200 && x < 250 && y < 1000;
const roadDeckHeightAt = (x: number, y: number) => (town.roads.some((road) => road.isBridge && x >= 180 && x <= 270 && Math.abs(y - road.points[1]) < road.w / 2 + 2) ? 2.3 : -9);
const isNearRoad = (road: any, x: number, y: number, reach: number) => {
  for (let i = 0; i < road.points.length - 2; i += 2) {
    const dx = road.points[i + 2] - road.points[i];
    const dy = road.points[i + 3] - road.points[i + 1];
    const length = Math.sqrt(dx * dx + dy * dy);
    const along = ((x - road.points[i]) * dx + (y - road.points[i + 1]) * dy) / length;
    const across = Math.abs((x - road.points[i]) * dy - (y - road.points[i + 1]) * dx) / length;
    if (along >= 0 && along <= length && across < reach) return [dx / length, dy / length];
  }
  return 0;
};
const roadDirectionAt = (x: number, y: number) => {
  for (const road of town.roads) {
    const direction = road.roadClass <= 3 && isNearRoad(road, x, y, road.w / 2 + 0.25);
    if (direction) return direction;
  }
  return 0;
};
const isOnAnotherRoad = (own: any, x: number, y: number, height: number) =>
  town.roads.some((road) => road !== own && road.isBridge && height > 0.5 && !!isNearRoad(road, x, y, road.w / 2 - 0.2));
const isOnTramRails = (x: number, y: number) => Math.abs(y - 60) < 1.5 || Math.abs(x + 84) < 0.9;
const signalToCross = (x: number, y: number) => {
  const column = Math.round(x / STEP);
  const row = Math.round((y - 3.3) / STEP);
  return Math.abs(x - column * STEP) < 20 && Math.abs(y - 3.3 - row * STEP) < 20 ? [0, 0, 0, 0, 0, 0, Math.abs(column * 0.37 + row * 0.21) % 1] : undefined;
};
const nodeKey = (x: number, y: number) => `${Math.round(x)} ${Math.round(y)}`;
const roadsByNode = new Map<string, [any, number][]>();
for (const road of town.roads)
  for (let i = 0; i < road.points.length; i += 2) {
    const key = nodeKey(road.points[i], road.points[i + 1]);
    roadsByNode.set(key, [...(roadsByNode.get(key) ?? []), [road, i / 2]]);
  }

const player = { x: 8, y: -20, yaw: 0.3, eyeHeight: 1.7, g: 0 };
const placementState = { playerMode: 'walk' };
const sitterObstacles: number[] = [];
const uTime = { value: 100 };
const settings = { crowd: 1 };
const levels = { economyLevel: 0 };
const sky = { night: 0, win: 0, wet: 0 };
const tiles = new Map([[1, { yardPaths: town.yards }]]);
const visibility = { sceneVersion: 1 };
const placement = { player, placementState };
const ground = { isOnAnotherRoad, isWaterAt, roadDeckHeightAt };
const collision = { isInsideBuilding };
const hud = { hudState: {} };
standIn('page/people/crowd-animation.ts', { './figure.ts': { PosedPerson } });
standIn('walkers/kit.ts', { '../../player/placement.ts': placement });
standIn('people/sidewalks.ts', {
  '../tiles/tile-streaming.ts': { detailTiles: tiles },
  '../tiles/visibility.ts': { visibilityStateVisibility: visibility },
  '../player/collision.ts': collision,
  '../city/ground-height.ts': ground,
});
standIn('walkers/step-walker.ts', {
  '../../traffic/street-traffic.ts': { isOnTramRails, isRoadShut: () => false, movingCars: town.cars, roadDirectionAt, signalToCross, streetTrafficState: { roadsByNode } },
  '../../traffic/cars.ts': { nodeKey },
  '../../player/collision.ts': collision,
  '../../city/ground-height.ts': ground,
  '../../player/placement.ts': placement,
  '../../ui/hud.ts': hud,
  '../sitters.ts': { sitterObstacles },
  '../../player/vehicle-modes.ts': { carState: {} },
  '../../render/shared-uniforms.ts': { sharedUniforms: { uTime } },
});
standIn('walkers/step-walkers.ts', {
  '../../traffic/density.ts': { ...density, walkerWeight: (_: unknown, road: any) => [0, 0.05, 0.035, 0.02, 0.016][road.roadClass] ?? 0 },
  '../../player/placement.ts': placement,
  '../../player/collision.ts': collision,
  '../../tiles/tile-streaming.ts': { tileStreamingState: {} },
  '../../ui/hud.ts': hud,
  '../../traffic/street-traffic.ts': { movingCars: town.cars },
  '../../city/ground-height.ts': ground,
  '../../ui/graphics-settings.ts': { gs: settings },
  '../../weather/day-state.ts': { currentSky: sky },
  '../../boot/quality.ts': { quality: { crowdScale: 1, weak: 1 } },
  '../../boot/quality-level.ts': { qualityLevelState: levels },
  '../../tiles/visibility.ts': { leanMode: {} },
});
Object.assign(globalThis, { window: { __spb: { mode: 'walk' } } });
performance.now = () => 0;
await import(`${PEOPLE}/crowd.ts`);
const { createCrowd } = await import(`${PEOPLE}/crowd/create-crowd.ts`);
const { crowdClips } = await import(`${PEOPLE}/crowd-animation.ts`);
const { stepWalkers } = await import(`${PEOPLE}/walkers/step-walkers.ts`);
const { walkers, walkersState } = await import(`${PEOPLE}/walkers/kit.ts`);
const { makeWayForPlayer } = await import(`${PEOPLE}/walkers/step-walker.ts`);
void makeWayForPlayer;

const clipNames = Object.keys(crowdClips);
const random = createRandom(11);
const common = Math.random;
let isCreating = true;
Math.random = () => (isCreating ? common() : random());
const fromCrowd = Math.random;
walkersState.crowd = createCrowd({
  add: ((geometry: any) => ({ geometry, userData: {} })) as never,
  player,
  time: () => uTime.value,
  winter: () => 0,
  rain: () => 0,
  night: () => 0,
  qual: () => 0,
});
isCreating = false;

const placeCars = (frame: number) => {
  town.cars.length = 0;
  for (let i = 0; i < 26; i++) {
    const row = (i % 5) - 2;
    const speed = [0, 0.4, 4, 9, 1.2][i % 5] * (frame % 200 < 120 ? 1 : 0.1);
    const offset = ((i * 53 + frame * speed * 0.05) % 540) - 250;
    const isVertical = i % 3 == 0;
    const lane = (i % 2 ? 1 : -1) * (i % 4 == 0 ? 6 : 2.4);
    cars[i] ??= { halfLength: 2.1 + (i % 3) * 0.6, halfWidth: 0.9 + (i % 2) * 0.3, convoyPlace: i % 11 == 0 ? 1 : undefined };
    Object.assign(cars[i], isVertical ? { x: row * STEP + lane, y: offset * 0.7, yaw: i % 2 ? 0.02 : Math.PI } : { x: offset, y: row * STEP + 3.3 + lane, yaw: i % 2 ? Math.PI / 2 : -Math.PI / 2 }, { speed });
    town.cars.push(cars[i]);
  }
};
const cars: any[] = [];

const frames: string[] = [];
const counts: number[] = [];
for (let frame = 0; frame < 1500; frame++) {
  const dt = [1 / 30, 1 / 60, 0.05, 0.02][frame % 4];
  uTime.value += dt;
  const speed = frame % 300 < 220 ? 1.6 : 4.6;
  player.yaw += Math.sin(frame * 0.01) * 0.02;
  player.x += Math.sin(player.yaw) * speed * dt;
  player.y += Math.cos(player.yaw) * speed * dt;
  player.eyeHeight = frame > 400 && frame < 430 ? 40 : 1.7;
  if (frame == 700) [player.x, player.y] = [186, 30];
  if (frame == 1100) [player.x, player.y] = [-60, 9];
  if (frame == 900) tiles.set(1, { yardPaths: secondYards }), visibility.sceneVersion++;
  settings.crowd = frame > 1300 ? 0.4 : 1;
  sky.night = frame > 1200 ? 0.5 : 0;
  levels.economyLevel = frame > 600 && frame < 650 ? 1 : 0;
  placementState.playerMode = frame % 500 > 470 ? 'car' : 'walk';
  (globalThis as any).window.__spb.mode = placementState.playerMode;
  if (frame % 50 == 0) {
    sitterObstacles.length = 0;
    for (let i = 0; i < 30; i++) sitterObstacles.push(player.x + ((i * 17.3) % 60) - 30, Math.round(player.y / STEP) * STEP + 3.3 + (i % 2 ? 9.1 : -9.3) + (i % 5) * 0.3, 0.5 + (i % 3) * 0.3);
  }
  placeCars(frame);
  Math.random = random;
  stepWalkers(dt, town.roads);
  Math.random = common;
  walkersState.crowd.draw(walkers, [0, 0]);
  Math.random = fromCrowd;
  const digest = createDigest();
  const numbers = walkers.flatMap((walker: any) => [
    walker.x ?? NaN, walker.y ?? NaN, walker.z || 0, walker.yaw ?? NaN, walker.speed, walker.walkSpeed, walker.seed, walker.heightScale,
    walker.leader ? 0 : walker.dir, walker.leader ? 0 : walker.side, walker.leader ? 0 : walker.segmentIndex, walker.leader ? 0 : walker.segmentDistance,
    walker.isOnRoad ? 1 : 0, walker.leader ? 0 : walker.waitTime || 0, walker.act ? clipNames.indexOf(walker.act.clip) : -1, walker.hand || 0, walker.headYaw || 0,
  ]);
  dump(`пешеходы кадр ${frame} людей ${walkers.length} ждём ${walkers.want}`, numbers);
  frames.push(digest.number(walkers.length).number(walkers.want).numbers(numbers).hex);
  if (frame % 100 == 99) counts.push(walkers.length);
}
writeFileSync(new URL('../crates/world/tests/walkers.json', import.meta.url), JSON.stringify({ counts, after: random(), frames }, null, 1) + '\n');
console.log(counts.join(' '), walkers.filter((walker: any) => walker.leader).length);
