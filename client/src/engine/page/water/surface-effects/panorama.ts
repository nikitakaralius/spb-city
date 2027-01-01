import { PerspectiveCamera } from 'three';
import { vectorLength } from '../../../shared/math/vector-length.ts';
import { applyObliqueClipPlane, clipState } from '../../render/reflection.ts';
import { sea } from '../waves.ts';
import type { CreateColorTarget } from '../surface-effects.ts';
import type { PassCamera } from '../../render/draw-pass.ts';
import type { Player } from '../../player/placement.ts';
import type { RawShaderMaterial, Vector3, WebGLRenderTarget } from 'three';
import type { ScreenPass } from '../../render/exposure.ts';
import type { SharedUniforms } from '../../render/shared-uniforms.ts';
import type { Sky } from '../../render/time-of-day.ts';
import type { WaterUniforms } from './water-uniforms.ts';
import type { Renderer } from '../../gpu/renderer.ts';

const FACE_WIDTH = 512;
const FACE_HEIGHT = 256;
const HORIZON_OFFSET = -0.015;

/** при смене этой строки освещение изменилось и отражения пора перерисовать */
const lightKeyOf = (conditions: Sky) =>
  [
    (conditions.sun[0] * 4) | 0,
    (conditions.horizon[0] * 24) | 0,
    (conditions.zenith[2] * 24) | 0,
    (conditions.night * 8) | 0,
    (conditions.win * 4) | 0,
    (conditions.wet * 6) | 0,
  ].join();

/** панорама отражений: четыре стороны света, за раз обновляется одна, самая устаревшая */
interface PanoramaParts {
  isMobile: boolean;
  useObliqueClip: boolean;
  getPanoInterval: () => number;
  renderer: Renderer;
  globalUniforms: SharedUniforms;
  uniforms: WaterUniforms;
  makeTarget: CreateColorTarget;
  runPass: ScreenPass;
  blurMaterial: RawShaderMaterial;
  player: Player;
  isWater: (x: number, y: number) => boolean;
}

/** рисует сцену этой камерой; true, если часть шейдеров ещё не готова */
type RenderScene = (pass: string, camera: PassCamera) => unknown;

export function createWaterPanorama({
  isMobile,
  useObliqueClip,
  getPanoInterval,
  renderer,
  globalUniforms,
  uniforms,
  makeTarget,
  runPass,
  blurMaterial,
  player,
  isWater,
}: PanoramaParts) {
  let panoTarget: WebGLRenderTarget | null = null;
  let panoBlurTarget: WebGLRenderTarget | null = null;
  let isWaterNearby = false;
  let waterCheckCountdown = 0;
  let lastPanoTime = 0;
  let stalestScore = 1;
  const panoFaces = [0, 1, 2, 3].map(() => ({
    x: 1000000000,
    y: 0,
    z: 0,
    topSlope: 0.5,
    a: -1000000000,
    lightKey: '',
    w: 0,
  }));
  const mirrorCamera = new PerspectiveCamera(90, 1, 0.5, 3500);
  mirrorCamera.rotation.order = 'YXZ';
  mirrorCamera.matrixAutoUpdate = false;
  const checkWaterNearby = () => {
    if (--waterCheckCountdown < 0) {
      waterCheckCountdown = 12;
      isWaterNearby = sea.floodAmount > 0.3;
      for (let i = 0; i < 7 && !isWaterNearby; i++) {
        for (const distance of [6, 18, 45, 90, 170, 320]) {
          const angle = player.yaw + (i - 3) * 0.26;
          if (isWater(player.x + Math.sin(angle) * distance, player.y + Math.cos(angle) * distance)) {
            isWaterNearby = true;
            break;
          }
        }
      }
    }
  };
  /** номер самой устаревшей стороны или -1, её оценка остаётся в stalestScore */
  const findStalestFace = (cameraPos: Vector3, waterLevel: number, now: number, lightKey: string) => {
    const heightAboveWater = cameraPos.y - waterLevel;
    let stalestFace = -1;
    stalestScore = 1;
    const tolerance = 1.1 + heightAboveWater * 0.05;
    for (let i = 0; i < 4; i++) {
      const face = panoFaces[i];
      const movedScore =
        vectorLength(cameraPos.x - face.x, (2 * waterLevel - cameraPos.y - face.y) * 1.5, cameraPos.z - face.z) / tolerance;
      const facing = Math.cos(player.yaw - i * 1.5708);
      const weight = facing > 0.1 ? 1 : facing > -0.45 ? 0.45 : 0.06;
      let score = movedScore * weight;
      if (now - face.a > 100000000) {
        score = 1000000 * weight;
      } else {
        if (face.lightKey != lightKey) {
          score = Math.max(score, weight * 4);
        }
        if (now - face.a > 420) {
          score = Math.max(score, weight * 1.5);
        }
      }
      if (score > stalestScore) {
        stalestScore = score;
        stalestFace = i;
      }
    }
    return stalestFace;
  };
  const aimMirrorCamera = (cameraPos: Vector3, mirrorY: number, faceYaw: number, topSlope: number, viewHeight: number) => {
    mirrorCamera.position.set(cameraPos.x, mirrorY, cameraPos.z);
    mirrorCamera.rotation.set(0, -faceYaw, 0);
    mirrorCamera.updateMatrix();
    mirrorCamera.matrixWorld.copy(mirrorCamera.matrix);
    mirrorCamera.matrixWorldInverse.copy(mirrorCamera.matrix).invert();
    const halfSize = 0.5;
    mirrorCamera.projectionMatrix.makePerspective(-halfSize, halfSize, topSlope * halfSize, HORIZON_OFFSET * halfSize, halfSize, 3500);
    mirrorCamera.projectionMatrixInverse.copy(mirrorCamera.projectionMatrix).invert();
    mirrorCamera.fov = (Math.atan((0.005 * viewHeight) / 1.2) * 360) / Math.PI;
  };
  const drawFace = (faceIndex: number, cameraPos: Vector3, waterLevel: number, renderScene: RenderScene) => {
    globalUniforms.uVP.value.multiplyMatrices(mirrorCamera.projectionMatrix, mirrorCamera.matrixWorldInverse);
    globalUniforms.uIVP.value.copy(globalUniforms.uVP.value).invert();
    globalUniforms.uCam.value.copy(mirrorCamera.position);
    globalUniforms.uClip.value = 9 + waterLevel + 0.15;
    if (useObliqueClip) {
      applyObliqueClipPlane(globalUniforms.uVP.value, mirrorCamera, waterLevel + 0.15);
    }
    const previousFast = globalUniforms.uFast.value;
    globalUniforms.uFast.value = 1;
    panoTarget!.viewport.set(faceIndex * FACE_WIDTH, 0, FACE_WIDTH, FACE_HEIGHT);
    panoTarget!.scissor.set(faceIndex * FACE_WIDTH, 0, FACE_WIDTH, FACE_HEIGHT);
    panoTarget!.scissorTest = true;
    renderer.setRenderTarget(panoTarget);
    renderer.setClearColor(16777215, 1);
    renderer.clear();
    if (renderScene('r', mirrorCamera)) {
      panoFaces[faceIndex].lightKey = '';
    }
    globalUniforms.uFast.value = previousFast;
    globalUniforms.uClip.value = 0;
    clipState.on = 0;
    globalUniforms.uCam.value.copy(cameraPos);
    blurMaterial.uniforms.tA.value = panoTarget!.texture;
    blurMaterial.uniforms.uS.value = 0.13;
    runPass(blurMaterial, panoBlurTarget);
  };
  const refreshFace = (faceIndex: number, cameraPos: Vector3, waterLevel: number, renderScene: RenderScene, now: number, viewHeight: number, lightKey: string) => {
    const heightAboveWater = cameraPos.y - waterLevel;
    lastPanoTime = now;
    panoTarget ??= makeTarget(FACE_WIDTH * 4, FACE_HEIGHT, {
      depthBuffer: true,
    });
    panoBlurTarget ??= makeTarget(FACE_WIDTH * 2, FACE_HEIGHT >> 1);
    const face = panoFaces[faceIndex];
    const mirrorY = 2 * waterLevel - cameraPos.y;
    const faceYaw = (faceIndex * Math.PI) / 2;
    face.x = cameraPos.x;
    face.y = mirrorY;
    face.z = cameraPos.z;
    face.a = now;
    face.lightKey = lightKey;
    face.topSlope = Math.min(1.3, 0.42 + heightAboveWater * 0.012 + (sea.floodAmount > 0.3 ? 0.5 : 0));
    aimMirrorCamera(cameraPos, mirrorY, faceYaw, face.topSlope, viewHeight);
    drawFace(faceIndex, cameraPos, waterLevel, renderScene);
  };
  function updatePanorama(cameraPos: Vector3, waterLevel: number, renderScene: RenderScene, now: number, viewHeight: number, conditions: Sky) {
    const heightAboveWater = cameraPos.y - waterLevel;
    checkWaterNearby();
    const isActive = isWaterNearby && heightAboveWater < 95;
    const lightKey = lightKeyOf(conditions);
    if (isActive) {
      const stalestFace = findStalestFace(cameraPos, waterLevel, now, lightKey);
      if (
        stalestFace >= 0 &&
        (now - lastPanoTime > (isMobile ? (heightAboveWater > 25 ? 20 : 14) : getPanoInterval()) || stalestScore >= 10000)
      ) {
        refreshFace(stalestFace, cameraPos, waterLevel, renderScene, now, viewHeight, lightKey);
      }
    }
    for (let i = 0; i < 4; i++) {
      const face = panoFaces[i];
      const drift = vectorLength(cameraPos.x - face.x, cameraPos.z - face.z, (2 * waterLevel - cameraPos.y - face.y) * 2);
      const targetWeight = now - face.a > 100000000 ? 0 : Math.max(0, Math.min(1, (26 + heightAboveWater - drift) / 14));
      uniforms.uPw.value.setComponent(i, (face.w = face.w + (targetWeight - face.w) * 0.12 || 0));
      uniforms.uPn.value[i].set(face.x, face.y, face.z, face.topSlope);
    }
    if (panoTarget) {
      uniforms.uRefl.value = panoTarget!.texture;
      uniforms.uReB.value = panoBlurTarget!.texture;
    }
  }
  return updatePanorama;
}
