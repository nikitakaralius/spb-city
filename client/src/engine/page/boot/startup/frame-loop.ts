import { hooks } from '../../../../game.ts';
import { isCarried } from '../../player/air-modes.ts';
import { movePlayer } from '../../player/movement.ts';
import { placementState, player, stepJump } from '../../player/placement.ts';
import { propGeometriesState } from '../../props/prop-geometries.ts';
import { camera, renderFrame } from '../../render/render-frame.ts';
import {
  compileScheduler,
  compilingCount,
  pendingTickets,
  shaderRevealQueue,
  shaderWarmupShaderQueue,
  stepShaderReveal,
} from '../../render/shader-queue.ts';
import { isMobile } from '../../render/renderer.ts';
import { streamTiles } from '../../tiles/tile-streaming.ts';
import { VIEWPOINTS } from '../../city/viewpoints.ts';
import { drawMinimap, isMapOpen } from '../../ui/city-map.ts';
import { gs } from '../../ui/graphics-settings.ts';
import { weather } from '../../weather/day-state.ts';
import { isGpuLost, isVeilUp, liftVeil } from '../enter-city.ts';
import { resumeState } from '../page-context.ts';
import { frameStats, qualityLevelState, updateScheduler } from '../quality-level.ts';
import { sampleFrameForMidMode, sampleStartFrame } from '../quality.ts';
import { assembleArrivedTiles, stepBuildQueue } from './arrived-tiles.ts';
import { finishLoading } from './finish-loading.ts';
import { countFrame } from './frame-counters.ts';
import { countDisplayRate, isTooEarlyForFrame } from './frame-pacing.ts';
import { stepShaders } from './frame-shaders.ts';
import { stepCaptions } from './street-caption.ts';
import { adjustTileWorkers } from './tile-workers.ts';
import { createVeilWarmup } from './veil-warmup.ts';
import { stepVisibleCity } from './visible-city.ts';
import type { FramePacing } from './frame-pacing.ts';
import type { Loading } from './loading.ts';
import type { Viewpoint } from '../../city/viewpoints.ts';

/** Как часто рисовать миникарту в бою, мс: она поворачивается вместе со взглядом. */
const MINIMAP_STEP = 30;

/** Состояние цикла кадра. */
export type LoopState = ReturnType<typeof createLoopState>;

export function createLoopState() {
  return {
    areFirstShadersReady: false,
    areStartTilesReady: false,
    isCityReady: false,
    lastFrameAt: performance.now(),
    lastSlowTickAt: 0,
    lastMinimapAt: 0,
    startSpot: resumeState ? (['', resumeState.x, resumeState.y, resumeState.a] as Viewpoint) : VIEWPOINTS[0],
  };
}

function stepFrameGovernor(pacing: FramePacing, elapsed: number, isCityReady: boolean) {
  qualityLevelState.frameGovernor!.step(
    elapsed,
    isCityReady && !isVeilUp && !placementState.pendingJump && gs.fps > 0 && !isMapOpen && !pacing.isIdle,
  );
  if (isCityReady && isVeilUp && qualityLevelState.frameGovernor!.probe()) {
    qualityLevelState.frameGovernor!.begin();
    renderFrame(0);
    qualityLevelState.frameGovernor!.end();
  }
}

function stepPlayer(dt: number) {
  const isWaiting = isMapOpen && !hooks.battle && !isCarried(placementState.playerMode);
  if (placementState.playerMode != 'intro' && !isWaiting && !placementState.pendingJump) {
    movePlayer(dt);
  }
}

/** шаг перемещения; возвращает, что игрок только что оказался на новом месте */
function finishJump(dt: number) {
  const wasJumpPending = placementState.pendingJump;
  stepJump(dt);
  return wasJumpPending && !placementState.pendingJump;
}

/** убирает заставку и показывает холст, когда есть что показать */
function revealCity(loop: LoopState) {
  if (
    placementState.playerMode != 'intro' &&
    !(isVeilUp && compileScheduler && loop.isCityReady && compileScheduler.hold(pendingTickets, compilingCount > 0))
  ) {
    liftVeil();
  }
}

function drawCity(dt: number) {
  if (!isVeilUp) {
    stepVisibleCity(dt);
  }
  if (shaderRevealQueue.length && shaderWarmupShaderQueue) {
    stepShaderReveal();
  }
}

/** Цикл кадра. Порядок шагов важен: от него зависят случайные числа. */
export function createFrameLoop(loading: Loading, loop: LoopState, pacing: FramePacing) {
  const warmBehindVeil = createVeilWarmup(loop.startSpot);

  const stepFrame = (now: number) => {
    if (isGpuLost) {
      return;
    }
    requestAnimationFrame(handleAnimationFrame);
    if (isMobile) {
      countDisplayRate(pacing, now);
    }
    if (isTooEarlyForFrame(pacing, now, loop)) {
      return;
    }
    const dt = Math.min(0.05, (now - loop.lastFrameAt) / 1000);
    const elapsed = now - loop.lastFrameAt;
    loop.lastFrameAt = now;
    stepShaders(loop, elapsed);
    if (loop.isCityReady && isVeilUp && placementState.playerMode == 'intro') {
      weather.step(dt, camera.position);
    }
    stepFrameGovernor(pacing, elapsed, loop.isCityReady);
    countFrame(loading, pacing, elapsed);
    stepPlayer(dt);
    updateScheduler.step(dt);
    if (isVeilUp && loop.isCityReady && !placementState.pendingJump) {
      warmBehindVeil();
    }
    if (finishJump(dt) && loop.isCityReady) {
      return;
    }
    assembleArrivedTiles(loading, loop.isCityReady);
    stepBuildQueue();
    streamTiles();
    adjustTileWorkers(loading, now, loop.isCityReady);
    propGeometriesState.instanceOrigin = [player.x, player.y];
    revealCity(loop);
    drawCity(dt);
    if (!loop.isCityReady) {
      finishLoading(loading, loop);
    }
    if (hooks.battle && placementState.hasEntered && !isMapOpen && now - loop.lastMinimapAt > MINIMAP_STEP) {
      loop.lastMinimapAt = now;
      drawMinimap();
    }
    if (now - loop.lastSlowTickAt > 220) {
      loop.lastSlowTickAt = now;
      stepCaptions();
    }
  };

  const handleAnimationFrame = (now: number) => {
    if (frameStats) {
      frameStats.tick(now, placementState.hasEntered && placementState.playerMode != 'intro');
    }
    const workStart = performance.now();
    stepFrame(now);
    if (loop.lastFrameAt == now) {
      const workTime = performance.now() - workStart;
      if (frameStats) {
        frameStats.end(workTime, updateScheduler.used);
      }
      qualityLevelState.frameGovernor!.work(workTime);
      updateScheduler.work(workTime);
      if (compileScheduler) {
        compileScheduler.cpu(workTime);
      }
      if (isMobile && !isVeilUp && !placementState.pendingJump) {
        sampleStartFrame(workTime, now);
        sampleFrameForMidMode(workTime, now);
      }
    }
  };

  return handleAnimationFrame;
}
