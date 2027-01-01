import { pendingTileJobs } from '../../../shared/tiles/tile-streaming.ts';
import { buildQueue } from '../../landmarks/landmark-lod.ts';
import { placementState } from '../../player/placement.ts';
import { addDetailTile } from '../../tiles/tile-assembly/add-detail-tile.ts';
import { addTile } from '../../tiles/tile-assembly/add-tile.ts';
import { enterCityState, isVeilUp } from '../enter-city.ts';
import { frameStats, requestedQuality, updateScheduler } from '../quality-level.ts';
import { runGuarded } from './run-guarded.ts';
import type { ArrivedTile } from '../../tiles/tile-assembly/kit.ts';
import type { Loading } from './loading.ts';

const takeArrivedTile = (loading: Loading) => {
  const arrivedTile = loading.arrivedTiles.shift()!;
  pendingTileJobs.delete(arrivedTile.kind ? -arrivedTile.tileIndex - 1 : arrivedTile.tileIndex);
  return arrivedTile;
};

const assembleTile = (arrivedTile: ArrivedTile) => (arrivedTile.kind ? addDetailTile(arrivedTile) : addTile(arrivedTile));

/** до первого кадра: не больше трёх плиток за раз, ошибка останавливает запуск */
export function assembleFirstTiles(loading: Loading) {
  for (let tileNumber = 0; tileNumber < 3 && loading.arrivedTiles.length; tileNumber++) {
    assembleTile(takeArrivedTile(loading));
  }
}

/** ставит пришедшие плитки, пока не вышло время, отведённое на это в кадре */
export function assembleArrivedTiles(loading: Loading, isCityReady: boolean) {
  for (
    const assemblyStart = performance.now(), assemblyBudget = isCityReady && !placementState.pendingJump ? 4 : 14;
    loading.arrivedTiles.length &&
    performance.now() - assemblyStart < assemblyBudget &&
    (placementState.pendingJump || isVeilUp || updateScheduler.job('tile'));
  ) {
    const tileStart = performance.now();
    const arrivedTile = takeArrivedTile(loading);
    runGuarded('плитка', () => assembleTile(arrivedTile));
    if (frameStats) {
      frameStats.addTime('p', performance.now() - tileStart);
    }
  }
}

/** достраивает памятники порциями */
export function stepBuildQueue() {
  if (buildQueue.queuedCount) {
    const queueStart = performance.now();
    buildQueue.step(requestedQuality || !enterCityState.isWorldReady ? 6 : 1.2);
    if (frameStats) {
      frameStats.addTime('p', performance.now() - queueStart);
    }
  }
}
