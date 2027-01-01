import { player } from '../../player/placement.ts';
import { citySound } from '../../player/surroundings.ts';
import { renderFrame, renderFrameState } from '../../render/render-frame.ts';
import { allMeshLists, compileScheduler, pumpShaderQueue, shaderWarmupShaderQueue, shouldWaitForShaders } from '../../render/shader-queue.ts';
import { isMobile } from '../../render/renderer.ts';
import { areTilesReady, missingTileCount, streamTiles } from '../../tiles/tile-streaming.ts';
import { enterCityState, isVeilUp, restoreAfterReload, updateLoadingProgress } from '../enter-city.ts';
import { queryElement, resumeState } from '../page-context.ts';
import { waitUntilVisible } from '../page-lifecycle.ts';
import { reportStage } from '../telemetry.ts';
import { assembleFirstTiles } from './arrived-tiles.ts';
import { applyTreePixels } from './drawn-textures.ts';
import { requestFullShaders } from './shader-requests.ts';
import type { Loading } from './loading.ts';
import type { LoopState } from './frame-loop.ts';

/** ждёт того, без чего нельзя начать кадры: первых шейдеров, памятников, рисунков */
export async function waitForFirstFrame(loading: Loading, loop: LoopState) {
  for (; !loop.areFirstShadersReady || !loading.hasLandmarks || (!loading.treePixels && !isMobile);) {
    if (loading.startupError) {
      throw loading.startupError;
    }
    if (compileScheduler && loop.areFirstShadersReady) {
      pumpShaderQueue(9, 1);
    }
    assembleFirstTiles(loading);
    streamTiles();
    updateLoadingProgress();
    if (shaderWarmupShaderQueue) {
      shaderWarmupShaderQueue.step(allMeshLists());
    }
    await new Promise((resolve) => setTimeout(resolve, 16));
    await waitUntilVisible(isMobile);
  }
  loading.canApplyTreePixels = true;
  if (loading.treePixels) {
    applyTreePixels(loading);
  }
}

/** рисует кадр за заставкой, не сдвигая счёт кадров */
function drawHiddenFrame() {
  renderFrameState.framesSinceReset = 0;
  renderFrame(0);
  renderFrameState.framesSinceReset = 0;
}

function markCityReady(loop: LoopState) {
  loop.isCityReady = enterCityState.isWorldReady = true;
  if (shaderWarmupShaderQueue && isVeilUp) {
    reportStage('heat', shaderWarmupShaderQueue.say());
  } else {
    reportStage('near');
  }
  loop.areStartTilesReady = false;
  if (isVeilUp && !shaderWarmupShaderQueue) {
    renderFrameState.framesSinceReset = 0;
    const savedYaw = player.yaw;
    for (let frameNumber = 0; frameNumber < (isMobile ? 1 : 2); frameNumber++) {
      renderFrame(0);
      player.yaw += 1.6;
    }
    player.yaw = savedYaw;
    renderFrameState.framesSinceReset = 0;
  }
  if (isMobile) {
    requestFullShaders();
  }
  queryElement('#start').classList.add('ready');
  queryElement('#st').textContent = '';
  setTimeout(() => citySound.prep(), 150);
  if (resumeState) {
    restoreAfterReload();
  }
}

/** когда плитки у места старта и шейдеры готовы, город можно показывать */
export function finishLoading(loading: Loading, loop: LoopState) {
  updateLoadingProgress();
  loop.areStartTilesReady = areTilesReady(loop.startSpot[1], loop.startSpot[2], ...loading.readyRadii) || missingTileCount == 0;
  const areShadersWarm =
    !shaderWarmupShaderQueue ||
    !isVeilUp ||
    shaderWarmupShaderQueue.go(allMeshLists(), loop.areStartTilesReady && !shouldWaitForShaders(performance.now()), () => {
      reportStage('near');
      drawHiddenFrame();
    });
  if (loop.areStartTilesReady && areShadersWarm) {
    markCityReady(loop);
  }
}
