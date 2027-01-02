/**
 * Снимает проходы игрока со старой игры: node --import ./client/scripts/wgsl-hook.ts game/tools/player-reference.ts
 * Весь движок настоящий, без страницы и видеокарты. Один и тот же ввод потом повторяет crates/world/tests/player.
 */
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

import { build } from '../../client/node_modules/esbuild/lib/main.js';
import { startWorker } from '../../client/scripts/worker-in-node.ts';
import { shaderFiles } from '../../client/scripts/wgsl.ts';
import { packedMetroData } from '../../client/src/engine/page/traffic/metro.ts';
import { createDice } from './lib/digest.ts';

const client = new URL('../../client/', import.meta.url);
const read = (path: string) => readFileSync(new URL(path, client));

const ENTRY = `
export { forgetBrowser } from './scripts/battlefields/browser.ts';
export { decodeCity } from './src/engine/shared/city/decode.ts';
export { hash01, tileIndexAt } from './src/engine/shared/city/grid.ts';
export { tileStreamingState, tiles } from './src/engine/page/tiles/tile-streaming.ts';
export { indexRoads, setUpRoadRules } from './src/engine/page/boot/startup/index-roads.ts';
export { hudState } from './src/engine/page/ui/hud.ts';
export * from './src/engine/page/player/placement.ts';
export * as collision from './src/engine/page/player/collision.ts';
export { groundHeightAt, groundHeightState, isWaterAt, roadDeckHeightAt } from './src/engine/page/city/ground-height.ts';
export { createPierIndex } from './src/engine/page/city/bridge-piers.ts';
export { movementState, movePlayer } from './src/engine/page/player/movement.ts';
export { createPlayerMovement } from './src/engine/page/player/on-foot.ts';
export * as boat from './src/engine/page/player/boat-mode.ts';
export { riverFestivalState } from './src/engine/page/places/river-festival.ts';
export * as roof from './src/engine/page/player/roof-mode.ts';
export * as glide from './src/engine/page/player/glide-mode.ts';
export * as ride from './src/engine/page/player/ride-mode.ts';
export * as tram from './src/engine/page/player/tram-mode.ts';
export { floodState } from './src/engine/page/water/flood.ts';
export { sea } from './src/engine/page/water/waves.ts';
export { streetTrafficState, movingCars } from './src/engine/page/traffic/street-traffic.ts';
export { setSky } from './src/engine/page/weather/day-state.ts';
export { createCityEdge } from './src/engine/page/player/city-edge.ts';
export { setNeighbours } from './src/engine/page/player/surroundings.ts';
export { vec as Vector3 } from './vec.ts';
`;

const said: string[] = [];
let clock = 1000;
const legs = { walkSpeed: 1, pace: 1, lowered: 0, boost: 1, slides: false };
const hooks = {
  battle: false,
  allows: () => true,
  crash: { block: () => null },
  car: {},
  police: {},
  player: {
    walkSpeed: () => legs.walkSpeed,
    running: (wanted: unknown) => wanted,
    boost: () => legs.boost,
    get pace() { return legs.pace; },
    get lowered() { return legs.lowered; },
    cadence: (speed: number) => speed * 1.3,
    carry: () => null,
    roofCarry: () => null,
    jump: () => true,
    land: (speed: number, x?: number) => legs.slides && x !== undefined && speed > 3,
    fly: () => false,
  },
};
Object.assign(globalThis, { __reference: { hooks, say: (text: string) => said.push(text), now: () => clock } });

/** соседи, которым нужна страница: что в них заменить */
const PATCHES: [RegExp, (source: string) => string][] = [
  [/[\\/]src[\\/]game\.ts$/, () => 'export const hooks = globalThis.__reference.hooks;'],
  [/[\\/]ui[\\/]hud\.ts$/, (source) => `${source.replace('export const showToast:', 'const shownToast:').replace('export function updateHud()', 'export const updateHud = () => {};\nfunction shownHud()')}
    export const showToast = globalThis.__reference.say;`],
  [/[\\/]boot[\\/]enter-city\.ts$/, (source) => source
    .replace(/export function (coverWithSnapshot|enterCity)\(/g, 'export const $1 = () => {};\nfunction old_$1(')],
  [/[\\/]render[\\/]shared-uniforms\.ts$/, (source) => `${source}
    sharedUniforms = { uCab: { value: { set() {} } }, uWl: { value: 0 }, uTime: { value: 0 } };`],
  [/[\\/]weather[\\/]day-state\.ts$/, (source) => `${source}
    export const setSky = (sky) => { currentSky = sky; };`],
  [/[\\/]player[\\/]surroundings\.ts$/, (source) => `${source}
    export const setNeighbours = (edge, sound) => { cityEdge = edge; citySound = sound; };`],
];

const loadEngine = async () => {
  const { outputFiles } = await build({
    absWorkingDir: fileURLToPath(client),
    stdin: { contents: ENTRY, resolveDir: fileURLToPath(client) },
    bundle: true, format: 'esm', platform: 'node', target: 'es2022', write: false, logLevel: 'error', legalComments: 'none',
    define: { __SPB_MODELS__: '{}' },
    plugins: [shaderFiles, {
      name: 'quiet-neighbours',
      setup(context) {
        context.onResolve({ filter: /^\.\/vec\.ts$/ }, () => ({ path: 'vec', namespace: 'vec' }));
        context.onLoad({ filter: /.*/, namespace: 'vec' }, () => ({ contents: "export { Vector3 as vec } from 'three';", resolveDir: fileURLToPath(client) }));
        for (const [filter, patch] of PATCHES)
          context.onLoad({ filter }, ({ path }) => ({ contents: patch(readFileSync(path, 'utf8')), loader: 'ts' }));
      },
    }],
  });
  const folder = mkdtempSync(join(tmpdir(), 'spb-player-'));
  const file = join(folder, 'engine.mjs');
  writeFileSync(file, outputFiles[0].contents);
  try {
    return await import(pathToFileURL(file) as unknown as string);
  } finally {
    rmSync(folder, { recursive: true });
  }
};

const engine = await loadEngine();
Object.defineProperty(globalThis, 'matchMedia', { value: () => ({ matches: false }) });
const { player, placementState, floodState, sea, streetTrafficState, tiles, boat, roof, glide, ride, tram } = engine;
const currentSky = { win: 0 };
engine.setSky(currentSky);
performance.now = () => clock;
let chance = createDice(5);
Math.random = () => chance.next32() / 2 ** 32;
const city = engine.decodeCity(new Uint8Array(Buffer.concat([read('data/city.bin'), read('data/roads/routes.json')])), false);
engine.tileStreamingState.city = city;
engine.collision.collisionState.landmarkOutlines = [];
engine.hudState.placeScenes = { entries: [], push: (x: number, y: number) => [x, y] };
await engine.indexRoads(async () => {});
engine.setUpRoadRules();
engine.groundHeightState.isInsidePier = engine.createPierIndex(city);
engine.resetFlight();
tram.tramModeState.tramSalonMesh = {
  userData: { originUniform: { value: new engine.Vector3() } },
  geometry: { attributes: { iA: { setXYZW: () => {} }, iB: { setXYZW: () => {} } } },
};
roof.startRoofWalker();
const nothing = () => {};
engine.setNeighbours(
  engine.createCityEdge({ buildings: city.buildings, player, water: engine.isWaterAt, button: {}, toast: nothing }),
  { step: nothing, bump: nothing, hit: nothing, metro: nothing, splash: nothing },
);
const context = {
  player, tiles, tileOf: engine.tileIndexAt, city,
  water: engine.isWaterAt, ground: engine.groundHeightAt, deck: engine.roadDeckHeightAt,
  cars: [], still: [], people: [], trams: () => streetTrafficState.trams,
  citySound: { step: nothing, bump: nothing, hit: nothing, splash: nothing },
  getConditions: () => currentSky, waterLevel: () => floodState.waterLevel, mode: () => placementState.playerMode,
  isInsideBuilding: engine.collision.isInsideBuilding,
  particles: { emit: nothing, ring: nothing, splash: nothing }, toast: (text: string) => said.push(text), pan: () => 0, job: () => true,
  push: engine.collision.pushOutOfWalls, collideWithParkedCars: (_x: number, _y: number, x: number, y: number) => [x, y],
  pushFromTrams: engine.collision.collideWithTrams, getScenes: () => engine.hudState.placeScenes,
  wet: (x: number, y: number) => engine.groundHeightState.isInsidePier(x, y), things: () => null, hulls: boat.boatObstacles,
};

/** плитки, которые участвуют в проходах: крыши, парапеты и спуски */
const worker = await startWorker(client);
worker.send({
  ...JSON.parse(read('tests/engine/requests/city.json').toString()),
  raw: new Uint8Array(Buffer.concat([read('data/city.bin'), read('data/roads/routes.json')])).buffer,
  sub: packedMetroData,
});
await worker.settle((answers) => answers.length > 0);
const buildTile = async (tileIndex: number) => {
  worker.send({ tileIndex, kind: 0 });
  const [payload] = (await worker.settle((answers) => answers.length > 0)) as Record<string, any>[];
  const solid: number[][] = [];
  for (let i = 0; i < payload.dormersAndAntennas.length; i += 5) {
    const [x, y, z, angle, kind] = payload.dormersAndAntennas.subarray(i, i + 5);
    solid.push(kind ? [x, z, angle, 0.12, 0.12, y + 3.4] : [x - Math.sin(angle) * 0.75, z - Math.cos(angle) * 0.75, angle, 0.8, 0.9, y + 1.2]);
  }
  for (let i = 0; i < payload.chimneys.length; i += 4) {
    const [x, y, z, packed] = payload.chimneys.subarray(i, i + 4);
    const kind = Math.round(packed);
    const jitter = engine.hash01(x * 9, z * 9);
    const isShaft = kind == 4 || kind == 5;
    const isVent = kind > 5;
    const width = isShaft ? 4 + jitter * 3 : isVent ? 1.7 : kind == 1 ? 1.9 : 0.9;
    const height = isShaft ? 2.4 + jitter : isVent ? 1.3 + jitter * 0.5 : 1.5 + jitter * 1.2;
    const depth = isShaft ? 3.2 + jitter * 2 : isVent ? 0.8 : 0.7;
    solid.push([x, z, (packed - kind) * 20, width / 2 + 0.28, depth / 2 + 0.28, y + height * 1.08]);
  }
  const mesh = payload.roof;
  if (!mesh) throw new Error(`на плитке ${tileIndex} нет крыш`);
  const [positions, normals] = [mesh.aP ?? mesh.positions, mesh.aN ?? mesh.normals];
  tiles.set(tileIndex, {
    tileIndex, originX: payload.originX, originY: payload.originY, parapets: payload.parapets, waterStairs: payload.waterStairs, solid,
    roofGeometry: { positions, normals, indices: (mesh.index ?? mesh.indices).subarray(payload.roofIndexStart, payload.roofIndexStart + payload.roofIndexCount) },
  });
  return { keys: Object.keys(mesh), payload };
};
if (process.argv.includes('--look')) {
  for (const tile of process.argv.slice(process.argv.indexOf('--look') + 1).map(Number)) {
    const { keys, payload } = await buildTile(tile);
    console.log(tile, keys, payload.originX, payload.originY, 'парапеты', payload.parapets.length / 9, 'спуски', [...payload.waterStairs].slice(0, 8), 'крыши', payload.roofIndexCount);
  }
  process.exit();
}

const HOME_TILES = [2235, 2429];
for (const tile of HOME_TILES) await buildTile(tile);

type Point = [x: number, y: number];
type Step = Record<string, unknown> & { do: string };
interface Scenario {
  name: string;
  tiles?: boolean;
  /** построенные плитки без крыш: над неготовой параплан висит */
  bare?: number[];
  legs?: Partial<typeof legs>;
  steps: Step[];
}

const KEYS = { forward: ['KeyW', 'KeyS'], side: ['KeyD', 'KeyA'] } as const;
const STREET_TRAM = { id: 0, distance: 10, in: 0 };

/** где трамвай и насколько открыты двери: едет по прямой, чтобы обе стороны считали его одинаково */
const tramAt = ({ x, y, yaw, speed = 0, doors = 0, turn = 0 }: Record<string, number>, time: number) => {
  const heading = yaw + turn * time;
  const at = [x + Math.sin(yaw) * speed * time, y + Math.cos(yaw) * speed * time];
  return {
    ...STREET_TRAM, speed, doorOpenness: doors, z: 0.3, yaw: heading, x: at[0], y: at[1],
    sections: [[at[0], at[1], heading], [at[0] - Math.sin(heading) * 13, at[1] - Math.cos(heading) * 13, heading]],
  };
};
let tramPlan: Record<string, number> | null = null;
let tramTime = 0;
let ridePlan: Record<string, number> | null = null;
let rideTime = 0;
const rideSpot = ({ x, y, height, speed, climb, distance, up }: Record<string, number>, time: number) => ({
  x: x + speed * time, y: y + Math.sin(time) * 20, height: height + climb * time, yaw: Math.PI / 2 + Math.sin(time) * 0.4, distance, up,
});

const shown = { position: { x: 0, y: 0, z: 0 } as any, roll: 0 };
const camera = (dt: number) => {
  const position = new engine.Vector3(player.x, player.cameraHeight, -player.y);
  const pose = { roll: 0 };
  if (placementState.playerMode == 'plane') position.copy(ride.rideState.camera);
  if (['glide', 'walk', 'roof'].includes(placementState.playerMode)) glide.placeGlideCamera(dt, position, pose);
  Object.assign(shown, { position, roll: pose.roll });
};

const round = (value: unknown) => Math.round(Number(value ?? 0) * 1e9) / 1e9;
const state = () => {
  const { velocityX, velocityY, boatYaw } = player;
  const isRoof = placementState.playerMode == 'roof';
  const flight = glide.currentGlider();
  return {
    mode: placementState.playerMode,
    is: [isRoof ? roof.roofWalker.air : player.air, player.swim, player.onIce].map((flag) => +!!flag),
    at: [
      player.x, player.y, player.eyeHeight, player.cameraHeight, player.g, player.yaw, player.pitch, player.verticalSpeed, player.roll,
      player.pitchOffset, player.shake, velocityX, velocityY, player.bobPhase, boat.boatModeState.boatSpeed, boatYaw,
      shown.position.x, shown.position.y, shown.position.z, shown.roll,
      ...(flight ? [flight.course, flight.speed, flight.sink, flight.bank, flight.canopy, Math.min(1e6, flight.above), ...flight.drift] : []),
    ].map(round),
    said: said.splice(0),
  };
};

const startOver = () => {
  for (const key of Object.keys(player)) delete player[key];
  Object.assign(player, { x: 0, y: 0, eyeHeight: 1.8, verticalSpeed: 0, yaw: 0, pitch: 0, cameraHeight: 1.8, bobPhase: 0, g: 0.15 });
  const { movementState } = engine;
  movementState.locomotion = engine.createPlayerMovement(context);
  roof.startRoofWalker();
  engine.resetFlight();
  Object.assign(placementState, { playerMode: 'walk', pressedKeys: {}, pendingJump: null });
  boat.boatModeState.boatSpeed = 0;
  Object.assign(floodState, { waterLevel: -2.2, isFlooding: false });
  currentSky.win = 0;
  engine.riverFestivalState.shipState = null;
  streetTrafficState.trams.length = 0;
  engine.movingCars.length = 0;
  Object.assign(legs, { walkSpeed: 1, pace: 1, lowered: 0, boost: 1, slides: false });
  tramPlan = ridePlan = null;
  clock = 1000;
  sea.time = 1;
  // камера параплана забывает прошлый проход
  camera(1e4);
  said.length = 0;
  chance = createDice(5);
};

const finishJump = () => {
  const jump = placementState.pendingJump;
  if (!jump) return;
  placementState.pendingJump = null;
  jump.onReady();
  if (jump.modeAfter && jump.modeAfter != placementState.playerMode) engine.setPlayerMode(jump.modeAfter);
};

const ACTIONS: Record<string, (step: any, record: () => void) => void> = {
  place: ({ at, yaw, height }) => engine.placePlayer(...(at as Point), yaw, height),
  set: ({ at, ground, eyes, yaw, air }) =>
    Object.assign(player, { x: at[0], y: at[1], g: ground, eyeHeight: eyes, cameraHeight: eyes, yaw, air, verticalSpeed: 0 }),
  look: ({ yaw, pitch }) => Object.assign(player, { yaw, pitch }),
  mode: ({ mode }) => engine.setPlayerMode(mode),
  arrive: finishJump,
  roof: ({ at }) => roof.standOnRoof(at),
  colonnade: ({ yaw }) => roof.climbColonnade(yaw),
  glide: ({ start }) => glide.startGlide(start),
  open: () => said.push(String(glide.openGlider())),
  toggle: () => glide.toggleGlider(),
  water: ({ level }) => (floodState.waterLevel = level),
  winter: ({ share }) => (currentSky.win = share),
  hull: ({ at }) => (engine.riverFestivalState.shipState = { x: at[0], y: at[1], heading: at[2] }),
  bus: ({ at }) => engine.movingCars.push({ bus: 1, x: at[0], y: at[1], yaw: at[2] }),
  fence: ({ ends, top }) => {
    const tile = engine.tileIndexAt((ends[0] + ends[2]) / 2, (ends[1] + ends[3]) / 2);
    engine.collision.yardSegmentsByTile.set(tile, Float32Array.from([...ends, top]));
    engine.collision.wallSegmentsByTile.delete(tile);
  },
  tram: ({ plan }) => {
    tramPlan = plan;
    tramTime = 0;
    streetTrafficState.trams.length = 0;
    if (plan) streetTrafficState.trams.push(tramAt(plan, 0));
  },
  board: () => tram.boardTram(streetTrafficState.trams[0]),
  act: () => tram.doNearbyAction(),
  ride: ({ plan }) => {
    ridePlan = plan;
    rideTime = 0;
    ride.startRide(() => ridePlan && rideSpot(ridePlan, rideTime));
  },
  run: ({ frames, dt = 1 / 60, forward = 0, side = 0, fast, up, down, turn = 0, tilt = 0, every = 10 }, record) => {
    for (let frame = 1; frame <= frames; frame++) {
      const keys: Record<string, number> = {};
      if (forward) keys[KEYS.forward[forward > 0 ? 0 : 1]] = 1;
      if (side) keys[KEYS.side[side > 0 ? 0 : 1]] = 1;
      Object.assign(keys, { ShiftLeft: +!!fast, Space: +!!up, KeyC: +!!down });
      placementState.pressedKeys = keys;
      clock += dt * 1000;
      sea.time = clock / 1000;
      player.yaw += turn;
      player.pitch += tilt;
      rideTime += dt;
      engine.movePlayer(dt);
      if (tramPlan) {
        tramTime += dt;
        Object.assign(streetTrafficState.trams[0] ?? {}, tramAt(tramPlan, tramTime), { in: streetTrafficState.trams[0]?.in });
      }
      tram.stepTramRide();
      camera(dt);
      if (frame % every == 0 || frame == frames) record();
    }
  },
};

const perform = ({ name, tiles: hasTiles, bare = [], legs: wanted, steps }: Scenario) => {
  const kept = [...tiles];
  if (!hasTiles) tiles.clear();
  for (const tile of bare) if (!tiles.has(tile)) tiles.set(tile, { originX: 0, originY: 0 });
  startOver();
  Object.assign(legs, wanted);
  const trace: unknown[] = [];
  const record = () => trace.push(state());
  for (const step of steps) {
    ACTIONS[step.do](step, record);
    if (step.do != 'run') record();
  }
  tiles.clear();
  for (const [key, tile] of kept) tiles.set(key, tile);
  return { name, tiles: !!hasTiles, bare, legs: { ...legs }, steps, trace };
};

/** крыша под ногами: первое место плитки, вокруг которого хватает ровного */
const roofSpot = (tileIndex: number, lowest: number): number[] => {
  const { originX, originY } = tiles.get(tileIndex);
  const at = (x: number, y: number) => roof.roofWalker.surfaceHeight(x, y, 1);
  for (let y = originY + 20; y < originY + 480; y += 3)
    for (let x = originX + 20; x < originX + 480; x += 3) {
      const height = at(x, y);
      const isWide = [[5, 0], [-5, 0], [0, 5], [0, -5]].every(([dx, dy]) => Math.abs(at(x + dx, y + dy) - height) < 2);
      if (height > lowest && isWide) return [x, y, height];
    }
  throw new Error(`на плитке ${tileIndex} нет крыши выше ${lowest}`);
};

const run = (frames: number, keys: Record<string, unknown> = {}): Step => ({ do: 'run', frames, ...keys });
const dice = createDice(77);
const pick = <Item>(items: readonly Item[]) => items[dice.below(items.length)];
const wander = (count: number, keys: Record<string, unknown> = {}): Step[] =>
  Array.from({ length: count }, () =>
    run(10 + dice.below(60), {
      forward: pick([1, 1, 1, 0, -1]), side: pick([0, 0, 1, -1]), fast: dice.below(2), up: +(dice.below(5) == 0),
      turn: dice.between(-0.03, 0.03), dt: pick([1 / 60, 1 / 60, 1 / 120, 1 / 30, 0.05]), ...keys,
    }));
const walkableRoads = city.roads.filter((road: { roadClass: number; points: number[] }) => road.roadClass < 5 && Math.abs(road.points[0]) < 5000 && Math.abs(road.points[1]) < 5000);
const streetPoint = (): Point => {
  const { points } = pick(walkableRoads) as { points: number[] };
  const at = dice.below(points.length / 2) * 2;
  return [points[at], points[at + 1]];
};
const bridges = city.roads.filter((road: { isBridge: boolean; points: number[]; nameIndex: number }) => road.isBridge && road.points.length > 2 && city.names[road.nameIndex - 1] != 'Дворцовый мост');

roof.startRoofWalker();
const highRoof = roofSpot(2235, 12);
const quayRoof = roofSpot(2429, 6);
const quayStairs = tiles.get(2429).waterStairs as Float32Array;
const [stairsX, stairsY, outX, outY] = [tiles.get(2429).originX + quayStairs[0], tiles.get(2429).originY - quayStairs[1], quayStairs[2], quayStairs[3]];
const parapet = tiles.get(2429).parapets as Float32Array;
const NEVA: Point = [-200, 700];
const fenceStep = (top: number): Step[] => [
  { do: 'fence', ends: [244, -1299, 264, -1299], top },
  { do: 'set', at: [254, -1304], ground: 0.15, eyes: 1.87, yaw: 0, air: false },
  run(60, { forward: 1, fast: 1, every: 3 }), run(4, { forward: 1, fast: 1, up: 1, every: 1 }), run(60, { forward: 1, fast: 1, every: 3 }),
];

const tilesAround = (x: number, y: number) =>
  Array.from({ length: 49 }, (_, index) => engine.tileIndexAt(x + ((index % 7) - 3) * 500, y + (Math.floor(index / 7) - 3) * 500));

const scenarios: Scenario[] = [
  { name: 'ходьба, бег и прыжок', steps: [{ do: 'place', at: [52, -60], yaw: 318 }, run(60, { forward: 1, every: 2 }), run(80, { forward: 1, fast: 1, turn: 0.01 }), run(50, { forward: 1, fast: 1, up: 1, every: 2 }), run(50, { side: -1 }), run(60, { forward: -1, side: 1 }), run(40)] },
  { name: 'тяжёлые ноги', legs: { walkSpeed: 0.8, pace: 0.55, lowered: 0.62, boost: 1.3, slides: true }, steps: [{ do: 'place', at: [588, -425], yaw: 333 }, ...wander(14, { up: 1 }), ...wander(6)] },
  ...Array.from({ length: 14 }, (_, index) => ({ name: `улица ${index + 1}`, steps: [{ do: 'place', at: streetPoint(), yaw: dice.below(360) }, ...wander(12)] })),
  ...Array.from({ length: 8 }, (_, index) => {
    const { points } = pick(bridges) as { points: number[] };
    return { name: `мост ${index + 1}`, steps: [{ do: 'place', at: [points[0], points[1]], yaw: (Math.atan2(points[2] - points[0], points[3] - points[1]) * 180) / Math.PI }, ...wander(6, { forward: 1, side: 0, turn: 0 }), ...wander(4)] };
  }),
  ...[0.55, 1.05, 1.35, 1.85].map((top) => ({ name: `ограда ${top}`, steps: fenceStep(top) })),
  { name: 'лёд и подъём', tiles: true, steps: [
    { do: 'winter', share: 1 }, { do: 'set', at: [stairsX + outX * 6, stairsY + outY * 6], ground: -2.15, eyes: -0.43, yaw: 0, air: false },
    run(40, { forward: 1, side: 1 }), run(80, { forward: 1, fast: 1, turn: 0.02 }), run(60), run(30, { forward: -1, up: 1 }), run(200, { forward: 1, turn: 0.03 }),
  ] },
  { name: 'лёд посреди реки', steps: [{ do: 'winter', share: 1 }, { do: 'set', at: NEVA, ground: -2.15, eyes: -0.43, yaw: 1, air: false }, ...wander(14)] },
  { name: 'лёд у набережной', tiles: true, steps: [
    { do: 'winter', share: 1 }, { do: 'set', at: [tiles.get(2429).originX + parapet[0] + outX * 5, tiles.get(2429).originY - parapet[1] + outY * 5], ground: -2.15, eyes: -0.43, yaw: Math.atan2(-outX, -outY), air: false },
    run(90, { forward: 1, every: 5 }), run(5, { forward: 1, up: 1, every: 1 }), run(120, { forward: 1, every: 5 }),
  ] },
  { name: 'плавание и спуск', tiles: true, steps: [
    { do: 'set', at: [stairsX + outX * 9, stairsY + outY * 9], ground: -30, eyes: 3, yaw: Math.atan2(-outX, -outY), air: true },
    run(90, { every: 5 }), run(60, { side: 1, every: 5 }), run(60, { side: -1, fast: 1, every: 5 }), run(260, { forward: 1, every: 5 }), run(5, { up: 1 }), run(200, { forward: 1, every: 5 }),
  ] },
  { name: 'плавание посреди реки', steps: [{ do: 'set', at: NEVA, ground: -30, eyes: 6, yaw: 2, air: true }, { do: 'hull', at: [-170, 705, 0.4] }, run(60), ...wander(12)] },
  { name: 'крыша', tiles: true, steps: [{ do: 'roof', at: highRoof }, ...wander(24)] },
  { name: 'крыша и прыжок вниз', tiles: true, steps: [{ do: 'roof', at: quayRoof }, run(120, { forward: 1, fast: 1, every: 5 }), run(60, { forward: 1, fast: 1, up: 1, every: 5 }), run(300, { forward: 1, fast: 1, up: 1, every: 5 })] },
  { name: 'с крыши кнопкой', tiles: true, steps: [{ do: 'roof', at: highRoof }, run(20, { up: 1 }), { do: 'act' }, run(30, { forward: 1 })] },
  { name: 'колоннада', steps: [{ do: 'place', at: [-436, -712], yaw: 329 }, { do: 'colonnade' }, { do: 'arrive' }, run(200, { forward: 1, fast: 1, turn: 0.01 }), run(100, { side: 1 }), run(100, { side: -1, forward: -1 }), { do: 'act' }, run(40, { forward: 1 })] },
  { name: 'свободный полёт', steps: [{ do: 'place', at: [660, 42], yaw: 48 }, { do: 'mode', mode: 'fly' }, run(60, { up: 1 }), run(200, { forward: 1, fast: 1, tilt: 0.002, turn: 0.004 }), run(100, { side: 1, down: 1 }), run(200, { down: 1 }), { do: 'mode', mode: 'walk' }, run(30, { forward: 1 })] },
  { name: 'за краем города', steps: [{ do: 'place', at: [-15500, 0], yaw: 270, height: 80 }, run(400, { forward: 1, fast: 1, dt: 0.05 }), run(100, { forward: -1, fast: 1, dt: 0.05 })] },
  { name: 'параплан с высоты', bare: tilesAround(-1200, 400), steps: [
    { do: 'place', at: [-1200, 400], yaw: 90 }, { do: 'glide', start: { x: -1200, y: 400, height: 220, yaw: 1.2, speed: 30, sink: 4, isOpen: false } },
    run(60, { forward: 1, every: 5 }), { do: 'toggle' }, run(120, { side: 1 }), run(200, { side: -1, forward: 1, turn: 0.002 }), { do: 'toggle' }, run(40, { forward: -1 }), run(1800, { dt: 1 / 30, every: 20 }), run(60, { forward: 1, every: 5 }),
  ] },
  { name: 'параплан в воду', bare: tilesAround(-200, 700), steps: [{ do: 'glide', start: { x: -200, y: 700, height: 60, yaw: 0.5 } }, run(900, { side: 1, dt: 1 / 30, every: 10 }), run(60, { forward: 1 })] },
  { name: 'параплан на лёд', bare: tilesAround(-200, 700), steps: [{ do: 'winter', share: 1 }, { do: 'glide', start: { x: -200, y: 700, height: 40, yaw: 0.5 } }, run(700, { side: 1, dt: 1 / 30, every: 10 }), run(60, { forward: 1 })] },
  ...[0, 1, 2, 3].map((index) => ({ name: `параплан над крышами ${index + 1}`, tiles: true, bare: tilesAround(-2250, 250), steps: [
    { do: 'glide', start: { x: -2250 + index * 40, y: 250 - index * 30, height: 60 + index * 15, yaw: index * 1.5 } },
    ...Array.from({ length: 30 }, () => run(30, { side: pick([0, 1, -1]), forward: pick([0, 1, -1]), dt: pick([1 / 60, 1 / 30]) })), run(600, { side: 1, dt: 1 / 30 }), run(60, { forward: 1 }),
  ] })),
  { name: 'прыжок с крыши под купол', tiles: true, steps: [
    { do: 'roof', at: highRoof }, { do: 'open' }, run(90, { forward: 1, fast: 1, up: 1, every: 5 }), { do: 'set', at: [-2250, 250], ground: 0.15, eyes: 70, yaw: 1, air: true }, { do: 'open' }, run(20, { every: 2 }), { do: 'open' }, run(600, { side: -1, dt: 1 / 30 }),
  ] },
  { name: 'катер', steps: [
    { do: 'place', at: [-440, 520], yaw: 240 }, { do: 'mode', mode: 'boat' }, { do: 'arrive' }, run(120, { forward: 1, every: 5 }), run(200, { forward: 1, fast: 1, side: 1 }), run(600, { forward: 1, fast: 1 }), run(300, { forward: 1, side: -1 }), run(100, { forward: -1, side: 1 }), { do: 'mode', mode: 'walk' }, run(40, { forward: 1 }),
  ] },
  { name: 'катер у берега', steps: [{ do: 'place', at: [521.6, -779], yaw: 325 }, { do: 'mode', mode: 'boat' }, { do: 'arrive' }, ...Array.from({ length: 14 }, () => run(100, { forward: pick([1, 1, 1, -1]), side: pick([0, 1, -1]), fast: dice.below(2), dt: pick([1 / 60, 1 / 30]) }))] },
  { name: 'катер и корабль', steps: [{ do: 'place', at: [-440, 520], yaw: 240 }, { do: 'set', at: NEVA, ground: -2, eyes: -0.3, yaw: 0, air: false }, { do: 'mode', mode: 'boat' }, { do: 'arrive' }, { do: 'hull', at: [-200, 745, 1.2] }, run(300, { forward: 1, fast: 1, every: 5 }), run(200, { forward: 1, side: 1, every: 5 })] },
  { name: 'наводнение', steps: [
    { do: 'place', at: [588, -425], yaw: 333 }, { do: 'water', level: 2.01 }, { do: 'mode', mode: 'walk' }, { do: 'bus', at: [600, -400, 1] }, run(300, { forward: 1, every: 5 }), { do: 'mode', mode: 'car' }, run(300, { forward: 1, side: 1, fast: 1 }), { do: 'mode', mode: 'fly' }, run(30, { up: 1 }), { do: 'mode', mode: 'walk' }, run(60, { forward: 1 }),
  ] },
  { name: 'трамвай', steps: [
    { do: 'place', at: [1116, 150], yaw: 0 }, { do: 'tram', plan: { x: 1116, y: 150, yaw: 0.3, speed: 5, turn: 0.02 } }, { do: 'board' }, run(120, { every: 5 }), run(60, { forward: -1, fast: 1 }), run(60, { side: 1 }), run(60, { forward: 1, turn: 0.02 }), { do: 'act' }, run(60, { forward: 1 }),
  ] },
  { name: 'выход в дверь', steps: [
    { do: 'place', at: [1116, 150], yaw: 0 }, { do: 'tram', plan: { x: 1116, y: 150, yaw: 0.3, doors: 1 } }, { do: 'board' }, run(112, { forward: -1, every: 5 }), run(90, { side: 1, every: 5 }), run(60, { forward: 1, side: 1, every: 5 }), { do: 'set', at: [1116 + Math.sin(0.3) * 1.9 + Math.cos(0.3) * 4, 150 + Math.cos(0.3) * 1.9 - Math.sin(0.3) * 4], ground: 0.15, eyes: 1.87, yaw: 0.3 - Math.PI / 2, air: false }, run(90, { forward: 1, every: 5 }), run(60, { forward: 1, side: 1 }),
  ] },
  { name: 'трамвай ушёл', steps: [{ do: 'place', at: [1116, 150], yaw: 0 }, { do: 'tram', plan: { x: 1116, y: 150, yaw: 0.3, speed: 8 } }, { do: 'board' }, run(60), { do: 'tram', plan: null }, run(30)] },
  { name: 'самолёт', steps: [
    { do: 'place', at: [0, 0], yaw: 0 }, { do: 'ride', plan: { x: -500, y: 100, height: 300, speed: 60, climb: 2, distance: 14, up: 4 } }, run(200, { turn: 0.01, tilt: -0.001 }), run(100, { dt: 0.05 }),
    { do: 'glide', start: { x: -200, y: 100, height: 300, yaw: 1, isOpen: false } }, run(300, { forward: 1, dt: 1 / 30 }),
  ] },
  { name: 'низкий самолёт', steps: [{ do: 'place', at: [0, 0], yaw: 0 }, { do: 'ride', plan: { x: 588, y: -425, height: 6, speed: 3, climb: 0 } }, run(300, { turn: 0.03, every: 5 })] },
  { name: 'места', steps: [
    ...Array.from({ length: 60 }, () => ({ do: 'place', at: [dice.between(-6000, 6000), dice.between(-6000, 6000)], yaw: dice.below(360) })),
    ...Array.from({ length: 30 }, () => ({ do: 'place', at: streetPoint(), yaw: dice.below(360) })),
    ...[[588, -425, 333], [660, 42, 48], [-28, 1188, 38], [520, -428, 196]].map(([x, y, yaw]) => ({ do: 'place', at: [x, y], yaw })),
    { do: 'place', at: [100, 100], yaw: 30, height: 55 },
  ] },
];

const passes = scenarios.map(perform);
/** поиск места для катера и для сценки */
tiles.clear();
startOver();
const boatSpots = Array.from({ length: 24 }, (_, index) => {
  const at = streetPoint();
  const yaw = dice.between(-3, 3);
  floodState.waterLevel = index % 4 == 3 ? 2.01 : -2.2;
  Object.assign(player, { x: at[0], y: at[1], g: 0.15, yaw });
  return { at, yaw, isFlooded: index % 4 == 3, found: boat.findBoatSpot() };
});
floodState.waterLevel = -2.2;
const clearSpots = Array.from({ length: 30 }, () => {
  const [at, radius] = [streetPoint(), pick([2, 4, 8])];
  return { at, radius, found: engine.findClearSpot(...at, radius) };
});
const folder = new URL('../crates/world/tests/player/', import.meta.url);
writeFileSync(new URL('passes.json', folder), JSON.stringify({ tiles: HOME_TILES, passes, boatSpots, clearSpots }));
console.log(passes.map(({ name, trace }) => `${name}: ${trace.length}, ${(trace.at(-1) as { mode: string }).mode}`).join('\n'));
process.exit();
