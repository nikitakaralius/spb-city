import { landmarkLodState } from '../../landmarks/landmark-lod.ts';
import { placementState } from '../../player/placement.ts';
import { pendingTickets } from '../../render/shader-queue.ts';
import { renderHeight, renderWidth, renderer, resizeRender, windowHeight, windowWidth } from '../../render/renderer.ts';
import { isWeakAndLow, missingTileCount } from '../../tiles/tile-streaming.ts';
import { isMapOpen } from '../../ui/city-map.ts';
import { frameCounters, qualityLevelState } from '../quality-level.ts';
import { quality } from '../quality.ts';
import type { FramePacing } from './frame-pacing.ts';
import type { Loading } from './loading.ts';
import type { FrameGovernor } from '../frame-governor.ts';

/** признаки кадра для сбора статистики, по биту на признак */
function frameFlags(loading: Loading, pacing: FramePacing, governorState: FrameGovernor['state']) {
  return (
    (pacing.isIdle ? 1 : 0) +
    (governorState.isHalfRate ? 2 : 0) +
    (isWeakAndLow() ? 4 : 0) +
    (missingTileCount > 0 || loading.arrivedTiles.length || landmarkLodState.currentLandmarkWorker() ? 8 : 0) +
    (isMapOpen ? 16 : 0) +
    (placementState.playerMode == 'sub' ? 32 : 0) +
    (quality.mid ? 64 : 0) +
    128 *
      Math.min(
        31,
        pendingTickets.reduce((waitingCount, ticket) => waitingCount + (ticket.w > 0 || ticket.hintPriority > 0 ? 1 : 0), 0),
      )
  );
}

/** раз в 450 мс пересчитывает счётчики кадров и замечает смену размера окна */
export function countFrame(loading: Loading, pacing: FramePacing, elapsed: number) {
  frameCounters.frameCount++;
  frameCounters.elapsedMs += elapsed;
  if (frameCounters.elapsedMs > 450) {
    if (innerWidth != windowWidth || innerHeight != windowHeight) {
      resizeRender();
    }
    const governorState = qualityLevelState.frameGovernor!.state;
    frameCounters.fps = Math.round((frameCounters.frameCount * 1000) / frameCounters.elapsedMs);
    frameCounters.frameMs = frameCounters.elapsedMs / frameCounters.frameCount;
    frameCounters.gpu = governorState.gpu;
    frameCounters.cpu = governorState.cpu;
    frameCounters.w = renderWidth;
    frameCounters.h = renderHeight;
    if (!qualityLevelState.isWatchingStats) {
      const renderInfo = renderer.info.render;
      frameCounters.triangles = Math.max(0, (renderInfo.triangles - (frameCounters.previousTriangles || 0)) / frameCounters.frameCount);
      frameCounters.calls = Math.max(0, (renderInfo.calls - (frameCounters.previousCalls || 0)) / frameCounters.frameCount);
      frameCounters.previousTriangles = renderInfo.triangles;
      frameCounters.previousCalls = renderInfo.calls;
    }
    frameCounters.frameFlags = frameFlags(loading, pacing, governorState);
    frameCounters.frameCount = frameCounters.elapsedMs = 0;
  }
}
