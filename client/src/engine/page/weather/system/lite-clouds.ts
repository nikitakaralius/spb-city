import { vectorLength } from '../../../shared/math/vector-length.ts';
import liteCloudDomeFragment from '../../shaders/lite/lite-cloud-dome.frag.wgsl';
import { cloudParamsByTimeOfDay, cloudParamsByWeather } from '../sky.ts';
import { lerp } from '../../../shared/math/scalar.ts';
import { CLOUD_WIND } from './cloud-state.ts';
import type { EngineMaterial } from '../../render/materials.ts';
import type { Vector3, WebGLRenderTarget } from 'three';
import type { WeatherParts, WeatherStep } from '../system.ts';

const LITE_DOME_SIZE = 1024;

/** простой купол облаков для слабых устройств: рисуется полосами в две текстуры по очереди */
export function createLiteClouds({
  three,
  makeMaterial,
  compileFirst,
  uniforms,
  fullscreenVertex,
  noDepth,
  pass,
  skyVariant,
  weather,
  cloudUniforms,
  cloudParams,
  domeCaptures,
  clouds,
  copyLight,
  shiftCaptures,
  materials,
  meshes,
  buildPrecipitation,
  stepPrecipitation,
}: WeatherParts & {
  buildPrecipitation: () => void;
  stepPrecipitation: WeatherStep;
}) {
  const liteEye = new three.Vector3();
  let liteSlice = -1;
  let hasLiteDome = 0;
  let liteTime = 0;
  let liteCloudTop = 0;
  let liteDomeMaterial: EngineMaterial | undefined;
  let liteTargets: WebGLRenderTarget[];
  let domeBlend = 1;
  let lastCoverage = 0;
  let lastSkyVariant = -1;
  let lastKind = '';
  const prepare = () => {
    liteDomeMaterial = makeMaterial(fullscreenVertex, liteCloudDomeFragment, cloudUniforms, noDepth);
    if (compileFirst && !materials.noise) {
      compileFirst([]);
    }
    const blankTexture = new three.DataTexture(new Uint8Array(4), 1, 1);
    blankTexture.needsUpdate = true;
    if (!uniforms.uClA.value) {
      uniforms.uClA.value = uniforms.uClB.value = uniforms.uClS.value = blankTexture;
    }
  };
  const startDome = (now: number, eye: Vector3) => {
    liteTargets ||= [0, 1].map(
      () =>
        new three.WebGLRenderTarget(LITE_DOME_SIZE, LITE_DOME_SIZE, {
          minFilter: three.LinearFilter,
          magFilter: three.LinearFilter,
          depthBuffer: false,
        }),
    );
    liteSlice = 0;
    copyLight();
    const lift = Math.max(0, eye.y + 550 - cloudParams[0]);
    cloudUniforms.uK0.value.set(cloudParams[0] + lift, cloudParams[1] + lift, cloudParams[2], cloudParams[3]);
    cloudUniforms.uK1.value.set(cloudParams[4], cloudParams[5], cloudParams[6], cloudParams[7]);
    cloudUniforms.uO.value.set(eye.x - CLOUD_WIND[0] * now + clouds.offset[0], eye.y, eye.z - CLOUD_WIND[1] * now + clouds.offset[1]);
    lastSkyVariant = skyVariant();
    lastCoverage = cloudParams[2];
    lastKind = weather.now;
    liteEye.copy(eye);
    liteTime = now;
    liteCloudTop = cloudParams[0] + lift + 420;
  };
  const drawSlices = () => {
    const target = liteTargets[0];
    const sliceHeight = LITE_DOME_SIZE / 16;
    do {
      target.scissorTest = true;
      target.scissor.set(0, liteSlice * sliceHeight, LITE_DOME_SIZE, sliceHeight);
      pass(liteDomeMaterial!, target);
    } while (++liteSlice < 16 && (weather.fast || weather.isFrozen));
    if (liteSlice > 15) {
      const isFirst = !hasLiteDome;
      liteSlice = -1;
      hasLiteDome = 1;
      liteTargets.reverse();
      weather.cloudHeight = liteCloudTop;
      const previous = domeCaptures.older;
      domeCaptures.older = domeCaptures.newer;
      domeCaptures.newer = previous;
      previous.eyePosition.copy(liteEye);
      previous.capturedAt = liteTime;
      if (isFirst) {
        domeCaptures.older.eyePosition.copy(liteEye);
        domeCaptures.older.capturedAt = liteTime;
      }
      uniforms.uClB.value = liteTargets[1].texture;
      uniforms.uClA.value = liteTargets[isFirst ? 1 : 0].texture;
      domeBlend = isFirst ? 1 : 0;
      clouds.domeFrames = 0;
    }
  };
  return (dt: number, eye: Vector3) => {
    const now = performance.now() / 1000;
    if (!liteDomeMaterial) {
      prepare();
    }
    if (!meshes.rain) {
      buildPrecipitation();
    }
    stepPrecipitation(dt, eye);
    if (!liteDomeMaterial!.userData.ok.isReady) {
      return;
    }
    const goalParams = (weather.now == 'clear' && cloudParamsByTimeOfDay[weather.timeOfDay!]?.[0]) || cloudParamsByWeather[weather.now];
    const ease = 1 - Math.exp(-dt * (weather.fast ? 60 : 1.6));
    for (let i = 0; i < 8; i++) {
      cloudParams[i] = lerp(cloudParams[i], goalParams[i], ease);
    }
    domeBlend = Math.min(1, domeBlend + dt / (weather.fast || weather.isFrozen ? 0.1 : 1.2));
    const lightChange =
      cloudUniforms.uSunC.value.distanceTo(uniforms.uSunC.value) + cloudUniforms.uHor.value.distanceTo(uniforms.uHor.value) * 2;
    const isStale =
      !hasLiteDome || vectorLength(uniforms.uCb.value.x, uniforms.uCb.value.z) > 0.35 || (skyVariant() != lastSkyVariant && !skyVariant());
    if (
      liteSlice < 0 &&
      domeBlend >= 1 &&
      (isStale ||
        lightChange > 0.01 + 0.03 * cloudUniforms.uSunC.value.length() ||
        Math.abs(cloudParams[2] - lastCoverage) > 0.015 ||
        weather.now != lastKind ||
        cloudUniforms.uSun.value.distanceToSquared(uniforms.uSun.value) > 0.0001)
    ) {
      startDome(now, eye);
    }
    if (liteSlice >= 0) {
      drawSlices();
    }
    uniforms.uClP.value.w = 0;
    uniforms.uCx.value.set(
      domeBlend,
      lerp(uniforms.uCx.value.y, hasLiteDome, weather.fast || weather.isFrozen ? 0.3 : 1 - Math.exp(-dt * 2.5)),
    );
    shiftCaptures(now, eye, weather.cloudHeight);
  };
}
