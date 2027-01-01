import {
  DepthTexture,
  LessEqualCompare,
  LinearFilter,
  Matrix4,
  OrthographicCamera,
  RedFormat,
  UnsignedByteType,
  UnsignedIntType,
  UnsignedShortType,
  Vector3,
  WebGLRenderTarget,
} from 'three';
import { vectorLength } from '../../shared/math/vector-length.ts';
import { quality } from '../boot/quality.ts';
import wallVertex from '../shaders/wall.vert.glsl';
import genericVertex from '../shaders/surface/generic.vert.glsl';
import { gs } from '../ui/graphics-settings.ts';
import { createShadowCascades } from './shadow-cascades/create-shadow-cascades.ts';
import { createStreamingShadowCascades } from './shadow-cascades/create-streaming-shadow-cascades.ts';
import personVertex from '../people/shaders/person.vert.glsl';
import { sharedUniforms } from './shared-uniforms.ts';
import { isMobile, renderer } from './renderer.ts';
import { shaderIdOf, sharedMaterials } from './materials.ts';
import { pendingTickets, requestShader } from './shader-queue.ts';
import { isLightDesktop, qualityLevel, qualityLevelState, updateScheduler } from '../boot/quality-level.ts';
import { detailTiles, tiles } from '../tiles/tile-streaming.ts';
import { player } from '../player/placement.ts';
import { renderFrameState, waterProbe } from './render-frame.ts';
import { drawPass } from './draw-pass.ts';
import { landmarkEntries, setLandmarkLevel } from '../landmarks/landmark-lod.ts';
import type { BatchState } from './draw-batching/batch-state.ts';
import type { EngineMesh } from './draw-batching.ts';
import type { ShadowCascades } from './shadow-cascades/create-shadow-cascades.ts';
import type { StreamingShadowCascades } from './shadow-cascades/create-streaming-shadow-cascades.ts';
import type { Texture } from 'three';
import type { LandmarkEntry } from './landmark-streaming/create-landmark-streamer.ts';

export const shadowMapsState = {
  hasSimpleShadowMaterials: 0,
};

export const simpleShadowDefine = `#define S1
`;

let startedWeakOnMobile: boolean;

export function readShadowMode() {
  startedWeakOnMobile = isMobile && quality.weak;
}

export const useSimpleShadows = () => startedWeakOnMobile && gs.shadow < 1.5 && gs.gi < 1.5;

/** переводит материалы на полные тени по мере готовности */
export const upgradeSimpleShadows = () => {
  shadowMapsState.hasSimpleShadowMaterials = 0;
  for (const ticket of pendingTickets) {
    if (ticket.usesSimpleShadows) {
      ticket.w = 0;
    }
  }
  for (const material of sharedMaterials.values()) {
    if (material.s1) {
      const ticket = requestShader(...material.s1);
      const upgradeMaterial = () => {
        if (material.s1) {
          material.s1 = null;
          material.fragmentShader = material.fragmentShader.replace(simpleShadowDefine, '');
          material.needsUpdate = true;
          material.ok_ = material.userData.ok = ticket;
        }
      };
      const previousCallback = ticket.onReady;
      ticket.want(material.ok_.r ? 1.2 : material.ok_.w);
      if (ticket.r || !material.ok_.r) {
        upgradeMaterial();
      } else {
        ticket.onReady = () => {
          if (previousCallback) {
            previousCallback();
          }
          upgradeMaterial();
        };
      }
    }
  }
};

let sharedShadowColor: Texture | null = null;

/** карта теней с камерой солнца */
/** Карта теней одного каскада: свет вблизи, средний и дальний. */
export interface ShadowMap {
  r: WebGLRenderTarget;
  /** последняя целиком нарисованная карта */
  ok?: WebGLRenderTarget;
  mapSize: number;
  camera: OrthographicCamera;
  spareCamera?: OrthographicCamera;
  halfSize?: number;
  skippedFrames?: number;
  center?: Vector3 | null;
  drawnFrame?: number;
  sceneVersion?: number;
  sunDirection?: Vector3;
}

export const createShadowMap = (size: number, cascadeIndex?: number): ShadowMap => {
  const target = new WebGLRenderTarget(size, size, {
    depthBuffer: true,
    format: RedFormat,
    type: UnsignedByteType,
  });
  if (sharedShadowColor && (sharedShadowColor.image as { width: number }).width == size) {
    target.texture = sharedShadowColor;
  } else {
    sharedShadowColor = target.texture;
  }
  target.depthTexture = new DepthTexture(size, size, cascadeIndex || size < 2048 || !isMobile ? UnsignedShortType : UnsignedIntType);
  target.depthTexture.compareFunction = LessEqualCompare;
  target.depthTexture.magFilter = target.depthTexture.minFilter = LinearFilter;
  return {
    r: target,
    mapSize: size,
    camera: new OrthographicCamera(),
  };
};

export const shadowMapSize: (cascadeIndex?: number) => number = () => (qualityLevel || !isMobile ? 2048 : quality.shadowMapSize);

export const updateShadowTexel = () => sharedUniforms.uTx.value.set(0.05, 0.18, 0.8).multiplyScalar(2048 / shadowMapSize());

export let shadowMaps: ShadowMap[];

export function startShadowMaps() {
  shadowMaps = [0, 1, 2].map((cascadeIndex) => createShadowMap(shadowMapSize(cascadeIndex), cascadeIndex));
  shadowMaps.forEach((shadowMap, cascadeIndex) => (sharedUniforms[('uS' + cascadeIndex) as 'uS0'].value = shadowMap.r.depthTexture));
  updateShadowTexel();
}

let shadowBiasMatrix: Matrix4;

const shadowRefreshFrames = [
  [7, 150],
  [5, 45],
  [3, 9],
];

let areShadowsCleared = false;

export const plainShadowMode = {
  isEnabled: 0,
};

export const isMovingCaster = (mesh: EngineMesh, meshInfo: BatchState, isFromTile: number) => {
  if (isFromTile || meshInfo.lod || meshInfo.lastShadowCascade == 2) {
    return false;
  }
  if (meshInfo.casterKind === undefined) {
    const shaderId = +meshInfo.mainMaterial.userData.shaderKey.split('|')[0];
    meshInfo.casterKind =
      shaderId == shaderIdOf(genericVertex) || shaderId == shaderIdOf(wallVertex) ? 0 : shaderId == shaderIdOf(personVertex) ? 2 : 1;
  }
  if (meshInfo.casterKind == 2) {
    const sphere = mesh.geometry.boundingSphere;
    return !!sphere && vectorLength(sphere.center.x - player.x, sphere.center.z + player.y) - sphere.radius < 16;
  }
  return meshInfo.casterKind == 1;
};

export let mobileShadowCascades: ShadowCascades;

export let streamingShadowCascades: StreamingShadowCascades;

let cascadeCenters: Vector3[];

let shadowViewDirection: Vector3;

export function startShadowCascades() {
  shadowBiasMatrix = new Matrix4().set(0.5, 0, 0, 0.5, 0, 0.5, 0, 0.5, 0, 0, 0.5, 0.5, 0, 0, 0, 1);
  mobileShadowCascades = createShadowCascades({
    shadowMaps,
    mkSM: createShadowMap,
    sharedUniforms,
    renderer,
    draw: drawPass,
    getLandmarks: () => landmarkEntries,
    lmSet: (landmark: LandmarkEntry, level: number) => setLandmarkLevel(landmark, level),
    bias: shadowBiasMatrix,
  });
  streamingShadowCascades = createStreamingShadowCascades({
    shadowMaps,
    mkSM: createShadowMap,
    sharedUniforms,
    renderer,
    draw: drawPass,
    getLandmarks: () => landmarkEntries,
    lmSet: (landmark: LandmarkEntry, level: number) => setLandmarkLevel(landmark, level),
    bias: shadowBiasMatrix,
  });
  cascadeCenters = [new Vector3(), new Vector3(), new Vector3()];
  shadowViewDirection = new Vector3();
}

const shadowSkipState = {
  skippedFrames: 0,
};

/** обновляет карты теней по качеству и движению */
export function drawShadows() {
  const level = isLightDesktop() ? 0 : qualityLevel;
  const sunDirection = sharedUniforms.uSun.value;
  const isLowMobile = isMobile && !qualityLevel;
  const cascadeSizes =
    player.eyeHeight > (isLowMobile ? 45 : 150) ? [90, 420, isLowMobile ? 1800 : 2600] : [32, 150, isLowMobile ? 650 : 850];
  const viewDirection = new Vector3(-Math.sin(player.yaw) * -1, 0, -Math.cos(player.yaw));
  const tileVersion = tiles.size * 1000 + detailTiles.size;
  if (qualityLevelState.economyLevel > 1) {
    if (!areShadowsCleared) {
      areShadowsCleared = true;
      renderer.setClearColor(16777215, 1);
      for (const shadowMap of shadowMaps) {
        renderer.setRenderTarget(shadowMap.r);
        renderer.clear();
      }
    }
    return;
  }
  if (isMobile && !qualityLevel) {
    if (areShadowsCleared) {
      mobileShadowCascades.reset();
    }
    areShadowsCleared = false;
    return mobileShadowCascades.frame({
      sunDirection,
      halfSizes: cascadeSizes,
      sceneVersion: tileVersion,
      frame: renderFrameState.framesSinceReset,
      rest: updateScheduler.now ? 4 : Math.max(1, updateScheduler.frameDivisor - 1),
      fly: player.eyeHeight > 45,
      getCenter: (unusedCascade, halfSize: number) =>
        new Vector3(player.x, Math.max(0, Math.min(player.eyeHeight, 40) * 0.3), -player.y).addScaledVector(viewDirection, halfSize * 0.62),
    });
  }
  mobileShadowCascades.free();
  if (!isMobile && !plainShadowMode.isEnabled) {
    if (areShadowsCleared) {
      streamingShadowCascades.reset();
    }
    areShadowsCleared = false;
    shadowViewDirection.copy(viewDirection);
    const isReflectionPending = waterProbe.isVisible && !waterProbe.drew;
    const skipState = shadowSkipState;
    const shouldSkipNear =
      !level &&
      renderFrameState.framesSinceReset > 9 &&
      (skipState.skippedFrames < Math.max(1, updateScheduler.frameDivisor - 1) ||
        (updateScheduler.now && skipState.skippedFrames < 4) ||
        (streamingShadowCascades.job && skipState.skippedFrames < 2));
    if (shouldSkipNear) {
      skipState.skippedFrames++;
    } else {
      skipState.skippedFrames = 0;
    }
    return streamingShadowCascades.frame({
      sunDirection,
      halfSizes: cascadeSizes,
      sceneVersion: tileVersion,
      frame: renderFrameState.framesSinceReset,
      qualityLevel: level,
      composeInterval: [6, 4, 3][level],
      near: !shouldSkipNear,
      wait: isReflectionPending || (!level && !shouldSkipNear),
      getCenter: (cascadeIndex: number, halfSize: number) =>
        cascadeCenters[cascadeIndex]
          .set(player.x, Math.max(0, Math.min(player.eyeHeight, 40) * 0.3), -player.y)
          .addScaledVector(shadowViewDirection, halfSize * 0.62),
    });
  }
  streamingShadowCascades.free();
  areShadowsCleared = false;
  let isFarCascadeDrawn = false;
  for (const cascadeIndex of level ? [0, 1, 2] : [1, 2, 0]) {
    const { r: target, camera: sunCamera } = shadowMaps[cascadeIndex];
    const shadowMap = shadowMaps[cascadeIndex];
    const halfSize = cascadeSizes[cascadeIndex];
    const texelSize = (2 * halfSize) / shadowMap.mapSize;
    if (
      !cascadeIndex &&
      !level &&
      shadowMap.halfSize == halfSize &&
      renderFrameState.framesSinceReset > 9 &&
      (shadowMap.skippedFrames! < Math.max(1, updateScheduler.frameDivisor - 1) ||
        (updateScheduler.now && shadowMap.skippedFrames! < 4) ||
        (isFarCascadeDrawn && shadowMap.skippedFrames! < 2))
    ) {
      shadowMap.skippedFrames!++;
      continue;
    }
    if (!cascadeIndex) {
      shadowMap.halfSize = halfSize;
      shadowMap.skippedFrames = 0;
    }
    const center = new Vector3(player.x, Math.max(0, Math.min(player.eyeHeight, 40) * 0.3), -player.y).addScaledVector(
      viewDirection,
      halfSize * 0.62,
    );
    if (cascadeIndex && renderFrameState.framesSinceReset > 9 && shadowMap.center && shadowMap.halfSize == halfSize) {
      const age = renderFrameState.framesSinceReset - shadowMap.drawnFrame!;
      const drift = shadowMap.center.distanceTo(center) / halfSize;
      if (
        !(
          age > shadowRefreshFrames[level][cascadeIndex - 1] ||
          drift > 0.09 ||
          (shadowMap.sceneVersion != tileVersion && age > 12) ||
          (shadowMap.sunDirection!.dot(sunDirection) < 0.99999 && age > 3)
        ) ||
        ((isFarCascadeDrawn ||
          (qualityLevel && waterProbe.isVisible && !waterProbe.drew && age < shadowRefreshFrames[level][cascadeIndex - 1] + 3)) &&
          drift < 0.25 &&
          age < shadowRefreshFrames[level][cascadeIndex - 1] * 2)
      ) {
        continue;
      }
    }
    if (cascadeIndex) {
      isFarCascadeDrawn = true;
      shadowMap.center = center.clone();
      shadowMap.drawnFrame = renderFrameState.framesSinceReset;
      shadowMap.halfSize = halfSize;
      shadowMap.sceneVersion = tileVersion;
      shadowMap.sunDirection = sunDirection.clone();
    }
    sunCamera.left = sunCamera.bottom = -halfSize;
    sunCamera.right = sunCamera.top = halfSize;
    sunCamera.near = cascadeIndex ? 1 : 600;
    sunCamera.far = cascadeIndex ? 3200 : 1900;
    sunCamera.up.set(0, 1, 0);
    sunCamera.position.copy(sunDirection).multiplyScalar(1500);
    sunCamera.lookAt(0, 0, 0);
    sunCamera.updateMatrixWorld();
    const snappedCenter = center.clone().applyMatrix4(sunCamera.matrixWorldInverse.copy(sunCamera.matrixWorld).invert());
    snappedCenter.x = Math.round(snappedCenter.x / texelSize) * texelSize;
    snappedCenter.y = Math.round(snappedCenter.y / texelSize) * texelSize;
    snappedCenter.z = 0;
    snappedCenter.applyMatrix4(sunCamera.matrixWorld);
    sunCamera.position.copy(snappedCenter);
    sunCamera.position
      .addScaledVector(sunDirection, -sunDirection.dot(sunCamera.position))
      .addScaledVector(sunDirection, sunDirection.dot(center) + 1500);
    sunCamera.updateMatrixWorld();
    sunCamera.updateProjectionMatrix();
    sunCamera.matrixWorldInverse.copy(sunCamera.matrixWorld).invert();
    sharedUniforms.uVP.value.multiplyMatrices(sunCamera.projectionMatrix, sunCamera.matrixWorldInverse);
    sharedUniforms[('uM' + cascadeIndex) as 'uM0'].value.multiplyMatrices(shadowBiasMatrix, sharedUniforms.uVP.value);
    if (cascadeIndex) {
      for (const landmark of landmarkEntries) {
        landmark.mesh.userData.isHidden = !setLandmarkLevel(landmark, Math.max(landmark.level, cascadeIndex + 1));
      }
    }
    renderer.setRenderTarget(target);
    renderer.clear();
    drawPass('d', sunCamera, cascadeIndex);
    renderer.forgetColor();
    for (const landmark of landmarkEntries) {
      landmark.mesh.userData.isHidden = false;
    }
  }
  for (const landmark of landmarkEntries) {
    setLandmarkLevel(landmark, landmark.level);
  }
}
