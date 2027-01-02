/** Снимает отпечатки подгрузки города: node --import ./client/scripts/wgsl-hook.ts game/tools/town-reference.ts. Кладёт в crates/world/tests/town.json. */
import { readFileSync, writeFileSync } from 'node:fs';
import { startWorker } from '../../client/scripts/worker-in-node.ts';
import { packedMetroData } from '../../client/src/engine/page/traffic/metro.ts';
import { createDice, createDigest } from './lib/digest.ts';
import { game, load, refresh } from './lib/game-stubs.ts';
import { models } from './lib/prop-models.ts';

const prints: Record<string, string | number> = {};
const globals = globalThis as any;
let clock = 0;
/** каждый взгляд на часы стоит времени: так видно, кто сколько раз смотрел */
let tick = 0.3;
Object.defineProperty(globals, 'performance', { value: { now: () => (clock += tick) }, configurable: true });
Object.defineProperty(globals, 'navigator', { value: { deviceMemory: 8 }, configurable: true });

type Dice = ReturnType<typeof createDice>;

const MODES = ['intro', 'walk', 'fly', 'boat', 'car', 'tram', 'top', 'roof', 'sub', 'plane', 'glide'];

const player = { x: 0, y: 0, eyeHeight: 1.7 };
const placementState = { playerMode: 'walk', pendingJump: null as object | null };
const quality = { r: 1, weak: false, mid: false, hold: false };
const qualityLevelState = { economyLevel: 0 };
const gs = { dist: 1, refl: 0 };
const enterCityState = { isWorldReady: false };
let landmarkWorker: object | null = null;
Object.assign(game, {
  player,
  placementState,
  quality,
  qualityLevelState,
  gs,
  enterCityState,
  isVeilUp: false,
  isMobile: false,
  qualityLevel: 2,
  requestedQuality: 2,
  landmarkLodState: { currentLandmarkWorker: () => landmarkWorker },
  isLightDesktop: () => !game.isMobile && (game.qualityLevel as number) < 2 && (!!game.isIntegratedGpu || qualityLevelState.economyLevel > 0),
});

/** Новое устройство и новые настройки. Порядок бросков тот же, что в `tests/town/kit.rs`. */
const shuffleDevice = (dice: Dice) => {
  const requested = dice.below(4);
  game.isMobile = dice.below(3) === 0;
  game.isIntegratedGpu = dice.below(3) === 0 && !game.isMobile;
  game.requestedQuality = requested;
  game.qualityLevel = Math.min(requested, 2);
  qualityLevelState.economyLevel = dice.below(3) === 0 ? 1 : 0;
  quality.weak = dice.below(3) === 0;
  quality.mid = dice.below(3) === 0;
  quality.r = [1, 0.8, 0.62, 0.45][dice.below(4)];
  gs.dist = [0.5, 0.8, 1, 1.2][dice.below(4)];
  (navigator as any).deviceMemory = dice.below(2) ? 8 : 4;
};

/** Игрок идёт, летит, прыгает на другой конец города. */
const movePlayer = (dice: Dice, heading: { angle: number; speed: number }) => {
  if (dice.below(60) === 0) {
    Object.assign(heading, { angle: dice.between(0, 6.28), speed: [0, 1.5, 15, 60, 200][dice.below(5)] });
    placementState.playerMode = MODES[dice.below(MODES.length)];
    player.eyeHeight = [1.7, 20, 90, 200, 400][dice.below(5)];
  }
  if (dice.below(400) === 0) Object.assign(player, { x: dice.between(-14000, 17000), y: dice.between(-16000, 16000) });
  const elapsed = dice.below(300) === 0 ? 3000 : dice.between(8, 60);
  clock += elapsed;
  player.x += Math.cos(heading.angle) * heading.speed * (elapsed / 1000);
  player.y += Math.sin(heading.angle) * heading.speed * (elapsed / 1000);
  player.eyeHeight = Math.max(1.7, player.eyeHeight + dice.between(-0.5, 0.5));
};

// очередь, срок жизни и дальность
{
  const dice = createDice(301);
  const print = createDigest();
  const dropped: number[] = [];
  game.dropTile = (map: Map<number, unknown>, tile: number) => {
    map.delete(tile);
    dropped.push(tile);
  };
  const { pendingTileJobs } = await import('../../client/src/engine/shared/tiles/tile-streaming.ts');
  const streaming = await load('page/tiles/tile-streaming.ts', 'queue', ['page/tiles/streaming-priority.ts', 'page/player/air-modes.ts']);
  const { tiles, detailTiles, idleWorkers, tileStreamingState } = streaming;
  let waiting = 0;
  tileStreamingState.queuedPayloadCount = () => 0;
  tileStreamingState.queuedPayloadCount.getCount = () => waiting;
  streaming.startTileStreaming();
  tileStreamingState.queuedPayloadCount.getCount = () => waiting;
  const started: { worker: object; tileIndex: number; kind: number }[] = [];
  const addWorker = () => {
    const worker = { pendingTasks: 0, postMessage: ({ tileIndex, kind }: { tileIndex: number; kind: number }) => started.push({ worker, tileIndex, kind }) };
    idleWorkers.push(worker);
  };
  for (let count = 0; count < 3; count++) addWorker();
  const heading = { angle: 0, speed: 0 };
  let orders = 0;
  for (let step = 0; step < 24000; step++) {
    if (step % 1500 === 0) shuffleDevice(dice);
    movePlayer(dice, heading);
    placementState.pendingJump = dice.below(20) === 0 ? {} : null;
    game.isVeilUp = dice.below(40) === 0;
    enterCityState.isWorldReady = dice.below(10) > 0;
    landmarkWorker = dice.below(3) === 0 ? {} : null;
    quality.hold = dice.below(50) === 0;
    waiting = dice.below(8) === 0 ? 2 : 0;
    refresh();
    if (dice.below(300) === 0) {
      const count = dice.below(3);
      const places = Array.from({ length: count }, () => [player.x + dice.between(-3000, 3000), player.y + dice.between(-3000, 3000), dice.between(500, 2200), 720, 0]);
      tileStreamingState.extraStreamCenters = places;
    }
    if (dice.below(500) === 0) {
      const count = dice.below(3);
      tileStreamingState.keptPlaces = Array.from({ length: count }, () => ({ x: player.x + dice.between(-3000, 3000), y: player.y + dice.between(-3000, 3000), height: dice.between(2, 400) }));
    }
    // готовые плитки: до трёх за шаг, в порядке заказа
    for (let count = dice.below(4); count > 0 && started.length; count--) {
      const { worker, tileIndex, kind } = started.shift()!;
      pendingTileJobs.delete(kind ? -tileIndex - 1 : tileIndex);
      (kind ? detailTiles : tiles).set(tileIndex, {});
      idleWorkers.push(worker);
    }
    const before = started.length;
    streaming.streamTiles();
    const jobs = started.slice(before).flatMap(({ tileIndex, kind }) => [tileIndex, kind]);
    orders += jobs.length / 2;
    print.numbers(jobs).numbers(dropped.splice(0)).numbers([streaming.missingTileCount, tiles.size, detailTiles.size]);
    if (step % 20 === 0) {
      const ready = [streaming.areTilesReady(player.x, player.y, 520, 250), streaming.areTilesReady(player.x, player.y, 1100, 400)];
      print.numbers([streaming.loadedDistance(), +ready[0], +ready[1]]);
    }
  }
  for (const [x, y, far, near] of [[0, 0, 900, 500], [-14800, 16200, 520, 250], [3000.5, -700, 380, 130]]) {
    print.numbers(streaming.tilesAround(x, y, far, near).flat());
  }
  Object.assign(prints, { queue: print.hex, orders });
}

// сборка плиток, видимость и уровни предметов
{
  tick = 0;
  const client = new URL('../../client/', import.meta.url);
  const read = (file: string) => readFileSync(new URL(file, client));
  const worker = await startWorker(client);
  const raw = new Uint8Array(Buffer.concat([read('data/city.bin'), read('data/roads/routes.json')])).buffer;
  worker.send({ ...JSON.parse(read('tests/engine/requests/city.json').toString()), raw, sub: packedMetroData });
  await worker.settle((answers) => answers.length > 0);
  const payloads: any[] = [];
  for (const tileIndex of [2362, 2427, 2428, 2429, 2492, 97, 2235, 3305]) {
    for (const kind of [0, 1]) {
      worker.send({ tileIndex, kind });
      const [answer] = await worker.settle((answers) => answers.length > 0);
      payloads.push(answer);
    }
  }
  const byteLength = (text: string) => Buffer.byteLength(text);
  const copyGeometry = (packed: any) => ({ attributes: { position: { count: packed.positions.length / 3 } }, index: null });
  const meshes: any[] = [];
  const material = (vertex: string, fragment: string, _: unknown, options: any = {}) => ({ vertex, fragment, defines: options.defines ?? '' });
  Object.assign(game, {
    meshes,
    tilesAwaitingUpload: [],
    makeUniform: (value: unknown) => ({ value }),
    withBoundingSphere: (geometry: any, x: number, y: number, z: number, radius: number) => Object.assign(geometry, { sphere: [x, y, z, radius] }),
    addMesh: (geometry: any, vertex: string, fragment: string, uniforms: any, defines = '', options: any = {}) => {
      const mesh = { geometry, options, userData: { on: true, mainMaterial: material(vertex, fragment, uniforms, { defines }) } };
      meshes.push(mesh);
      return mesh;
    },
    dropMesh: () => {},
    freeTexture: () => {},
    acquireMaterial: material,
    WET_GROUND_DEFINE: '#define LITE\n#define WETR\n',
    segmentBuilders: new Map(),
    wallSegmentsByTile: new Map(),
    yardSegmentsByTile: new Map(),
    propGeometries: models,
    propGeometry: copyGeometry,
    allPlaces: [],
    renderer: { initTexture: () => {} },
    frameStats: null,
    streetLightsState: {},
    walkersState: {},
    hudState: {},
    sharedUniforms: { uSsr: { value: 0 }, uPud: { value: 0.1 }, uWet: { value: 0 } },
    currentSky: { wet: 0, win: 0 },
    farShaderDistances: { buildings: 260 },
    updateLandmarkLevels: () => {},
    stepTowerLods: () => {},
    tileStreamingState: { treeField: { tile: () => {} } },
    isWeakAndLow: () => quality.weak && game.qualityLevel === 0,
  });
  const { sharedUniforms, currentSky, farShaderDistances } = game as any;
  player.eyeHeight = 1.7;
  gs.refl = 0;
  const dice = createDice(302);
  const built = createDigest();
  const seen = createDigest();
  const printMaterial = (print: any, one: any) => (one ? print.text(one.defines).numbers([byteLength(one.vertex), byteLength(one.fragment)]) : print.number(-1));
  const spread = (geometry: any, names: string[], count: number) => names.forEach((name) => seen.numbers(geometry.attributes[name].array.subarray(0, count * 4)));
  /** до какого расстояния сетку рисуют в отражение: у крыш это записано функцией */
  const mirrorReach = (info: any) => {
    if (!info.cut) return info.reflectionDistance ?? -1;
    const { z } = info;
    for (info.z = 0; info.cut('r'); ) info.z++;
    const reach = Math.min(info.z, info.reflectionDistance);
    info.z = z;
    return reach;
  };
  const printMesh = ({ geometry, options, userData: info }: any) => {
    printMaterial(built, info.mainMaterial);
    printMaterial(built, info.alternateMaterial);
    printMaterial(built, info.farMaterial);
    built.numbers([
      geometry.index?.count ?? -1,
      geometry.attributes.position?.count ?? -1,
      ...geometry.sphere,
      +!options.noShadow,
      +(options.refl !== false),
      +!!options.transparent,
      options.renderOrder ?? 0,
      mirrorReach(info),
      +!!info.isGround,
      +!!info.lod,
      info.drawEnd ?? -1,
      info.midRangeStart ?? -1,
      info.farRangeStart ?? -1,
      info.compactRange?.[1] ?? -1,
      info.top ?? -1,
    ]).numbers(info.blockStarts ?? []);
  };
  const printLook = (tile: any, isFull: boolean) => {
    seen.number(tile.meshes.length);
    for (const mesh of tile.meshes) {
      const { geometry, userData: info } = mesh;
      const count = geometry.instanceCount === undefined || geometry.instanceCount === Infinity ? -1 : geometry.instanceCount;
      seen.numbers([info.z, +!!info.on, +!!info.isMaterialSwapped, info.lastShadowCascade ?? -9, +!!info.skipsFarReflection, count, geometry.attributes.position?.count ?? -1]);
      seen.numbers(info.blockDetails ?? []);
      if (isFull && info.lod && info.on) spread(geometry, ['iA', 'iB'], count);
      if (isFull && tile.nearCornices?.mesh === mesh && count) spread(geometry, ['aE', 'aY', 'aC', 'aF'], count);
    }
  };
  let looks = 0;
  for (let round = 0; round < 14; round++) {
    const tiles = new Map<number, any>();
    const detailTiles = new Map<number, any>();
    shuffleDevice(dice);
    Object.assign(game, { tiles, detailTiles });
    refresh();
    const copy = `look${round}`;
    const also = ['page/tiles/visibility.ts', 'page/tiles/tile-assembly.ts', 'page/tiles/tile-assembly/kit.ts', 'page/tiles/tile-assembly/add-detail-tile.ts', 'page/render/near-cornices.ts', 'page/props/parapet-posts.ts', 'page/geometry/facade-trim.ts', 'page/city/spatial-queries.ts'];
    const { addTile } = await load('page/tiles/tile-assembly/add-tile.ts', copy, also);
    const { addDetailTile } = await load('page/tiles/tile-assembly/add-detail-tile.ts', copy, also);
    const visibility = await load('page/tiles/visibility.ts', copy, also);
    const assembly = await load('page/tiles/tile-assembly.ts', copy, also);
    assembly.startTileAssembly();
    refresh();
    if (dice.below(2)) assembly.upgradeWalls();
    for (const payload of payloads) {
      if (payload.kind && dice.below(4) === 0) continue;
      (payload.kind ? addDetailTile : addTile)(structuredClone(payload));
      const tile = (payload.kind ? detailTiles : tiles).get(payload.tileIndex);
      tile.isReady = dice.below(3) ? 1 : undefined;
      built.numbers([tile.meshes.length, ...tile.cullBox]);
      tile.meshes.forEach(printMesh);
      if (!payload.kind) {
        tile.solid.forEach((row: number[]) => built.numbers(row));
        built.numbers(tile.lamps).numbers(tile.waterStairs).numbers(tile.parapets);
      } else {
        built.numbers(tile.vases).numbers(tile.loose).numbers(tile.seat).numbers(tile.park).numbers(tile.facadeLights ?? []).numbers(tile.solidCells ?? []);
        for (const { w, points } of tile.yardPaths) built.number(w).numbers(points);
      }
    }
    const [home] = [...tiles.values()].slice(dice.below(tiles.size));
    Object.assign(player, { x: home.originX + dice.between(0, 500), y: home.originY + dice.between(0, 500) });
    const heading = { angle: 0, speed: 0 };
    let isLean = false;
    Object.assign(sharedUniforms.uPud, { value: 0.1 });
    farShaderDistances.buildings = 260;
    for (let step = 0; step < 220; step++) {
      if (dice.below(25) === 0) {
        Object.assign(heading, { angle: dice.between(0, 6.28), speed: [0, 1.5, 15, 60, 200][dice.below(5)] });
        player.eyeHeight = [1.7, 20, 35, 90, 200][dice.below(5)];
      }
      if (dice.below(40) === 0) Object.assign(player, { x: home.originX + dice.between(-900, 1400), y: home.originY + dice.between(-900, 1400) });
      const elapsed = dice.between(8, 60);
      clock += elapsed;
      player.x += Math.cos(heading.angle) * heading.speed * (elapsed / 1000);
      player.y += Math.sin(heading.angle) * heading.speed * (elapsed / 1000);
      player.eyeHeight = Math.max(1.7, player.eyeHeight + dice.between(-0.5, 0.5));
      if (dice.below(70) === 0) {
        game.requestedQuality = dice.below(4);
        game.qualityLevel = Math.min(game.requestedQuality as number, 2);
      }
      if (dice.below(50) === 0) sharedUniforms.uWet.value = [0, 0.003, 0.5][dice.below(3)];
      if (dice.below(50) === 0) Object.assign(currentSky, { wet: dice.unit(), win: dice.unit() });
      if (dice.below(50) === 0) gs.refl = dice.below(4);
      placementState.pendingJump = dice.below(20) === 0 ? {} : null;
      game.isVeilUp = dice.below(40) === 0;
      refresh();
      if (dice.below(60) === 0) assembly.upgradeWalls();
      if (dice.below(50) === 0) {
        for (const tile of [...tiles.values(), ...detailTiles.values()]) tile.isReady = 1;
        visibility.visibilityStateVisibility.sceneVersion++;
      }
      if (dice.below(60) === 0 && detailTiles.size) assembly.dropTile(detailTiles, [...detailTiles.keys()][dice.below(detailTiles.size)]);
      isLean = isLean ? game.qualityLevel === 0 : quality.weak && game.qualityLevel === 0;
      visibility.setLeanMode(isLean);
      const before = visibility.visibilityState;
      visibility.updateVisibility();
      const isNew = visibility.visibilityState !== before;
      looks += +isNew;
      seen.numbers([+isNew, sharedUniforms.uSsr.value, sharedUniforms.uPud.value, farShaderDistances.buildings]);
      if (!isNew) continue;
      for (const tile of [...tiles.values(), ...detailTiles.values()]) printLook(tile, step % 10 === 0);
    }
  }
  Object.assign(prints, { built: built.hex, seen: seen.hex, looks });
}

writeFileSync(new URL('../crates/world/tests/town.json', import.meta.url), `${JSON.stringify(prints, null, 2)}\n`);
console.log(prints);
process.exit();
