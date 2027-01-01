import { currentSky, dayStateState } from '../../weather/day-state.ts';
import { sharedUniforms } from '../shared-uniforms.ts';
import { renderer } from '../renderer.ts';
import { qualityLevelState, requestedQuality } from '../../boot/quality-level.ts';
import { exposureAdapter, postPipeline, postProcessingState } from '../post-processing.ts';
import { drawPass } from '../draw-pass.ts';
import { clamp, lerp } from '../../../shared/math/scalar.ts';
import { trackOwnVehicle, trackTraffic } from './motion-tracks.ts';
import { renderFrameState, camera } from '../render-frame.ts';
import type { CameraPose } from './camera-pose.ts';
import type { Flag } from '../../../shared/math/scalar.ts';
import type { Texture } from 'three';

/** что кадр передаёт в обработку: экспозиция, оттенки, сияние */
export interface GradeSettings {
  exp: number;
  highlightTint: number[];
  shadowTint: number[];
  sat: number;
  exposureStops: number;
  warm: number;
  lens: number;
  /** текстура 1×1 с подстроенной экспозицией */
  ev: Texture;
  night: number;
  shOn: boolean;
  sunOn: boolean;
  shaftStrength: number;
  lampK: number;
  bloomThreshold: number;
  bloomStrength: number;
  /** под землёй */
  sub: boolean;
  /** без лучей у огней */
  nostar?: Flag;
}

export const gradeSettings = {} as GradeSettings;

const exposureKey = () =>
  currentSky.key * (1 - 0.36 * currentSky.night * currentSky.night * clamp((sharedUniforms.uCam.value.y - 25) / 110, 0, 1));

/** экспозиция и цвет теней и света от неба */
export const fillGrade = () => {
  const grade = gradeSettings;
  grade.exp = currentSky.exp;
  grade.highlightTint = currentSky.highlightTint;
  grade.shadowTint = currentSky.shadowTint;
  grade.sat = currentSky.saturation;
};

/** подстраивает экспозицию и заполняет настройки сборки кадра */
const adaptExposure = (grade: GradeSettings, dt: number) => {
  postProcessingState.exposureDt += dt || 0.016;
  if (requestedQuality || postProcessingState.exposureSnapFrames > 0 || renderFrameState.framesSinceReset % 3 == 0) {
    exposureAdapter.step(
      postPipeline.sceneTarget!.texture,
      currentSky.exp,
      exposureKey(),
      postProcessingState.exposureDt,
      postProcessingState.exposureSnapFrames > 0,
    );
    postProcessingState.exposureDt = 0;
  }
  postProcessingState.exposureSnapFrames =
    Math.abs(currentSky.azimuthDegrees - dayStateState.targetSky.azimuthDegrees) > 1 || renderFrameState.framesSinceReset < 40
      ? 1
      : postProcessingState.exposureSnapFrames - 1;
  grade.ev = exposureAdapter.texture;
  grade.night = currentSky.night;
  grade.shOn = qualityLevelState.economyLevel < 2;
  grade.sunOn = currentSky.night < 0.6 && currentSky.wet < 0.5;
  grade.shaftStrength =
    (0.0005 + Math.max(0, 1 - sharedUniforms.uSun.value.y * 2.2) * 0.0014) * (1 - currentSky.wet * 0.8) * (1 - currentSky.win * 0.45);
  grade.lampK = 1 + currentSky.wet * 0.2 + currentSky.win * 0.4;
  grade.bloomThreshold = 1.7 / currentSky.exp;
  grade.bloomStrength = lerp(0.1, 0.16, currentSky.night);
  grade.sub = false;
};

/** сцена в буфер, затем постобработка */
export function drawPostProcessed(dt: number, pose: CameraPose) {
  renderer.setRenderTarget(postPipeline.sceneTarget);
  renderer.clear();
  drawPass('m', camera);
  postPipeline.unjit(camera);
  const grade = gradeSettings;
  adaptExposure(grade, dt);
  if (renderFrameState.framesSinceReset < 2) {
    postPipeline.cut();
  }
  trackOwnVehicle();
  if (postPipeline.useTaa && pose.height < 40) {
    trackTraffic(pose.position);
  }
  postPipeline.run(camera, grade);
}
