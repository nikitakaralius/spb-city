import { materialBaker, stepMaterialBake } from '../../render/materials.ts';
import {
  compileScheduler,
  compilingCount,
  pendingTickets,
  pumpShaderQueue,
  shaderQueueState,
  shaderWarmupShaderQueue,
  urgentShadersLeft,
} from '../../render/shader-queue.ts';
import { isMobile } from '../../render/renderer.ts';
import { isVeilUp } from '../enter-city.ts';
import { reportStage } from '../telemetry.ts';
import { requestDesktopShaders, requestLiteShaders } from './shader-requests.ts';
import type { LoopState } from './frame-loop.ts';

/** после первых шейдеров заказывает следующие */
export function requestNextShaders(loop: LoopState, precompilePromise: Promise<unknown> | null, isDirect3D: boolean) {
  if (precompilePromise) {
    precompilePromise.then(() => {
      loop.areFirstShadersReady = true;
      if (shaderWarmupShaderQueue && !isDirect3D) {
        requestDesktopShaders();
      }
      if (compileScheduler) {
        requestLiteShaders();
      }
      reportStage('shaders');
    });
  }
}

/** доля сборки шейдеров и материалов в этом кадре */
export function stepShaders(loop: LoopState, elapsed: number) {
  if (
    loop.isCityReady &&
    (compileScheduler
      ? !compilingCount &&
        (isVeilUp ? !materialBaker.texture || !compileScheduler.need(pendingTickets) : compileScheduler.canBakeMaterial(pendingTickets))
      : materialBaker.left > (isMobile ? 4 : 11) || !materialBaker.texture || (!urgentShadersLeft() && !(isMobile && compilingCount)))
  ) {
    stepMaterialBake();
  }
  if (compileScheduler && loop.isCityReady) {
    compileScheduler.frame(elapsed, compilingCount > 0);
  }
  if (
    loop.isCityReady
      ? performance.now() > shaderQueueState.shaderPumpQuietUntil || (compileScheduler && compileScheduler.holes(pendingTickets))
      : loop.areFirstShadersReady
  ) {
    pumpShaderQueue(loop.isCityReady ? 0 : isVeilUp ? (isMobile ? 9 : 3.1) : 0.8);
  }
}
