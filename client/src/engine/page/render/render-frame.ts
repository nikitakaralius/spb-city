import { gpuEngine } from '../../../gpu/engine.ts';
import { PerspectiveCamera } from 'three';
import { reportStage } from '../boot/telemetry.ts';
import { TopDownAmbientMap } from './ambient-map.ts';
import { createGpuProfiler } from '../boot/gpu-profile.ts';
import { createOcclusionProbe } from './occlusion-queries.ts';
import { stepSky, weather } from '../weather/day-state.ts';
import { sharedUniforms } from './shared-uniforms.ts';
import { gl, inlineGrade, isMobile, mustCompileInSequence, renderer } from './webgl-renderer.ts';
import { calmFrames, gpuFences, sequentialJob } from './shader-queue.ts';
import { qualityLevel, requestedQuality } from '../boot/quality-level.ts';
import { drawShadows } from './shadow-maps.ts';
import { scheduleUploads } from './mesh-registry.ts';
import { detailTiles, tiles } from '../tiles/tile-streaming.ts';
import { leanMode } from '../tiles/visibility.ts';
import { placementState, player } from '../player/placement.ts';
import { playerCar } from '../player/vehicle-modes.ts';
import { nearestLimit } from './render-frame/near-limit.ts';
import { rideState } from '../player/ride-mode.ts';
import { renderMetro } from '../player/metro-mode.ts';
import { postPipeline, postProcessingState, runScreenPass } from './post-processing.ts';
import { drawPass } from './draw-pass.ts';
import { clamp } from '../../shared/math/scalar.ts';
import { targetFov, stepFov, aimCamera } from './render-frame/camera-pose.ts';
import { chooseInlineGrade, stepGpuProfiler, updateVisibleWorld } from './render-frame/frame-setup.ts';
import { stepSea, placeBoatMesh, stepWaterEffects } from './render-frame/water-step.ts';
import { stepReflection } from './render-frame/reflection-step.ts';
import { drawInlineGraded, drawPostProcessed, gradeSettings, fillGrade } from './render-frame/main-pass.ts';
import type { createWaterEffects } from '../water/surface-effects.ts';
import type { createWaterSpray } from '../water/spray.ts';
import type { EngineMesh } from './draw-batching.ts';
import type { GpuProfiler } from '../boot/gpu-profile.ts';
import type { OcclusionProbe } from './occlusion-queries.ts';

export { gradeSettings, targetFov };

export const renderFrameState = {
  waterEffects: undefined as unknown as ReturnType<typeof createWaterEffects>,
  waterSpray: undefined as unknown as ReturnType<typeof createWaterSpray>,
  waterMesh: undefined! as EngineMesh,
  skyMesh: undefined! as EngineMesh,
  framesSinceReset: 0,
  shouldSnapFov: 1,
};

export const camera = new PerspectiveCamera(68, 1, 0.2, 30000);

export let reflectionCamera: PerspectiveCamera;

export let waterProbe: OcclusionProbe;

let ambientMap: TopDownAmbientMap;

export let gpuProfiler: GpuProfiler | null;

export function startRenderFrame() {
  reflectionCamera = camera.clone();
  camera.rotation.order = reflectionCamera.rotation.order = 'YXZ';
  waterProbe = createOcclusionProbe(gl, gpuFences, () => !!sequentialJob || !!calmFrames);
  ambientMap = new TopDownAmbientMap(renderer, sharedUniforms, runScreenPass, drawPass, isMobile);
  gpuProfiler =
    !gpuEngine() && (!isMobile || inlineGrade)
      ? createGpuProfiler({
          renderer,
          desk: !isMobile,
          getLevel: () => requestedQuality,
          send: (report: string) =>
            reportStage(
              'gpu',
              report +
                (leanMode.on ? '-k' + (gl.slowG ? 2 : 1) : '') +
                (isMobile ? (mustCompileInSequence ? '-n' : '-p') + Math.min(9999, innerWidth) + 'x' + innerHeight : ''),
            ),
          parts: () => ({
            sky: renderFrameState.skyMesh,
            water: renderFrameState.waterMesh,
          }),
        })
      : null;
}

/** рисует кадр: камера, видимость, тени, отражение, сцена, обработка */
export function renderFrame(dt: number) {
  stepSky(dt);
  chooseInlineGrade(dt);
  stepGpuProfiler();
  if (placementState.playerMode == 'sub') {
    return renderMetro();
  }
  if (gpuProfiler && gpuProfiler.activePhase == 'x') {
    gpuProfiler.a('x');
  }
  renderFrameState.framesSinceReset++;
  waterProbe.step();
  stepSea();
  const cameraHeight = placementState.playerMode == 'plane' ? rideState.camera.y : player.cameraHeight;
  camera.near = reflectionCamera.near = clamp((cameraHeight - 6) * 0.04, 0.12, nearestLimit());
  camera.far = reflectionCamera.far = cameraHeight > 60 ? 42000 : 14000;
  stepFov(dt);
  const pose = aimCamera(dt, cameraHeight);
  if (placementState.playerMode == 'car') {
    playerCar.draw(dt, camera);
  }
  updateVisibleWorld();
  placeBoatMesh();
  scheduleUploads();
  stepWaterEffects(dt);
  weather.car = placementState.playerMode == 'car';
  weather.step(dt, pose.position);
  weather.lit!();
  sharedUniforms.uFast.value = qualityLevel ? 0 : 1;
  sharedUniforms.uCam.value.copy(pose.position);
  sharedUniforms.uClip.value = 0;
  renderer.setClearColor(16777215, 1);
  if (gpuProfiler) {
    gpuProfiler.a('t');
  }
  drawShadows();
  if (gpuProfiler) {
    gpuProfiler.z('t');
  }
  ambientMap.step(renderFrameState.framesSinceReset, player.x, player.y, tiles.size * 1000 + detailTiles.size);
  stepReflection(pose);
  postPipeline.jitterCamera(camera);
  sharedUniforms.uVP.value.multiplyMatrices(camera.projectionMatrix, camera.matrixWorldInverse);
  sharedUniforms.uIVP.value.copy(sharedUniforms.uVP.value).invert();
  if (placementState.playerMode == 'car') {
    playerCar.updateViewProjection();
  }
  weather.show!(true);
  if (renderFrameState.waterSpray) {
    renderFrameState.waterSpray.show();
  }
  fillGrade();
  if (postProcessingState.usesInlineGrade) {
    drawInlineGraded(dt);
  } else {
    drawPostProcessed(dt, pose);
  }
}
