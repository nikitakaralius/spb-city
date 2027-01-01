import { cloudParamsByTimeOfDay, cloudParamsByWeather } from '../sky.ts';
import { lerp } from '../../../shared/math/scalar.ts';
import { CLOUD_WIND } from './cloud-state.ts';
import type { Vector3, WebGLRenderTarget } from 'three';
import type { WeatherParts } from '../system.ts';

/** объёмные облака: купол дорисовывается полосами за несколько кадров */
export function createVolumeClouds({
  three,
  uniforms,
  pass,
  settings,
  qualityLevel,
  player,
  weather,
  cloudUniforms,
  cloudParams,
  domeCaptures,
  clouds,
  copyLight,
  shiftCaptures,
  materials,
  isBakingNoise,
  updateCloudShadow,
}: WeatherParts & {
  isBakingNoise: (hasFineClouds: number) => boolean;
  updateCloudShadow: (now: number, eye: Vector3, domeSize: number) => void;
}) {
  let olderDome: WebGLRenderTarget | null = null;
  let newerDome: WebGLRenderTarget | null = null;
  let workingDome: WebGLRenderTarget | null = null;
  let domeSize = 0;
  let domeRow = 0;
  let jitterFrame = 0;
  const resizeDomes = (wantedDomeSize: number) => {
    const makeDomeTarget = () =>
      new three.WebGLRenderTarget(wantedDomeSize, wantedDomeSize, {
        type: three.HalfFloatType,
        minFilter: three.LinearFilter,
        magFilter: three.LinearFilter,
        depthBuffer: false,
      });
    const oldTargets = [olderDome, newerDome, workingDome];
    olderDome = makeDomeTarget();
    newerDome = makeDomeTarget();
    workingDome = makeDomeTarget();
    for (const target of [olderDome, newerDome, workingDome]) {
      pass(null, target);
    }
    oldTargets.forEach((oldTarget) => oldTarget && oldTarget.dispose());
    domeSize = wantedDomeSize;
    domeRow = 0;
    clouds.domeFrames = 0;
    clouds.urgentFrames = 3;
  };
  const startDome = (now: number, eye: Vector3, hasFineClouds: number) => {
    copyLight();
    if (weather.day) {
      weather.day(cloudUniforms);
    }
    const lift = Math.max(0, eye.y + 550 - cloudParams[0]);
    cloudUniforms.uK0.value.set(
      cloudParams[0] + lift,
      cloudParams[1] + lift,
      cloudParams[2] - 0.3 * (weather.cloudProximity || 0),
      cloudParams[3],
    );
    cloudUniforms.uK1.value.set(cloudParams[4], cloudParams[5], cloudParams[6], cloudParams[7]);
    domeCaptures.working.eyePosition.copy(eye);
    domeCaptures.working.capturedAt = now;
    cloudUniforms.uO.value.set(eye.x - CLOUD_WIND[0] * now + clouds.offset[0], eye.y, eye.z - CLOUD_WIND[1] * now + clouds.offset[1]);
    cloudUniforms.uK2.value.set(weather.aurora, now, -CLOUD_WIND[0] * now + clouds.offset[0], -CLOUD_WIND[1] * now + clouds.offset[1]);
    cloudUniforms.uJ.value = ++jitterFrame % 16;
    const inverseHeight = 1 / Math.max(300, weather.cloudHeight - eye.y);
    const age = now - domeCaptures.newer.capturedAt;
    cloudUniforms.uPv.value = newerDome!.texture;
    cloudUniforms.uAc.value.set(
      (eye.x - domeCaptures.newer.eyePosition.x - CLOUD_WIND[0] * age) * inverseHeight,
      0,
      (eye.z - domeCaptures.newer.eyePosition.z - CLOUD_WIND[1] * age) * inverseHeight,
      clouds.urgentFrames > 0 || clouds.domeFrames < 2 ? 0 : 0.72,
    );
    cloudUniforms.uNs.value = hasFineClouds ? (qualityLevel() > 2 ? 84 : 60) : 34;
    weather.cloudHeight = cloudParams[0] + lift + 420;
  };
  const finishDome = () => {
    domeRow = 0;
    const recycled = olderDome;
    olderDome = newerDome;
    newerDome = workingDome;
    workingDome = recycled;
    const previous = domeCaptures.older;
    domeCaptures.older = domeCaptures.newer;
    domeCaptures.newer = domeCaptures.working;
    domeCaptures.working = previous;
    clouds.domeFrames++;
    if (clouds.urgentFrames > 0) {
      clouds.urgentFrames--;
    }
    uniforms.uClA.value = olderDome!.texture;
    uniforms.uClB.value = newerDome!.texture;
  };
  return (dt: number, eye: Vector3) => {
    const now = performance.now() / 1000;
    const goalParams = (weather.now == 'clear' && cloudParamsByTimeOfDay[weather.timeOfDay!]?.[0]) || cloudParamsByWeather[weather.now];
    const ease = 1 - Math.exp(-dt * (weather.fast ? 60 : 0.9));
    for (let i = 0; i < 8; i++) {
      cloudParams[i] = lerp(cloudParams[i], goalParams[i], ease);
    }
    weather.aurora = lerp(weather.aurora, weather.now == 'aurora' ? 1 : 0, ease);
    const hasFineClouds = settings.clouds;
    if (isBakingNoise(hasFineClouds)) {
      return;
    }
    const wantedDomeSize = hasFineClouds ? (qualityLevel() > 2 ? 1536 : 1024) : 512;
    if (wantedDomeSize != domeSize) {
      resizeDomes(wantedDomeSize);
    }
    updateCloudShadow(now, eye, wantedDomeSize);
    if (
      cloudUniforms.uSunC.value.distanceTo(uniforms.uSunC.value) > 0.04 + 0.05 * cloudUniforms.uSunC.value.length() ||
      cloudUniforms.uHor.value.distanceTo(uniforms.uHor.value) > 0.01 + 0.05 * cloudUniforms.uHor.value.length() ||
      Math.abs(cloudParams[2] - goalParams[2]) > 0.02 ||
      Math.abs(weather.aurora - (weather.now == 'aurora' ? 1 : 0)) > 0.05
    ) {
      clouds.urgentFrames = Math.max(clouds.urgentFrames, 2);
    }
    const sliceCount = clouds.domeFrames
      ? clouds.urgentFrames > 0
        ? hasFineClouds
          ? 6
          : 8
        : Math.max(
            8,
            Math.min(hasFineClouds ? 48 : 72, (player.eyeHeight > 60 || weather.now == 'storm' ? 0.9 : 1.6) / Math.max(dt, 0.004)),
          ) | 0
      : 2;
    if (!domeRow) {
      startDome(now, eye, hasFineClouds);
    }
    const rowsPerStep = Math.ceil(domeSize / sliceCount);
    workingDome!.scissorTest = true;
    workingDome!.scissor.set(0, domeRow, domeSize, Math.min(rowsPerStep, domeSize - domeRow));
    pass(materials.dome!, workingDome!);
    domeRow += rowsPerStep;
    if (domeRow >= domeSize) {
      finishDome();
    }
    uniforms.uCx.value.set(
      clouds.domeFrames > 1 ? Math.min(1, (domeRow || 0) / domeSize) : 1,
      lerp(
        uniforms.uCx.value.y,
        clouds.domeFrames ? 1 : 0,
        weather.fast || weather.isFrozen ? 0.12 : 1 - Math.exp(-Math.min(1, now - (weather.lastStepTime || now)) * 2.5),
      ),
    );
    weather.lastStepTime = now;
    shiftCaptures(now, eye, weather.cloudHeight);
  };
}
