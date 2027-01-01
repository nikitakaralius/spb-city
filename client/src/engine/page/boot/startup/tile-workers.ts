import { leaveQuietly } from '../leaving.ts';
import { pendingTileJobs } from '../../../shared/tiles/tile-streaming.ts';
import { inflateRaw } from '../../city/binary-format.ts';
import { landmarkLodState, landmarkStreamer } from '../../landmarks/landmark-lod.ts';
import { detailClearings } from '../../landmarks/local-details.ts';
import { allPlaces } from '../../places/registry.ts';
import { placementState, player } from '../../player/placement.ts';
import { isMobile } from '../../render/renderer.ts';
import { areTilesReady, detailTiles, idleWorkers, missingTileCount, streamTiles, tiles } from '../../tiles/tile-streaming.ts';
import { packedMetroData } from '../../traffic/metro.ts';
import { enterCityState } from '../enter-city.ts';
import { showFailureScreen } from '../failure.ts';
import { urlParams } from '../page-context.ts';
import { suspendWhenHidden } from '../page-lifecycle.ts';
import { quality } from '../quality.ts';
import { reportStage } from '../telemetry.ts';
import { steadyWorkerCount } from './loading.ts';
import type { Loading } from './loading.ts';
import type { TileWorker } from '../../tiles/tile-streaming.ts';
import type { ArrivedTile, DetailTile, Tile } from '../../tiles/tile-assembly/kit.ts';

const hasTileArrived = (loading: Loading, [tileIndex, tileKind]: number[]) =>
  (tileKind ? detailTiles : tiles).has(tileIndex) ||
  loading.arrivedTiles.some((arrivedTile) => arrivedTile.tileIndex == tileIndex && !arrivedTile.kind == !tileKind);

/** город и места, где плитка должна оставить свободное место и вид на сценку */
function describeCityForWorker(workerCityBytes: Uint8Array<ArrayBuffer>) {
  return {
    raw: workerCityBytes.buffer,
    sub: packedMetroData,
    skipDiameterLamps: !isMobile,
    cap: (isMobile && /Android/.test(navigator.userAgent)) || urlParams.get('weak') == '1',
    clearSpots: allPlaces
      .filter((place) => place.clear && !place.z)
      .map((place) => [place.x, place.y, place.clear])
      .concat(detailClearings),
    viewCorridors: allPlaces
      .filter((place) => !place.z && !place.roof)
      .map((place) => {
        const yaw = ((place.yaw || 0) * Math.PI) / 180;
        const viewSpot = place.from || [place.x + Math.sin(yaw) * (place.dist || 9), place.y + Math.cos(yaw) * (place.dist || 9)];
        return [place.x, place.y, viewSpot[0], viewSpot[1]];
      }),
  };
}

/** Ответ потока: готов к работе, ошибка или построенная плитка. */
type TileWorkerReply = ArrivedTile & { ready?: boolean | number; error?: string };

function receiveTile(loading: Loading, worker: TileWorker, payload: TileWorkerReply) {
  if (payload.ready) {
    loading.onWorkerReady?.();
  } else {
    if (payload.error) {
      pendingTileJobs.delete(payload.kind ? -payload.tileIndex - 1 : payload.tileIndex);
      console.error('tile', payload.tileIndex, payload.kind, payload.error);
      (payload.kind ? detailTiles : tiles).set(payload.tileIndex, {
        tileIndex: payload.tileIndex,
        originX: 0,
        originY: 0,
        meshes: [],
        lamps: [],
      } as unknown as Tile & DetailTile);
    } else {
      loading.arrivedTiles.push(payload);
    }
    worker.pendingTasks--;
  }
  if (!worker.pendingTasks && !loading.landmarkStage && loading.firstTiles.every((tile) => hasTileArrived(loading, tile))) {
    loading.landmarkStage = 1;
    loading.liveWorkerCount = 0;
    loading.tileWorkers.delete(worker);
    worker.onmessage = worker.onerror = null;
    worker.terminate();
    landmarkLodState.requestLandmarks({}, loading.textureRequest);
    return;
  }
  if (!worker.pendingTasks) {
    idleWorkers.push(worker);
  }
  if (loading.isUsualStart) {
    streamTiles();
  }
}

function startTileWorker(loading: Loading, workerCityBytes: Uint8Array<ArrayBuffer>) {
  const worker = new Worker(loading.workerUrl) as TileWorker;
  worker.onerror = (errorEvent) => {
    console.error('worker', errorEvent.message);
    if (!enterCityState.isWorldReady) {
      showFailureScreen('Город не запустился. Обнови страницу, а если не поможет, обнови браузер', 'worker: ' + errorEvent.message);
    }
  };
  worker.onmessage = (messageEvent) => receiveTile(loading, worker, messageEvent.data);
  worker.pendingTasks = 0;
  loading.tileWorkers.add(worker);
  worker.postMessage(describeCityForWorker(workerCityBytes), [workerCityBytes.buffer]);
  return worker;
}

/** ещё один воркер плиток: ему нужна своя копия данных города */
function addTileWorker(loading: Loading) {
  loading.liveWorkerCount++;
  inflateRaw(loading.packedCity).then(
    (cityBytes) => startTileWorker(loading, cityBytes.length < cityBytes.buffer.byteLength ? cityBytes.slice() : cityBytes),
    () => loading.liveWorkerCount--,
  );
}

/** первые воркеры и раздача им плиток вокруг места старта */
export function startFirstTileWorkers(loading: Loading, cityBytes: Uint8Array<ArrayBuffer>) {
  const firstWorkers: TileWorker[] = [];
  for (let workerIndex = 0; workerIndex < loading.startWorkerCount; workerIndex++) {
    firstWorkers.push(startTileWorker(loading, cityBytes.slice()));
  }
  enterCityState.startTileJobs = loading.firstTiles;
  let farTileCounter = 0;
  let detailTileCounter = 0;
  loading.firstTiles.forEach(([tileIndex, tileKind]) => {
    const worker =
      firstWorkers[
        tileKind
          ? loading.startWorkerCount - 1 - (detailTileCounter++ % loading.startWorkerCount)
          : farTileCounter++ % (isMobile ? 1 : loading.startWorkerCount)
      ];
    worker.pendingTasks++;
    pendingTileJobs.add(tileKind ? -tileIndex - 1 : tileIndex);
    worker.postMessage({
      tileIndex,
      kind: tileKind,
    });
  });
}

/** на слабом Android память вкладки освобождается сразу при уходе со страницы */
export function releaseMemoryOnExit(loading: Loading) {
  if (isMobile && /Android/.test(navigator.userAgent) && (quality.weak || navigator.deviceMemory! <= 4)) {
    addEventListener('pagehide', () => {
      for (const worker of loading.tileWorkers) {
        worker.terminate();
      }
    });
    addEventListener('pageshow', (pageShowEvent) => pageShowEvent.persisted && leaveQuietly(() => location.reload()));
  }
}

/** на телефоне в скрытой вкладке воркеры останавливаются, при возврате поднимаются заново */
export function pauseWorkersWhenHidden(loading: Loading) {
  let wasLandmarkWorkerStopped = false;
  suspendWhenHidden(
    () => {
      for (const worker of loading.tileWorkers) {
        worker.onmessage = worker.onerror = null;
        worker.terminate();
      }
      loading.tileWorkers.clear();
      idleWorkers.length = 0;
      pendingTileJobs.clear();
      for (const arrivedTile of loading.arrivedTiles) {
        pendingTileJobs.add(arrivedTile.kind ? -arrivedTile.tileIndex - 1 : arrivedTile.tileIndex);
      }
      loading.liveWorkerCount = 0;
      wasLandmarkWorkerStopped = !landmarkStreamer && landmarkLodState.stopLandmarkWorker();
      reportStage('hush');
    },
    () => {
      reportStage('wake');
      if (!enterCityState.isWorldReady && loading.landmarkStage != 1) {
        for (; loading.liveWorkerCount < loading.startWorkerCount;) {
          addTileWorker(loading);
        }
      }
      if (wasLandmarkWorkerStopped) {
        landmarkLodState.requestLandmarks({}, loading.textureRequest);
      }
      wasLandmarkWorkerStopped = false;
    },
  );
}

/** держит столько воркеров плиток, сколько нужно готовому городу, и уступает память памятникам */
export function adjustTileWorkers(loading: Loading, now: number, isCityReady: boolean) {
  if (
    isCityReady &&
    loading.liveWorkerCount > steadyWorkerCount() &&
    idleWorkers.length &&
    (steadyWorkerCount() > 1 || (!missingTileCount && !loading.arrivedTiles.length && idleWorkers.length > 1))
  ) {
    loading.liveWorkerCount--;
    const spareWorker = idleWorkers.pop()!;
    loading.tileWorkers.delete(spareWorker);
    spareWorker.terminate();
  } else if (
    isCityReady &&
    loading.liveWorkerCount < steadyWorkerCount() &&
    (!loading.isMemoryTight || loading.landmarkStage == 1
      ? !loading.landmarkWorker
      : (!loading.liveWorkerCount &&
          (placementState.pendingJump || Math.abs(player.x - loading.landmarkStartX) + Math.abs(player.y - loading.landmarkStartY) > 90)) ||
        (!loading.landmarkWorker && now - loading.landmarksStoppedAt > 2500))
  ) {
    if (loading.landmarkStage == 1) {
      loading.landmarkStage = 2;
      loading.landmarksDoneAt = now;
    }
    addTileWorker(loading);
  }
  if (
    loading.landmarkStage == 2 &&
    (now - loading.landmarksDoneAt > 15000 || (loading.liveWorkerCount && areTilesReady(player.x, player.y, 1100, 400)))
  ) {
    loading.landmarkStage = 3;
  }
}
