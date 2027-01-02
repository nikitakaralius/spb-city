/** Снимает отпечатки подгрузки города: node --import ./client/scripts/wgsl-hook.ts game/tools/town-reference.ts. Кладёт в crates/world/tests/town.json. */
import { writeFileSync } from 'node:fs';
import { createDice, createDigest } from './lib/digest.ts';
import { game, load, refresh } from './lib/game-stubs.ts';

const prints: Record<string, string | number> = {};
const globals = globalThis as any;
let clock = 0;
/** каждый взгляд на часы стоит времени: так видно, кто сколько раз смотрел */
const TICK = 0.3;
Object.defineProperty(globals, 'performance', { value: { now: () => (clock += TICK) }, configurable: true });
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

writeFileSync(new URL('../crates/world/tests/town.json', import.meta.url), `${JSON.stringify(prints, null, 2)}\n`);
console.log(prints);
