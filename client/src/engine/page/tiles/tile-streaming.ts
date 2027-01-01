import { vectorLength } from '../../shared/math/vector-length.ts';
import { CITY_MIN_X, CITY_MIN_Y, TILE_COLUMNS, TILE_ROWS, TILE_SIZE, tileIndexAt } from '../../shared/city/grid.ts';
import { quality } from '../boot/quality.ts';
import { gs } from '../ui/graphics-settings.ts';
import { createMotionTracker, viewDistanceForAltitude } from './streaming-priority.ts';
import { isMobile } from '../render/renderer.ts';
import { enterCityState, isVeilUp } from '../boot/enter-city.ts';
import { isLightDesktop, qualityLevel, qualityLevelState } from '../boot/quality-level.ts';
import { dropTile } from './tile-assembly.ts';
import { pendingTileJobs } from '../../shared/tiles/tile-streaming.ts';
import { isAirborne } from '../player/air-modes.ts';
import { placementState, player } from '../player/placement.ts';
import { landmarkLodState } from '../landmarks/landmark-lod.ts';
import type { City } from '../../shared/city/decode.ts';
import type { DetailTile, Tile } from './tile-assembly/kit.ts';
import type { createGreenery } from '../props/greenery.ts';

/** Поток, который строит плитки; считает взятые задания. */
export interface TileWorker extends Worker {
  pendingTasks: number;
}

/** номер плитки и 1, если нужна подробная */
export type TileJob = number[];

/** сколько плиток заказано и ещё не поставлено; getCount: сколько из них уже приехало */
export interface QueuedPayloadCount {
  (): number;
  getCount?(): number;
}

export type TreeField = ReturnType<typeof createGreenery>;

export interface KeptPlace {
  x: number;
  y: number;
  /** высота, с которой на место будут смотреть */
  height: number;
}

interface TileStreamingState {
  city: City;
  treeField: TreeField;
  /** x, y, дальность обычных и подробных плиток, прибавка к очереди */
  extraStreamCenters: number[][];
  /** места, которые скоро понадобятся: их плитки готовятся заранее и не выбрасываются */
  keptPlaces: KeptPlace[];
  queuedPayloadCount: QueuedPayloadCount;
}

export const tileStreamingState: TileStreamingState = {
  city: undefined!,
  treeField: undefined!,
  extraStreamCenters: [],
  keptPlaces: [],
  queuedPayloadCount: undefined!,
};

export const idleWorkers: TileWorker[] = [];

export const tiles = new Map<number, Tile>();

export const detailTiles = new Map<number, DetailTile>();

const tileCenterX = (tileIndex: number) => CITY_MIN_X + ((tileIndex % TILE_COLUMNS) + 0.5) * TILE_SIZE;

const tileCenterY = (tileIndex: number) => CITY_MIN_Y + (((tileIndex / TILE_COLUMNS) | 0) + 0.5) * TILE_SIZE;

const isFastFlight = () => isMobile && isAirborne(placementState.playerMode) && !!motionTracker && motionTracker.fast;

const detailRadius = (height = player.eyeHeight) =>
  height > 350 || isFastFlight()
    ? 0
    : isWeakAndLow()
      ? height > 45
        ? 0
        : 250
      : height > 120 || qualityLevel < 1
        ? 500
        : 720;

export const isWeakAndLow = () => quality.weak && !qualityLevel;

let motionTracker: ReturnType<typeof createMotionTracker>;

/** сначала то, что вокруг игрока */
const KEPT_PENALTY = 1;

let jobsBusySince = 0;

let nextJobNotBefore = 0;

/** убирает дальние плитки и просит у воркеров нужные */
/** Счётчики, которые живут на самой функции. */
interface StreamCounters {
  lastExtraCenters?: number[][] | null;
  callCount: number;
}

export function streamTiles() {
  (motionTracker ||= createMotionTracker(player)).step();
  if (!missingTileCount && (streamTiles as unknown as StreamCounters).lastExtraCenters === tileStreamingState.extraStreamCenters && ++(streamTiles as unknown as StreamCounters).callCount % 8) {
    return;
  }
  (streamTiles as unknown as StreamCounters).lastExtraCenters = tileStreamingState.extraStreamCenters;
  const centers = [
    [player.x, player.y, viewDistance(), detailRadius(), placementState.pendingJump && !isVeilUp ? 4000 : 0],
    ...tileStreamingState.extraStreamCenters,
    ...(isMobile || isWeakAndLow() ? [] : tileStreamingState.keptPlaces.map(({ x, y, height }) => [x, y, viewDistance(height), detailRadius(height), KEPT_PENALTY])),
  ];
  const deadline = performance.now() + (placementState.pendingJump || isVeilUp ? 1000000000 : 2);
  let ranOutOfTime = false;
  const hasTime = () => performance.now() < deadline || ((ranOutOfTime = true), false);
  for (const tileIndex of [...tiles.keys()]) {
    const x = tileCenterX(tileIndex);
    const y = tileCenterY(tileIndex);
    const margin = motionTracker.keep(x, y, qualityLevel ? 1800 : isMobile && isAirborne(placementState.playerMode) ? 450 : 900);
    if (centers.every((center) => vectorLength(x - center[0], y - center[1]) > center[2] + margin)) {
      if (!hasTime()) {
        break;
      }
      dropTile(tiles, tileIndex);
    }
  }
  for (const tileIndex of [...detailTiles.keys()]) {
    const x = tileCenterX(tileIndex);
    const y = tileCenterY(tileIndex);
    if (centers.every((center) => Math.max(Math.abs(x - center[0]), Math.abs(y - center[1])) > center[3] + (qualityLevel ? 400 : 260))) {
      if (!hasTime()) {
        break;
      }
      dropTile(detailTiles, tileIndex);
    }
  }
  if (ranOutOfTime) {
    (streamTiles as unknown as StreamCounters).lastExtraCenters = null;
  }
  if (!idleWorkers.length || (isMobile && tileStreamingState.queuedPayloadCount.getCount!() > 1) || quality.hold) {
    return;
  }
  const candidates: number[][] = [];
  const queuedKeys = new Set<number>();
  for (const [centerX, centerY, farRadius, nearRadius, priorityPenalty] of centers) {
    const column = Math.floor((centerX - CITY_MIN_X) / TILE_SIZE);
    const row = Math.floor((centerY - CITY_MIN_Y) / TILE_SIZE);
    const radiusTiles = Math.ceil(farRadius / TILE_SIZE);
    for (let tileRow = Math.max(0, row - radiusTiles); tileRow <= Math.min(TILE_ROWS - 1, row + radiusTiles); tileRow++) {
      for (
        let tileColumn = Math.max(0, column - radiusTiles);
        tileColumn <= Math.min(TILE_COLUMNS - 1, column + radiusTiles);
        tileColumn++
      ) {
        const tileIndex = tileRow * TILE_COLUMNS + tileColumn;
        const x = CITY_MIN_X + (tileColumn + 0.5) * TILE_SIZE;
        const y = CITY_MIN_Y + (tileRow + 0.5) * TILE_SIZE;
        const distance = vectorLength(x - centerX, y - centerY) + priorityPenalty;
        if (!(distance - priorityPenalty > farRadius || (!priorityPenalty && motionTracker.past(x, y, distance)))) {
          if (!tiles.has(tileIndex) && !pendingTileJobs.has(tileIndex)) {
            candidates.push([priorityPenalty ? distance : motionTracker.key(x, y, distance), tileIndex, 0]);
          }
          if (
            Math.max(Math.abs(x - centerX), Math.abs(y - centerY)) < nearRadius &&
            !detailTiles.has(tileIndex) &&
            !pendingTileJobs.has(-tileIndex - 1)
          ) {
            candidates.push([distance + 200, tileIndex, 1]);
          }
        }
      }
    }
  }
  candidates.sort((a, b) => a[0] - b[0]);
  missingTileCount = 0;
  const isConstrained = isWeakAndLow() || (quality.mid && !qualityLevel);
  const isRelaxed =
    enterCityState.isWorldReady &&
    candidates.length &&
    (isConstrained ||
      (!placementState.pendingJump &&
        !tileStreamingState.extraStreamCenters.length &&
        candidates[0][0] > (motionTracker.speed > 25 ? 700 : 1500)));
  const canPause =
    isRelaxed && (isConstrained ? !placementState.pendingJump && candidates[0][0] > 300 : player.eyeHeight > 30 && candidates[0][0] > 1800);
  if (isConstrained && canPause && landmarkLodState.currentLandmarkWorker() && candidates[0][0] > 700) {
    missingTileCount = candidates.length;
    return;
  }
  if (pendingTileJobs.size) {
    jobsBusySince ||= performance.now();
  } else if (jobsBusySince) {
    const now = performance.now();
    nextJobNotBefore =
      now + (isWeakAndLow() ? Math.min(1500, Math.max(250, now - jobsBusySince)) : Math.min(700, (now - jobsBusySince) * 0.8));
    jobsBusySince = 0;
  }
  for (const [, tileIndex, isDetail] of candidates) {
    const jobKey = isDetail ? -tileIndex - 1 : tileIndex;
    if (
      queuedKeys.has(jobKey) ||
      (queuedKeys.add(jobKey),
      missingTileCount++,
      isRelaxed && (pendingTileJobs.size || (canPause && performance.now() < nextJobNotBefore)))
    ) {
      continue;
    }
    const worker = idleWorkers.pop();
    if (worker) {
      pendingTileJobs.add(jobKey);
      worker.pendingTasks++;
      worker.postMessage({
        tileIndex,
        kind: isDetail,
      });
    }
  }
}

/** загружены ли все плитки вокруг точки */
export const areTilesReady = (x: number, y: number, farRadius: number, nearRadius: number) => {
  const radiusTiles = Math.ceil(farRadius / TILE_SIZE);
  const column = Math.floor((x - CITY_MIN_X) / TILE_SIZE);
  const row = Math.floor((y - CITY_MIN_Y) / TILE_SIZE);
  for (let tileRow = Math.max(0, row - radiusTiles); tileRow <= Math.min(TILE_ROWS - 1, row + radiusTiles); tileRow++) {
    for (let tileColumn = Math.max(0, column - radiusTiles); tileColumn <= Math.min(TILE_COLUMNS - 1, column + radiusTiles); tileColumn++) {
      const tileIndex = tileRow * TILE_COLUMNS + tileColumn;
      const dx = tileCenterX(tileIndex) - x;
      const dy = tileCenterY(tileIndex) - y;
      if (
        (vectorLength(dx, dy) < farRadius && !tiles.has(tileIndex)) ||
        (Math.max(Math.abs(dx), Math.abs(dy)) < nearRadius && !detailTiles.has(tileIndex))
      ) {
        return false;
      }
    }
  }
  return true;
};

export const quickReadyRadii = [520, 250];

export const tilesAround = (x: number, y: number, farRadius: number, nearRadius: number) => {
  const jobs: number[][] = [];
  for (let tileIndex = 0; tileIndex < TILE_COLUMNS * TILE_ROWS; tileIndex++) {
    const dx = Math.abs(tileCenterX(tileIndex) - x);
    const dy = Math.abs(tileCenterY(tileIndex) - y);
    const distance = vectorLength(dx, dy);
    if (distance < farRadius) {
      jobs.push([distance, tileIndex, 0]);
    }
    if (Math.max(dx, dy) < nearRadius) {
      jobs.push([distance + farRadius, tileIndex, 1]);
    }
  }
  return jobs.sort((a, b) => a[0] - b[0]).map((job) => job.slice(1));
};

export let missingTileCount = 99;

tileStreamingState.queuedPayloadCount = () => 0;

export function startTileStreaming() {
  (streamTiles as unknown as StreamCounters).callCount = 0;
  tileStreamingState.queuedPayloadCount.getCount = () => 0;
}

const viewDistance = (height = player.eyeHeight) =>
  (placementState.playerMode == 'intro' ? 0 : viewDistanceForAltitude(height)) *
  gs.dist *
  quality.r *
  (qualityLevelState.economyLevel || isLightDesktop()
    ? qualityLevel && !qualityLevelState.economyLevel
      ? 0.5
      : 0.75
    : isMobile && isAirborne(placementState.playerMode)
      ? 0.82
      : isMobile && !(navigator.deviceMemory! > 4) && player.eyeHeight < 40
        ? 0.75
        : 1);

/** на какое расстояние город уже загружен без дыр */
export const loadedDistance = () => {
  let nearestGap = 1000000000;
  const limit = viewDistance();
  for (let directionIndex = 0; directionIndex < 16; directionIndex++) {
    for (let distance = 400; distance <= limit; distance += 400) {
      const x = player.x + Math.cos(directionIndex * 0.3927) * distance;
      const y = player.y + Math.sin(directionIndex * 0.3927) * distance;
      if (
        !(x < CITY_MIN_X || y < CITY_MIN_Y || x > CITY_MIN_X + TILE_COLUMNS * TILE_SIZE || y > CITY_MIN_Y + TILE_ROWS * TILE_SIZE) &&
        !tiles.has(tileIndexAt(x, y))
      ) {
        nearestGap = Math.min(nearestGap, distance - 420);
        break;
      }
    }
  }
  return Math.max(0, Math.min(nearestGap, limit - 420));
};
