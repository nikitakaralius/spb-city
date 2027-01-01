import * as THREE from 'three';
import { pendingTileJobs } from '../../../shared/tiles/tile-streaming.ts';
import { addLandmarks, collectLandmarkContext, landmarkLodState, landmarkStreamer } from '../../landmarks/landmark-lod.ts';
import { collisionState, segmentBuilders, wallSegmentsByTile } from '../../player/collision.ts';
import { placementState, player } from '../../player/placement.ts';
import { addStaticMeshes } from '../../render/landmark-streaming.ts';
import { addMesh, dropMesh } from '../../render/mesh-registry.ts';
import { makeUniform } from '../../render/shared-uniforms.ts';
import { isMobile } from '../../render/renderer.ts';
import genericFragment from '../../shaders/surface/generic.frag.wgsl';
import genericVertex from '../../shaders/surface/generic.vert.wgsl';
import { tileMatrix } from '../../tiles/tile-assembly.ts';
import { idleWorkers, missingTileCount, streamTiles } from '../../tiles/tile-streaming.ts';
import { visibilityState } from '../../tiles/visibility.ts';
import { enterCityState } from '../enter-city.ts';
import { quality } from '../quality.ts';
import { reportStage } from '../telemetry.ts';
import { applyDrawnTextures } from './drawn-textures.ts';
import { LANDMARK_DEFINE } from './shader-requests.ts';
import type { EngineMesh } from '../../render/draw-batching.ts';
import type { LandmarkRequest } from '../../render/landmark-streaming/create-landmark-streamer/requests.ts';
import type { Loading, TextureRequest } from './loading.ts';

/** заказ рисунков вместе с первым запросом или 1, если они не нужны */
export type FirstLandmarkRequest = TextureRequest | 1 | null;

interface LandmarkPreview {
  meshes: EngineMesh[];
}

function markLandmarksReady(loading: Loading) {
  if (!loading.hasLandmarks) {
    loading.hasLandmarks = true;
    enterCityState.hasLandmarkMarks = 1;
    reportStage('marks');
    if (quality.hold) {
      quality.hold = false;
      if (loading.isUsualStart) {
        streamTiles();
      }
    }
  }
}

/** телефону с малой памятью не хватит на плитки и памятники разом: простаивающие воркеры плиток закрываются */
function giveMemoryToLandmarks(loading: Loading) {
  for (const idleWorker of idleWorkers) {
    loading.tileWorkers.delete(idleWorker);
    idleWorker.terminate();
  }
  idleWorkers.length = 0;
  loading.liveWorkerCount = 0;
  loading.landmarkStartX = player.x;
  loading.landmarkStartY = player.y;
}

/** памятники приходят частями: сначала грубый вид, затем клетки по мере приближения */
function receiveLandmarks(
  loading: Loading,
  worker: Worker,
  preview: LandmarkPreview,
  messageEvent: MessageEvent,
  firstRequest: FirstLandmarkRequest | undefined,
) {
  const payload = messageEvent.data;
  if (Array.isArray(payload)) {
    applyDrawnTextures(loading, messageEvent);
  } else if (payload.near) {
    for (const previewMesh of preview.meshes) {
      dropMesh(previewMesh);
    }
    preview.meshes = [];
    markLandmarksReady(loading);
  } else if (payload.preview) {
    preview.meshes = addStaticMeshes(THREE, payload.preview, (geometry, origin) =>
      addMesh(
        geometry,
        genericVertex,
        genericFragment,
        {
          uO: makeUniform(origin),
          uMat: makeUniform(tileMatrix),
          uS: makeUniform(0.01),
        },
        LANDMARK_DEFINE,
      ),
    );
    markLandmarksReady(loading);
  } else if (payload.end) {
    worker.terminate();
    loading.landmarkWorker = null;
    loading.landmarksStoppedAt = performance.now();
    if (landmarkStreamer) {
      landmarkStreamer.end();
    }
    visibilityState[3] = -1;
    if (firstRequest) {
      reportStage('lmend');
    }
  } else if (payload.ship) {
    addLandmarks(payload);
  } else if (payload.cells) {
    collisionState.landmarkSegments = collisionState.landmarkSegments.concat(payload.landmarkSegments);
    collisionState.landmarkTops.add(payload.tops);
    wallSegmentsByTile.clear();
    segmentBuilders.clear();
    landmarkStreamer!.cells(payload.cells);
  } else {
    landmarkStreamer!.on(payload);
  }
}

/** воркер памятников: запуск, повтор после сбоя, остановка */
export function startLandmarks(loading: Loading) {
  let retryCount = 0;
  const preview: LandmarkPreview = { meshes: [] };
  landmarkLodState.currentLandmarkWorker = () => loading.landmarkWorker;
  const firstTextureRequest = isMobile ? loading.textureRequest : 1;
  const startLandmarkWorker = (requestOptions: LandmarkRequest, firstRequest?: FirstLandmarkRequest) => {
    if (loading.landmarkWorker || (!firstRequest && (!enterCityState.isWorldReady || loading.landmarkStage < 3))) {
      return false;
    }
    if (
      loading.isMemoryTight &&
      !firstRequest &&
      !missingTileCount &&
      !placementState.pendingJump &&
      !pendingTileJobs.size &&
      idleWorkers.length
    ) {
      giveMemoryToLandmarks(loading);
    }
    loading.landmarksStoppedAt = performance.now();
    const worker = (loading.landmarkWorker = new Worker(loading.workerUrl));
    const handleFailure = (reason: string) => {
      worker.terminate();
      loading.landmarkWorker = null;
      if (loading.hasLandmarks) {
        console.error('памятники', reason);
        if (landmarkStreamer) {
          landmarkStreamer.fail();
        } else if (retryCount++ < 2) {
          startLandmarkWorker({}, firstTextureRequest);
        }
      } else {
        loading.startupError = new Error('памятники: ' + reason);
      }
    };
    worker.onerror = (errorEvent) => handleFailure(errorEvent.message);
    worker.onmessage = (messageEvent) => {
      if (messageEvent.data.error) {
        handleFailure(messageEvent.data.error);
      } else {
        receiveLandmarks(loading, worker, preview, messageEvent, firstRequest);
      }
    };
    const postLandmarkRequest = (requestOptions: LandmarkRequest) =>
      worker.postMessage({
        landmarkRequest: {
          ...landmarkContext,
          at: [player.x, player.y],
          ...requestOptions,
        },
      });
    if (firstRequest && !quality.wait && !loading.hasLandmarks) {
      postLandmarkRequest({
        preview: 450,
      });
    }
    if (firstRequest && firstRequest !== 1) {
      worker.postMessage(firstRequest);
    }
    postLandmarkRequest(requestOptions);
    return true;
  };
  const landmarkContext = collectLandmarkContext();
  landmarkLodState.requestLandmarks = startLandmarkWorker;
  landmarkLodState.stopLandmarkWorker = () => {
    if (loading.landmarkWorker) {
      loading.landmarkWorker.onmessage = loading.landmarkWorker.onerror = null;
      loading.landmarkWorker.terminate();
      loading.landmarkWorker = null;
      return true;
    }
    return false;
  };
  if (quality.wait) {
    loading.onWorkerReady = () => {
      loading.onWorkerReady = null;
      startLandmarkWorker({}, firstTextureRequest);
    };
  } else if (loading.landmarkStage) {
    startLandmarkWorker({}, firstTextureRequest);
  }
}
