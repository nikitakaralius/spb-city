/** Снимает отпечатки сидящих, рыбаков, детей и пассажиров трамваев. node --import ./client/scripts/wgsl-hook.ts game/tools/sitters-reference.ts */
import { writeFileSync } from 'node:fs';
import { buildPropGeometry } from '../../client/src/engine/page/props/build-shape.ts';
import { PosedPerson } from '../../client/src/engine/page/people/skeleton.ts';
import { createRandom } from '../../client/tests/support/world.ts';
import { createDice, createDigest } from './lib/digest.ts';
import { dump } from './lib/frames.ts';
import { standIn } from './lib/stand-ins.ts';

const PEOPLE = '../../client/src/engine/page/people';
standIn('page/people/crowd-animation.ts', { './figure.ts': { PosedPerson } });
const { crowdClips } = await import(`${PEOPLE}/crowd-animation.ts`);
const clipNames = Object.keys(crowdClips);
const prints: Record<string, string> = {};

const isInsideBuilding = (x: number, y: number) => Math.sin(x * 0.13) * Math.cos(y * 0.11) > 0.7;
const isInsideLandmark = (x: number, y: number) => x * x + y * y < 90;
const isWaterAt = (_: number, y: number) => y > 60;
const player = { x: -590, y: 470, yaw: 0.3, eyeHeight: 1.7 };
const currentSky = { win: 0, wet: 0, night: 0 };
const uTime = { value: 50 };
const floodState = { waterLevel: -2.2 };
const visibility = { sceneVersion: 1 };
const instanceOrigin = [-500, 400];
let toppled = -1;
let clock = 1000;
performance.now = () => clock;

const makeTile = (number: number, originX: number, originY: number) => {
  const dice = createDice(number + 100);
  const at = () => [dice.between(0, 120), 0, dice.between(-120, 0), dice.between(-3, 3), 1, 1, 1, 0];
  const rows = (count: number, row: () => number[]) => new Float32Array(Array.from({ length: count }, row).flat());
  return {
    number,
    origin: [originX, originY],
    inst: { bench: rows(30, at), play: rows(4, at) },
    seat: rows(12, () => [dice.between(0, 120), dice.between(0, 120), 0.5, dice.between(-3, 3)]),
    loose: rows(40, () => [Math.floor(dice.between(0, 7)), originX + dice.between(0, 120), originY + dice.between(0, 120), dice.between(-3, 3), dice.unit()]),
  } as any;
};
const detailTiles = new Map<number, any>();
const groundTiles = new Map<number, any>();
const stairs = (x: number, y: number) => new Float32Array([x + 20, y + 5, 0, 1, x + 40, y + 9, 0.6, -0.8]);
const placeTiles = (x: number, y: number, first: number) => {
  detailTiles.clear();
  for (let i = 0; i < 4; i++) detailTiles.set(i, makeTile(first + i, x - 120 + (i & 1) * 120, y - 120 + (i >> 1) * 120));
};
placeTiles(player.x, player.y, 0);

const meshes: any[] = [];
const grid = await import('../../client/src/engine/shared/city/grid.ts');
standIn('people/sitters.ts', {
  '../weather/day-state.ts': { currentSky },
  '../render/shared-uniforms.ts': { sharedUniforms: { uTime } },
  '../tiles/tile-streaming.ts': { detailTiles, tiles: { get: (index: number) => groundTiles.get(index) } },
  '../tiles/visibility.ts': { visibilityStateVisibility: visibility },
  '../player/placement.ts': { player },
  '../props/prop-geometries.ts': {
    createPropInstances: (draw: any) => {
      const geometry = buildPropGeometry(draw) as any;
      const places: number[][] = [];
      const mesh = { geometry: { ...geometry, attributes: { ...geometry.attributes, iA: { setXYZW: (i: number, ...row: number[]) => (places[i] = row) }, iB: { setXYZW() {} } } }, places, source: geometry, userData: { originUniform: { value: { set() {} } } } } as any;
      meshes.push(mesh);
      return mesh;
    },
    propGeometriesState: { instanceOrigin },
  },
  '../player/collision.ts': { isInsideBuilding, isInsideLandmark },
  '../city/ground-height.ts': { isWaterAt, roadDeckHeightAt: () => -9 },
  '../water/flood.ts': { NORMAL_WATER_LEVEL: -2.2, floodState },
  '../player/movement.ts': { movementState: { looseProps: { home: (_: unknown, index: number) => index !== toppled } } },
  '../ui/hud.ts': { hudState: {} },
});
const { updateSitters, isPlazaSpotFree } = await import(`${PEOPLE}/sitters.ts`);

const frames: string[] = [];
const counts: number[][] = [];
for (let frame = 0; frame < 400; frame++) {
  const dt = 0.1;
  uTime.value += dt;
  clock += dt * 1000;
  player.x += 0.4;
  player.y -= 0.3;
  const stage = Math.floor(frame / 50);
  Object.assign(currentSky, { win: stage == 2 || stage == 5 ? 0.9 : 0, wet: stage == 3 ? 0.6 : 0, night: stage == 4 ? 0.8 : 0 });
  floodState.waterLevel = stage == 6 && frame % 50 < 25 ? 1 : -2.2;
  toppled = frame > 20 && frame < 300 ? 8 : -1;
  if (frame == 100 || frame == 250) {
    [player.x, player.y] = frame == 100 ? [-300, 150] : [-520, -540];
    placeTiles(player.x, player.y, frame);
    visibility.sceneVersion++;
  }
  if (frame % 50 == 0) {
    groundTiles.clear();
    for (let i = -1; i < 2; i++) groundTiles.set(grid.tileIndexAt(player.x + i * grid.TILE_SIZE, player.y), { waterStairs: stairs(player.x + i * 30, player.y) });
  }
  const shown = updateSitters();
  const numbers = shown.flatMap((sitter: any) => [
    sitter.x, sitter.y, sitter.z, sitter.yaw, sitter.seed, sitter.heightScale, sitter.speed, sitter.showThreshold, sitter.two ? 1 : 0, sitter.act ? clipNames.indexOf(sitter.act.clip) : -1,
  ]);
  dump(`сидящие кадр ${frame} людей ${shown.length}`, numbers);
  const digest = createDigest().number(shown.length).numbers(numbers);
  const gear = meshes[0]?.userData.on ? meshes[0].places.slice(0, meshes[0].geometry.instanceCount) : [];
  digest.numbers(gear.flat());
  for (let i = 0; i < 40; i++) digest.number(isPlazaSpotFree(player.x - 60 + i * 3.1, player.y - 50 + i * 2.7) ? 1 : 0);
  frames.push(digest.hex);
  if (frame % 50 == 30) counts.push([shown.length, gear.length]);
}

const propPrint = (geometry: any) => {
  const digest = createDigest();
  for (const name of ['position', 'normal', 'color']) digest.numbers(geometry.attributes[name].array);
  return digest.numbers(geometry.index.array).hex;
};
prints.gear = propPrint(meshes[0].source);

const { createTramPassengers, makeTramDoorLeaf } = await import(`${PEOPLE}/tram-passengers.ts`);
prints.doorLeaf = propPrint(makeTramDoorLeaf(buildPropGeometry));

Math.random = createRandom(21);
const PATH_Y = 20;
const at = (tram: any, distance: number) => [distance - 100, PATH_Y + tram.lane + Math.sin(distance * 0.02) * 4];
const trams: any = [0, 1, 2].map((number) => ({ number, lane: number * 24, x: 0, y: 0, z: 0.1 * number, speed: 9, wait: 0, distance: 0, sections: null, pathDistance: number * 30, stopDistance: 110 + number * 20, stopSideDistance: [undefined, 5, 9][number], colorSeed: number * 0.3, isChizhik: number == 2 ? 1 : 0 }));
trams.at = at;
const walker = { x: 0, y: 12, yaw: 0.2 };
let ridden: any = null;
let doors: number[][] = [];
const passengers = createTramPassengers({
  trams,
  ride: () => ridden,
  isInsideBuilding: (x: number, y: number) => Math.abs(x - 40) < 6 && Math.abs(y - 8) < 4,
  ground: (x: number, y: number, z: number) => (x > 150 ? null : Math.min(z, 0.15 + Math.abs(y) * 0.001)),
  player: walker,
  putDoor: (leaves: number[][]) => void (doors = leaves),
});
const tramFrames: string[] = [];
const states = ['wait', 'go', 'ride', 'in', 'off', 'walk'];
const tally = states.map(() => 0);
for (let frame = 0; frame < 3600; frame++) {
  const dt = [1 / 30, 1 / 60, 0.05, 0.02][frame % 4];
  for (const tram of trams) {
    if (tram.wait > 0) {
      tram.wait -= dt;
      tram.speed = 0;
      if (tram.wait <= 0) tram.stopDistance += 150;
    } else {
      tram.speed = Math.min(9, tram.speed + dt * 2);
      tram.pathDistance += tram.speed * dt;
      if (tram.pathDistance >= tram.stopDistance) tram.wait = 9 + tram.number;
      if (tram.pathDistance > 420) Object.assign(tram, { pathDistance: 0, stopDistance: 110 + tram.number * 20 });
    }
    const points = [tram.pathDistance - 7, tram.pathDistance - 21].map((distance) => {
      const [x, y] = at(tram, distance);
      const [nextX, nextY] = at(tram, distance + 1);
      return [x, y, Math.atan2(nextX - x, nextY - y)];
    });
    [tram.x, tram.y] = points[0];
    tram.distance = Math.sqrt((tram.x - walker.x) ** 2 + (tram.y - walker.y) ** 2);
    tram.sections = tram.distance < 220 ? points : null;
  }
  const stage = Math.floor(frame / 600);
  ridden = stage % 2 ? trams[stage % 3] : null;
  if (ridden?.sections) [walker.x, walker.y] = [ridden.sections[0][0] + 0.3, ridden.sections[0][1] - 1];
  else Object.assign(walker, { x: 20, y: 12 });
  walker.yaw += 0.003;
  passengers.step(dt, frame == 3000 ? 1 : 0);
  const numbers = passengers.people.flatMap((person: any) => [person.x, person.y, person.z, person.yaw, person.speed, person.seed, person.heightScale, person.isHidden ? 1 : 0, states.indexOf(person.tripState), person.elapsed, person.tram.number]);
  for (const person of passengers.people) tally[states.indexOf(person.tripState)]++;
  dump(`трамвай кадр ${frame} людей ${passengers.people.length}`, numbers);
  const digest = createDigest().numbers(numbers).numbers(doors.flat());
  for (const tram of trams) digest.numbers([tram.wait, tram.doorOpenness ?? 0, tram.holdTime ?? 0]);
  tramFrames.push(digest.hex);
}
const after = Math.random();
writeFileSync(new URL('../crates/world/tests/sitters.json', import.meta.url), JSON.stringify({ prints, counts, tally, after, frames, tramFrames }, null, 1) + '\n');
console.log(JSON.stringify({ counts, tally }));
