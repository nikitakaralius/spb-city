import { createHorizonOcclusion } from './occlusion.ts';
import { createPlainBatcher } from '../../../gpu/batcher.ts';
import { gpuEngine } from '../../../gpu/engine.ts';
import { createDrawBatcher } from './draw-batching.ts';
import { sharedUniforms } from './shared-uniforms.ts';
import { renderer } from './webgl-renderer.ts';
import { isCarShaderReady } from './materials.ts';
import { drawGate } from './shader-queue.ts';
import { qualityLevel } from '../boot/quality-level.ts';
import { mobileShadowCascades, streamingShadowCascades } from './shadow-maps.ts';
import { scene } from './mesh-registry.ts';
import { tileStreamingState } from '../tiles/tile-streaming.ts';
import { camera, gpuProfiler } from './render-frame.ts';
import { postProcessingState } from './post-processing.ts';
import { landmarkEntries, setLandmarkLevel } from '../landmarks/landmark-lod.ts';
import { readFrustumPlanes } from './draw-pass/view-frustum.ts';
import { addDepthPrepass } from './draw-pass/depth-prepass.ts';
import { selection, selectMeshes, sortKeys, drawnMeshes } from './draw-pass/mesh-selection.ts';
import { addUploadBatch, savedDrawRanges } from './draw-pass/upload-batch.ts';
import type { OrthographicCamera, PerspectiveCamera } from 'three';
import type { BatchStats, EngineMesh } from './draw-batching.ts';
import type { EngineMaterial } from './materials.ts';
import type { HorizonOcclusion } from './occlusion.ts';

let sceneChildren: EngineMesh[];

export let horizonOcclusion: HorizonOcclusion | null = null;

let drawBatcher: ReturnType<typeof createDrawBatcher>;

export let batchState: BatchStats;

let packDrawList: typeof drawBatcher.pack;

export function startDrawPass() {
  sceneChildren = scene.children as EngineMesh[];
  drawBatcher = gpuEngine() ? createPlainBatcher() : createDrawBatcher(renderer, sharedUniforms);
  batchState = drawBatcher.batchStats;
  packDrawList = drawBatcher.pack;
}

const drawList: EngineMesh[] = [];

const packedList: EngineMesh[] = [];

/** отбирает и рисует меши прохода: тень d, отражение r, экран m */
/** у теней камера прямоугольная, у остальных проходов обычная */
export type PassCamera = PerspectiveCamera | OrthographicCamera;

export function drawPass(pass: string, passCamera: PassCamera, cascadeIndex = 0) {
  const shadowCasterFilter = pass == 'd' ? streamingShadowCascades.casterFilter || mobileShadowCascades.casterFilter : 0;
  if (pass != 'd') {
    const mainPosition = pass == 'r' ? camera.position : passCamera.position;
    const cameraPosition = passCamera.position;
    (horizonOcclusion ||= createHorizonOcclusion(tileStreamingState.city)).eye(
      mainPosition.x,
      -mainPosition.z,
      mainPosition.y,
      !horizonOcclusion!.off && Math.abs(mainPosition.x - cameraPosition.x) + Math.abs(mainPosition.z - cameraPosition.z) < 0.5,
    );
  }
  readFrustumPlanes();
  selectMeshes(pass, passCamera, cascadeIndex, shadowCasterFilter);
  savedDrawRanges.length = 0;
  if (pass == 'm') {
    addUploadBatch();
  }
  const drawnCount = selection.drawnCount;
  const orderedKeys = sortKeys.subarray(0, drawnCount).sort();
  const packedMeshes = packedList;
  const orderedMeshes = drawList;
  packedMeshes.length = orderedMeshes.length = 0;
  if (pass == 'm') {
    addDepthPrepass(orderedMeshes);
  }
  for (let i = 0; i < drawnCount; i++) {
    orderedMeshes.push(drawnMeshes[orderedKeys[i] % 8192]);
  }
  if (mobileShadowCascades.on) {
    mobileShadowCascades.cut(orderedMeshes);
  } else if (streamingShadowCascades.on) {
    streamingShadowCascades.cut(orderedMeshes);
  }
  if (batchState.log) {
    batchState.log(pass, cascadeIndex, orderedMeshes);
  }
  if (pass != 'd') {
    for (const sceneChild of sceneChildren) {
      const geometry = sceneChild.geometry;
      if (
        sceneChild.visible &&
        geometry.instanceCount !== 0 &&
        geometry.drawRange.count &&
        (!(sceneChild.material as EngineMaterial).fxc || isCarShaderReady()) &&
        (sceneChild.material as EngineMaterial).userData.ok.isReady
      ) {
        orderedMeshes.push(sceneChild);
      }
    }
  }
  if (gpuProfiler && gpuProfiler.only) {
    gpuProfiler.cut(orderedMeshes);
  }
  packDrawList(packedMeshes, orderedMeshes);
  scene.children = packedMeshes;
  renderer.sortObjects = false;
  renderer.render(scene, passCamera);
  renderer.sortObjects = true;
  scene.children = sceneChildren;
  for (const [drawRange, savedCount] of savedDrawRanges) {
    drawRange.count = savedCount;
  }
}

export const drawMobilePanorama = (pass: string, passCamera: PassCamera) => {
  if (!drawGate || qualityLevel || !postProcessingState.usesInlineGrade) {
    return drawPass(pass, passCamera);
  }
  drawGate.begin();
  drawPanorama(pass, passCamera);
  return drawGate.end();
};

export const drawPanorama = (pass: string, passCamera: PassCamera) => {
  for (const landmark of landmarkEntries) {
    if (!setLandmarkLevel(landmark, Math.max(landmark.level, 2))) {
      setLandmarkLevel(landmark, landmark.level);
    }
  }
  drawPass(pass, passCamera);
  for (const landmark of landmarkEntries) {
    setLandmarkLevel(landmark, landmark.level);
  }
};

export const farShaderDistances = {
  buildings: 260,
  g: -1,
};
