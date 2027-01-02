/** Снимает, что старая игра слышит и находит вокруг игрока: node --import ./client/scripts/wgsl-hook.ts game/tools/surroundings-reference.ts */
import { readFileSync, writeFileSync } from 'node:fs';
import { decodeCity } from '../../client/src/engine/shared/city/decode.ts';
import { CITY_MIN_X, CITY_MIN_Y, tileIndexAt } from '../../client/src/engine/shared/city/grid.ts';
import { createDice, createDigest } from './lib/digest.ts';
import { standIn } from './lib/stand-ins.ts';

const client = new URL('../../client/', import.meta.url);
const pack = new Uint8Array(Buffer.concat(['data/city.bin', 'data/roads/routes.json'].map((file) => readFileSync(new URL(file, client)))));
const city = decodeCity(pack, false);

const nothing = () => {};
const player = { x: 0, y: 0, yaw: 0, g: 0, eyeHeight: 1.87 };
const placementState = { playerMode: 'walk' };
const tiles = new Map();
const tileStreaming = { tiles, tileStreamingState: { city } };
const movingCars: object[] = [];
const standingCars: object[] = [];
const streetTrafficState = { trams: [] as object[] };
const currentSky = { win: 0, night: 0 };
const floodState = { waterLevel: -2.2 };
const tramModeState = { actionText: '', tramNearby: null as null | { id: number } };
const metroModeState = { metroNearby: null as null | string, metro: { prep: nothing } };
const roofModeState = { isNearColonnade: false };
const propGeometriesState = { instanceOrigin: [0, 0] };
const placement = { placePlayer: nothing, placementState, player, setPlayerMode: nothing, flyVelocity: { length: () => 0 } };
const element = { classList: { toggle: nothing, remove: nothing }, replaceChildren: nothing };
Object.assign(globalThis, { matchMedia: () => ({ matches: true }), document: { createElement: () => ({}) } });

standIn('city/ground-height.ts', {
  '../boot/page-context.ts': { queryElement: nothing },
  '../tiles/tile-streaming.ts': tileStreaming,
  '../player/placement.ts': placement,
  '../ui/hud.ts': { showToast: nothing },
  '../render/street-lights.ts': { streetLightsState: {}, towerLightSpots: [] },
  '../places/river-festival.ts': { launchShip: nothing, riverFestivalState: {} },
});
standIn('surroundings/sound-levels.ts', {
  '../../tiles/tile-streaming.ts': tileStreaming,
  '../../water/flood.ts': { floodState },
  '../placement.ts': placement,
});
standIn('surroundings/sound-pan.ts', { '../placement.ts': placement });
standIn('surroundings/street-sound.ts', {
  '../../traffic/street-traffic.ts': { movingCars, standingCars, streetTrafficState },
  '../../render/renderer.ts': { isMobile: false },
  '../../ui/hud.ts': { showToast: nothing },
  '../../weather/day-state.ts': { currentSky, weather: { pour: 0.4 } },
  '../boat-mode.ts': { boatModeState: {} },
  '../placement.ts': placement,
});
standIn('surroundings/gulls.ts', {
  '../../props/prop-geometries.ts': { propGeometriesState },
  '../../weather/day-state.ts': { currentSky },
  '../placement.ts': placement,
});
standIn('surroundings/action-buttons.ts', {
  '../../../../game.ts': { hooks: { allows: () => true } },
  '../../boot/page-context.ts': { queryElement: () => element },
  '../../boot/enter-city.ts': { enterCityState: {} },
  '../../render/shader-queue.ts': { urgentShadersLeft: () => 0 },
  '../../tiles/tile-streaming.ts': tileStreaming,
  '../../traffic/street-traffic.ts': { streetTrafficState },
  '../../water/flood.ts': { floodState },
  '../metro-mode.ts': { metroModeState },
  '../placement.ts': placement,
  '../roof-mode.ts': { isaacCenter: [-538.5, -552.3], roofModeState },
  '../tram-mode.ts': { tramModeState },
});
standIn('player/collision.ts', {
  '../../../game.ts': { hooks: { crash: { block: nothing } } },
  '../people/tram-passengers.ts': { TRAM_DOOR_Z: [-3.3, 1.9] },
  '../tiles/tile-streaming.ts': { detailTiles: new Map(), ...tileStreaming },
  '../traffic/street-traffic.ts': { streetTrafficState },
  './placement.ts': placement,
  '../water/flood.ts': { floodState },
  './tram-mode.ts': { boardTram: nothing, salonPosition: [0, 0] },
});
/** крышу считает другой ящик, здесь она выдуманная: зависит только от места */
const roofAt = (x: number, y: number) => (Math.abs(Math.floor(x / 6) + Math.floor(y / 6)) % 3 ? 4 + (Math.abs(Math.floor(x)) % 23) : -1);
standIn('player/solid-top.ts', {
  '../tiles/tile-streaming.ts': tileStreaming,
  '../water/flood.ts': { floodState },
  './roof-mode.ts': { roofWalker: { surfaceHeight: roofAt } },
});
const { tilesAlongRoad } = await import('../../client/src/engine/page/boot/startup/road-tiles.ts');
const { roadsByTile, elevatedRoadsByTile } = await import('../../client/src/engine/page/city/ground-height.ts');
const { measureSoundLevels } = await import('../../client/src/engine/page/player/surroundings/sound-levels.ts');
const { updateStreetSound } = await import('../../client/src/engine/page/player/surroundings/street-sound.ts');
const { createGulls, moveGulls, drawGulls } = await import('../../client/src/engine/page/player/surroundings/gulls.ts');
const { offerNearbyActions } = await import('../../client/src/engine/page/player/surroundings/action-buttons.ts');

const { collisionState } = await import('../../client/src/engine/page/player/collision.ts');
const { surfaceAt, isSolidAt } = await import('../../client/src/engine/page/player/solid-top.ts');

for (const road of city.roads) {
  for (const tile of tilesAlongRoad(road.points)) {
    for (const [index, isHere] of [[roadsByTile, true], [elevatedRoadsByTile, road.isBridge || road.z]] as const) {
      if (!isHere) continue;
      if (!index.has(tile)) index.set(tile, []);
      index.get(tile)!.push(road);
    }
  }
}

const prints: Record<string, string> = {};
const counts: Record<string, number> = {};
const record = (name: string, run: (digest: ReturnType<typeof createDigest>) => number) => {
  const digest = createDigest();
  counts[name] = run(digest);
  prints[name] = digest.hex;
};

const dice = createDice(17);
/** настоящие деревья едут с плитками, здесь выдуманные: каждая вторая плитка, 1500 штук */
for (let tile = 0; tile < 65 * 65; tile += 2) {
  const column = tile % 65;
  const row = (tile - column) / 65;
  const trees = new Float32Array(3000).map(() => dice.between(0, 500));
  tiles.set(tile, { originX: CITY_MIN_X + column * 500, originY: CITY_MIN_Y + row * 500 + 500, trees });
}
record('levels', (digest) => {
  let green = 0;
  for (let i = 0; i < 20000; i++) {
    const road = city.roads[dice.below(city.roads.length)].points;
    const at = dice.below(road.length / 2) * 2;
    Object.assign(player, { x: road[at] + dice.between(-90, 90), y: road[at + 1] + dice.between(-90, 90) });
    floodState.waterLevel = i % 50 ? -2.2 : 0.5;
    const levels = { water: 0, green: 0, road: 0, fort: 0, measureDelay: 0 };
    measureSoundLevels(levels);
    green += +(levels.green > 0);
    digest.numbers([levels.water, levels.green, levels.road, levels.fort]);
  }
  return green;
});
floodState.waterLevel = -2.2;

record('traffic', (digest) => {
  let heard = 0;
  for (let i = 0; i < 3000; i++) {
    Object.assign(player, { x: dice.between(-20, 20), y: dice.between(-20, 20), yaw: dice.between(-4, 4) });
    movingCars.length = standingCars.length = 0;
    const place = () => ({ x: dice.between(-110, 110), y: dice.between(-110, 110), speed: dice.between(0, 20) });
    for (let id = 0; id < 12; id++) movingCars.push({ id, ...place(), bus: dice.below(2) });
    const citySound = {
      drive({ cars }: { cars: { car: { id: number }; distance: number; speed: number; pan: number; isBig: boolean }[] }) {
        heard += cars.length;
        for (const { car, distance, speed, pan, isBig } of cars) digest.numbers([car.id, distance, speed, pan, +isBig]);
      },
      update: nothing,
    };
    updateStreetSound(citySound as never, {} as never, 0.1);
  }
  return heard;
});

record('gulls', (digest) => {
  const gulls = createGulls();
  const lanes = { iA: [] as number[][], iB: [] as number[][] };
  const lane = (rows: number[][]) => ({ setXYZW: (_: number, ...row: number[]) => rows.push(row.map(Math.fround)) });
  const mesh = { geometry: { attributes: { iA: lane(lanes.iA), iB: lane(lanes.iB) } }, userData: { originUniform: { value: { set: nothing } } } };
  let now = 0;
  Object.assign(globalThis.performance, { now: () => now });
  Math.random = dice.unit;
  propGeometriesState.instanceOrigin = [300, -200];
  let drawn = 0;
  for (let i = 0; i < 600; i++) {
    now += 16;
    Object.assign(player, { x: i * 3, y: -i });
    currentSky.win = i > 400 && i < 450 ? 1 : 0;
    moveGulls(gulls, 0.016, i % 100 < 30 ? 0.05 : 0.5);
    lanes.iA.length = lanes.iB.length = 0;
    drawGulls(gulls, mesh as never);
    drawn += lanes.iA.length;
    for (const [j, row] of lanes.iA.entries()) digest.numbers([...row, ...lanes.iB[j]]);
  }
  return drawn;
});

record('nearby', (digest) => {
  let found = 0;
  const entrances = city.streetNodes.filter((node: number[]) => node[0] == 4);
  for (let i = 0; i < 6000; i++) {
    const near = i % 3 ? entrances[dice.below(entrances.length)].slice(1) : [-538.5, -552.3];
    const reach = i % 3 ? 45 : 250;
    Object.assign(player, { x: near[0] + dice.between(-reach, reach), y: near[1] + dice.between(-reach, reach) });
    placementState.playerMode = ['walk', 'walk', 'walk', 'walk', 'roof', 'tram', 'top', 'car'][dice.below(8)];
    offerNearbyActions();
    found += +!!(tramModeState.actionText || metroModeState.metroNearby);
    digest.text(tramModeState.actionText).text(metroModeState.metroNearby ?? '');
  }
  return found;
});
/** памятник: плита над клетками от -400 до 400 */
const slab = { positions: [-400, 20, 400, 0, 400, 55, 400, 0, 400, 20, -400, 0, -400, 30, -400, 0], indices: [0, 1, 2, 0, 2, 3] };
const { createTopsCollector } = await import('../../client/src/engine/shared/landmarks/tops.ts');
const collector = createTopsCollector();
collector.add(slab);
collisionState.landmarkTops.add(collector.pack());
const kinds = ['ground', 'water', 'roof', 'sight', 'loading'];
record('tops', (digest) => {
  let solid = 0;
  for (let i = 0; i < 30000; i++) {
    const [x, y] = [dice.between(-1500, 1500), dice.between(-1500, 1500)];
    const height = i % 10 ? dice.between(0, 60) : dice.between(150, 200);
    floodState.waterLevel = i % 7 ? -2.2 : 1.2;
    const surface = surfaceAt(x, y, height);
    const isSolid = +isSolidAt(x, y, height);
    solid += isSolid;
    digest.numbers([surface.height, kinds.indexOf(surface.kind), isSolid]);
  }
  return solid;
});
writeFileSync(new URL('../crates/world/tests/physics/surroundings.json', import.meta.url), `${JSON.stringify({ prints, counts }, null, 1)}\n`);
console.log(counts, prints);
