import { vectorLength } from '../../../shared/math/vector-length.ts';
import { isMobile, renderHeight } from '../webgl-renderer.ts';
import { activeMaterialOf } from '../materials.ts';
import { drawGate } from '../shader-queue.ts';
import { isIntegratedGpu, isLightDesktop, qualityLevel, qualityLevelState } from '../../boot/quality-level.ts';
import { isMovingCaster } from '../shadow-maps.ts';
import { meshes } from '../mesh-registry.ts';
import { detailTiles, tiles } from '../../tiles/tile-streaming.ts';
import { leanMode } from '../../tiles/visibility.ts';
import { player } from '../../player/placement.ts';
import { renderFrameState, waterProbe } from '../render-frame.ts';
import { postProcessingState } from '../post-processing.ts';
import { areBoundsVisible, isSphereVisible, isBoxVisible, frustumPlanes } from './view-frustum.ts';
import { cullBlocks } from './tile-blocks.ts';
import { horizonOcclusion, farShaderDistances } from '../draw-pass.ts';
import type { BatchState } from '../draw-batching/batch-state.ts';
import type { EngineGeometry, EngineMesh } from '../draw-batching.ts';
import type { EngineMaterial } from '../materials.ts';
import type { Camera, PerspectiveCamera } from 'three';
import type { ShaderTicket } from '../shader-queue.ts';

/** что отбирает текущий проход: d тень, r отражение, m экран */
export const selection = {
  pass: 'm',
  cascadeIndex: 0,
  shadowCasterFilter: 0,
  minSizeRatio: 0,
  isLight: false,
  simplifyDistance: 0,
  isTileCenterVisible: 0 as number | boolean,
  drawnCount: 0,
};

let currentTicket: ShaderTicket;

export const sortKeys = new Float64Array(8192);

export const drawnMeshes: EngineMesh[] = [];

/** нужен ли меш проходу: включён, отбрасывает тень или отражается, виден и не закрыт домами */
const isMeshNeeded = (mesh: EngineMesh, meshInfo: BatchState, geometry: EngineGeometry, isFromTile: number) => {
  if (
    !meshInfo.on ||
    meshInfo.up === 0 ||
    (meshInfo.cut && !meshInfo.cut(selection.pass, selection.cascadeIndex, frustumPlanes)) ||
    (meshInfo.isInstanced &&
      (geometry.instanceCount === 0 || (isFromTile && !selection.isTileCenterVisible && meshInfo.hasInstanceData))) ||
    !(currentTicket = ((selection.pass == 'd' && meshInfo.depthMaterial) || activeMaterialOf(meshInfo)).ok_)
  ) {
    return false;
  }
  if (selection.pass == 'd') {
    if (
      !meshInfo.depthMaterial ||
      meshInfo.sky ||
      meshInfo.isHidden ||
      selection.cascadeIndex > (meshInfo.lastShadowCascade ?? 2) ||
      (selection.shadowCasterFilter && isMovingCaster(mesh, meshInfo, isFromTile) != (selection.shadowCasterFilter == 2)) ||
      ((selection.cascadeIndex || leanMode.on) &&
        isMobile &&
        !qualityLevel &&
        ((selection.cascadeIndex > 1 && meshInfo.drawEnd !== undefined) || isMovingCaster(mesh, meshInfo, isFromTile)))
    ) {
      return false;
    }
  } else if (
    selection.pass == 'r' &&
    (!meshInfo.refl ||
      mesh === renderFrameState.waterMesh ||
      meshInfo.z > meshInfo.reflectionDistance ||
      (selection.isLight && meshInfo.skipsFarReflection && meshInfo.z > 40))
  ) {
    return false;
  }
  if (!isFromTile) {
    const meshSphere = geometry.boundingSphere;
    if (
      meshSphere &&
      (!isSphereVisible(meshSphere) ||
        meshSphere.radius <
          selection.minSizeRatio *
            vectorLength(meshSphere.center.x - player.x, meshSphere.center.y - player.cameraHeight, meshSphere.center.z + player.y))
    ) {
      return false;
    }
  }
  if (meshInfo.bounds && !areBoundsVisible(meshInfo.bounds)) {
    return false;
  }
  if (
    selection.pass != 'd' &&
    meshInfo.bounds &&
    horizonOcclusion!.isBoxHidden(meshInfo.bounds[0], -meshInfo.bounds[5], meshInfo.bounds[1], -meshInfo.bounds[4], meshInfo.bounds[3] + 1)
  ) {
    return false;
  }
  return true;
};

/** выбирает участок геометрии по расстоянию и проходу, false: рисовать нечего */
const chooseDrawRange = (meshInfo: BatchState, geometry: EngineGeometry) => {
  const shouldUseCompact =
    postProcessingState.usesInlineGrade &&
    leanMode.on &&
    selection.pass == 'm' &&
    meshInfo.compactRange &&
    meshInfo.farMaterial &&
    meshInfo.farMaterial.userData.ok.r &&
    meshInfo.z > (player.eyeHeight > 30 ? 250 : 90);
  const rangeEnd = shouldUseCompact
    ? meshInfo.compactRange![2]
    : meshInfo.isMaterialSwapped && selection.pass != 'd' && selection.pass != 'r'
      ? meshInfo.compactRange
        ? meshInfo.compactRange[1]
        : 1 / 0
      : meshInfo.drawEnd;
  if (!rangeEnd) {
    return false;
  }
  const rangeStart = isMobile
    ? shouldUseCompact
      ? meshInfo.compactRange![0]
      : postProcessingState.usesInlineGrade && leanMode.on && selection.pass == 'm'
        ? meshInfo.z > 60
          ? meshInfo.farRangeStart
          : player.eyeHeight > 30
            ? meshInfo.midRangeStart
            : 0
        : postProcessingState.usesInlineGrade &&
            (selection.pass == 'd' ? selection.cascadeIndex : selection.pass == 'r' || meshInfo.z > 520)
          ? meshInfo.z > 900 || (selection.pass == 'd' && selection.cascadeIndex)
            ? meshInfo.farRangeStart
            : meshInfo.midRangeStart
          : 0
    : selection.pass == 'd'
      ? selection.cascadeIndex > 1 && !meshInfo.isMaterialSwapped
        ? meshInfo.farRangeStart
        : 0
      : selection.pass == 'r' || meshInfo.z > selection.simplifyDistance
        ? meshInfo.z > selection.simplifyDistance * 1.5 || selection.pass == 'r'
          ? meshInfo.farRangeStart
          : meshInfo.midRangeStart
        : 0;
  if (rangeEnd <= rangeStart) {
    return false;
  }
  geometry.drawRange.start = rangeStart;
  geometry.drawRange.count = rangeEnd - rangeStart;
  return true;
};

/** выбирает материал: полный, дальний, запасной, null: рисовать ещё нечем */
const chooseMaterial = (meshInfo: BatchState) => {
  let material: EngineMaterial | null | undefined = selection.pass == 'd' ? meshInfo.depthMaterial : activeMaterialOf(meshInfo);
  if (
    (postProcessingState.usesInlineGrade || (isIntegratedGpu && qualityLevel < 2)) &&
    selection.pass == 'm' &&
    meshInfo.farMaterial &&
    meshInfo.z >
      (meshInfo.isGround && (postProcessingState.usesInlineGrade || qualityLevelState.economyLevel)
        ? farShaderDistances.g
        : farShaderDistances.buildings)
  ) {
    const farTicket = meshInfo.farMaterial.userData.ok;
    if (farTicket.r) {
      material = meshInfo.farMaterial;
    } else {
      farTicket.want(1);
    }
  }
  if (selection.pass == 'r' && meshInfo.alternateMaterial && meshInfo.liteMaterial !== meshInfo.alternateMaterial && !waterProbe.off) {
    const alternateMaterial = meshInfo.isMaterialSwapped ? meshInfo.mainMaterial : meshInfo.alternateMaterial;
    if (alternateMaterial.userData.ok.r) {
      material = alternateMaterial;
    }
  }
  if (selection.pass == 'r' && drawGate && drawGate.isInFrame) {
    if (!(material = drawGate.pick(meshInfo))) {
      return null;
    }
  } else if (selection.pass == 'd' && !activeMaterialOf(meshInfo).ok_.r && !(meshInfo.liteMaterial && meshInfo.liteMaterial.ok_.r)) {
    return null;
  }
  if (!currentTicket.r && !(selection.pass == 'r' && drawGate && drawGate.isInFrame)) {
    if (!(meshInfo.needsFullShader && meshInfo.z > 90)) {
      currentTicket.see(meshInfo.liteMaterial ? 3 : 2);
    }
    if (meshInfo.liteMaterial && !meshInfo.liteMaterial.ok_.r) {
      meshInfo.liteMaterial.ok_.see(4);
    }
    if (selection.pass == 'd' || !meshInfo.liteMaterial || !meshInfo.liteMaterial.ok_.r) {
      return null;
    }
    material = meshInfo.liteMaterial;
  }
  return material;
};

const addMeshes = (candidates: EngineMesh[], isFromTile: number) => {
  for (const mesh of candidates) {
    const meshInfo = mesh.userData;
    const geometry = mesh.geometry;
    if (!isMeshNeeded(mesh, meshInfo, geometry, isFromTile) || (meshInfo.drawEnd !== undefined && !chooseDrawRange(meshInfo, geometry))) {
      continue;
    }
    const origin = meshInfo.uO;
    if (origin) {
      const matrixElements = mesh.matrixWorld.elements;
      matrixElements[12] = origin.x;
      matrixElements[13] = origin.y;
      matrixElements[14] = origin.z;
    }
    if (meshInfo.blockStarts && !cullBlocks(meshInfo, geometry)) {
      continue;
    }
    const material = chooseMaterial(meshInfo);
    if (!material) {
      continue;
    }
    mesh.material = meshInfo.blockStarts || meshInfo.isMergedBatch ? (material.userData.materialList ||= [material]) : material;
    sortKeys[selection.drawnCount] =
      (selection.pass == 'd' ? material.id : meshInfo.sortRank + Math.min(900000, ((meshInfo.z || 0) * 50) | 0)) * 8192 +
      selection.drawnCount;
    drawnMeshes[selection.drawnCount++] = mesh;
  }
};

/** отбирает меши сцены и плиток для прохода с уже прочитанными плоскостями обзора */
export function selectMeshes(pass: string, passCamera: Camera, cascadeIndex: number, shadowCasterFilter: number) {
  selection.pass = pass;
  selection.cascadeIndex = cascadeIndex;
  selection.shadowCasterFilter = shadowCasterFilter;
  selection.drawnCount = 0;
  selection.minSizeRatio =
    pass == 'd'
      ? 0
      : (Math.tan(((passCamera as PerspectiveCamera).fov * Math.PI) / 360) / renderHeight) *
        1.2 *
        (postProcessingState.usesInlineGrade ? (leanMode.on ? 9 : pass == 'r' ? 4 : player.eyeHeight > 45 ? 2.4 : 1.4) : 1);
  selection.isTileCenterVisible = 0;
  selection.isLight = isLightDesktop();
  selection.simplifyDistance =
    (selection.isLight ? (player.eyeHeight > 30 ? 320 : 190) : 600) * Math.max(1, Math.min(renderHeight / 900, 2));
  addMeshes(meshes, 0);
  if (shadowCasterFilter != 2) {
    for (const tileMap of [tiles, detailTiles]) {
      for (const tile of tileMap.values()) {
        if (
          tile.cullBox &&
          tile.isReady &&
          isBoxVisible(tile.cullBox, 312) &&
          !(
            pass != 'd' &&
            (tileMap === tiles
              ? (tile.isOccluded = horizonOcclusion!.isBoxHidden(
                  tile.originX - 6,
                  tile.originY - 6,
                  tile.originX + 506,
                  tile.originY + 506,
                  Math.max(tile.top || 0, 26) + 8,
                ))
              : (tiles.get(tile.tileIndex) || tile).isOccluded)
          )
        ) {
          selection.isTileCenterVisible = isBoxVisible(tile.cullBox, 264);
          addMeshes(tile.meshes, 1);
        }
      }
    }
  }
  drawnMeshes.length = selection.drawnCount;
}
