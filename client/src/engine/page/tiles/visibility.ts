import { DynamicDrawUsage, InstancedBufferAttribute, InstancedBufferGeometry } from 'three';
import { vectorLength } from '../../shared/math/vector-length.ts';
import { quality } from '../boot/quality.ts';
import instancedFragment from '../shaders/surface/instanced.frag.wgsl';
import instancedVertex from '../shaders/surface/instanced.vert.wgsl';
import { gs } from '../ui/graphics-settings.ts';
import { updateNearCornices } from '../render/near-cornices.ts';
import { currentSky } from '../weather/day-state.ts';
import { sharedUniforms } from '../render/shared-uniforms.ts';
import { isMobile } from '../render/renderer.ts';
import { isVeilUp } from '../boot/enter-city.ts';
import { frameStats, isLightDesktop, qualityLevel, requestedQuality } from '../boot/quality-level.ts';
import { addMesh, dropMesh, meshes, withBoundingSphere } from '../render/mesh-registry.ts';
import { isWallShaderFull } from './tile-assembly.ts';
import { releaseAfterUpload } from './tile-assembly/kit.ts';
import { detailTiles, isWeakAndLow, tiles } from './tile-streaming.ts';
import { placementState, player } from '../player/placement.ts';
import { walkersState } from '../people/walkers/kit.ts';
import { hudState } from '../ui/hud.ts';
import { farShaderDistances } from '../render/draw-pass.ts';
import { stepTowerLods, updateLandmarkLevels } from '../landmarks/landmark-lod.ts';
import { clamp } from '../../shared/math/scalar.ts';
import type { BaseTile, LodGroup, LodLevel } from './tile-assembly/kit.ts';
import type { BufferAttribute, BufferGeometry, Vector3 } from 'three';
import type { EngineGeometry } from '../render/draw-batching.ts';
import type { MaterialOptions } from '../render/materials.ts';
import type { Uniform } from '../render/shared-uniforms.ts';

export const visibilityStateVisibility = {
  sceneVersion: 0,
};

export const instancedGeometry = (
  baseGeometry: BufferGeometry,
  placements: Float32Array,
  parameters: Float32Array,
  instanceCount: number,
  releaseMemory?: number,
) => {
  const geometry = new InstancedBufferGeometry();
  for (const attributeName in baseGeometry.attributes) {
    geometry.setAttribute(attributeName, baseGeometry.attributes[attributeName]);
  }
  geometry.setIndex(baseGeometry.index);
  for (const [instanceAttributeName, contents] of [
    ['iA', placements],
    ['iB', parameters],
  ] as [string, Float32Array][]) {
    const attribute = new InstancedBufferAttribute(contents, 4);
    geometry.setAttribute(instanceAttributeName, releaseMemory ? releaseAfterUpload(attribute) : attribute);
  }
  geometry.instanceCount = instanceCount;
  return geometry;
};

export function addLodInstances(
  tile: BaseTile,
  levels: LodLevel[],
  placements: Float32Array,
  parameters: Float32Array,
  originUniform: Uniform<Vector3>,
  defines: string,
  options: MaterialOptions = {},
) {
  (tile.lodGroups || (tile.lodGroups = [])).push({
    levels,
    levelMeshes: levels.map(() => null),
    placements,
    parameters,
    instanceCount: placements.length / 4,
    originUniform,
    defines,
    options,
    originX: tile.originX,
    originY: tile.originY,
    x: 1000000000,
    y: 0,
    z: 0,
    lodKey: -9,
  });
}

/** меш уровня детализации, создаёт при первом обращении */
const ensureLodMesh = (tile: BaseTile, lodGroup: LodGroup, level: number) => {
  if (lodGroup.levelMeshes[level]) {
    return lodGroup.levelMeshes[level];
  }
  const meshCount = meshes.length;
  const geometry = instancedGeometry(
    lodGroup.levels[level][0],
    new Float32Array(lodGroup.instanceCount * 4),
    new Float32Array(lodGroup.instanceCount * 4),
    0,
  );
  (geometry.attributes.iA as BufferAttribute).setUsage(DynamicDrawUsage);
  (geometry.attributes.iB as BufferAttribute).setUsage(DynamicDrawUsage);
  const mesh = addMesh(
    withBoundingSphere(geometry, tile.originX + 250, 8, -tile.originY - 250, 380),
    instancedVertex,
    instancedFragment,
    {
      uO: lodGroup.originUniform,
    },
    lodGroup.defines,
    lodGroup.options,
  );
  meshes.length = meshCount;
  mesh.userData.lod = 1;
  mesh.userData.lastShadowCascade = lodGroup.levels[level][2];
  mesh.userData.z = Math.max(0, vectorLength(tile.originX + 250 - player.x, tile.originY + 250 - player.y) - 250);
  tile.meshes.push(mesh);
  return (lodGroup.levelMeshes[level] = mesh);
};

const dropLodMesh = (tile: BaseTile, lodGroup: LodGroup, level: number) => {
  const mesh = lodGroup.levelMeshes[level];
  if (mesh) {
    lodGroup.levelMeshes[level] = null;
    tile.meshes.splice(tile.meshes.indexOf(mesh), 1);
    dropMesh(mesh);
  }
};

/** раскладывает предметы плитки по уровням от расстояния */
function updateTileLods(tile: BaseTile) {
  for (const lodGroup of tile.lodGroups!) {
    const rangeScale = leanMode.rangeScale * (isWeakAndLow() ? (lodGroup.isLampGroup ? 0.6 : 0.35) : 1);
    const altitude = Math.max(0, player.eyeHeight - 14);
    const dx = Math.abs(lodGroup.originX + 250 - player.x);
    const dy = Math.abs(lodGroup.originY + 250 - player.y);
    const nearestDistance = vectorLength(Math.max(0, dx - 250), Math.max(0, dy - 250), altitude);
    const farthestDistance = vectorLength(dx + 250, dy + 250, altitude);
    const levelCount = lodGroup.levels.length;
    let nearestLevel = 0;
    for (; nearestLevel < levelCount && nearestDistance > lodGroup.levels[nearestLevel][1][qualityLevel] * rangeScale;) {
      nearestLevel++;
    }
    let farthestLevel = nearestLevel;
    for (; farthestLevel < levelCount && farthestDistance > lodGroup.levels[farthestLevel][1][qualityLevel] * rangeScale;) {
      farthestLevel++;
    }
    if (nearestLevel == farthestLevel) {
      const lodKey = nearestLevel + qualityLevel * 10;
      if (lodGroup.lodKey == lodKey) {
        continue;
      }
      lodGroup.lodKey = lodKey;
      for (let level = 0; level < levelCount; level++) {
        if (level == nearestLevel) {
          fillInstances(ensureLodMesh(tile, lodGroup, level).geometry, lodGroup.placements, lodGroup.parameters, lodGroup.instanceCount);
          lodGroup.levelMeshes[level]!.userData.on = true;
        } else {
          dropLodMesh(tile, lodGroup, level);
        }
      }
      continue;
    }
    if (
      lodGroup.lodKey == 100 + qualityLevel &&
      vectorLength(player.x - lodGroup.x, player.y - lodGroup.y, player.eyeHeight - lodGroup.z) < (altitude > 40 ? 18 : 5)
    ) {
      continue;
    }
    lodGroup.lodKey = 100 + qualityLevel;
    lodGroup.x = player.x;
    lodGroup.y = player.y;
    lodGroup.z = player.eyeHeight;
    const counts = lodGroup.levelMeshes.map(() => 0);
    const squaredRanges = lodGroup.levels.map((levelSpec) => (levelSpec[1][qualityLevel] * rangeScale) ** 2);
    const playerLocalX = player.x - lodGroup.originX;
    const playerLocalZ = lodGroup.originY - player.y;
    const squaredAltitude = altitude * altitude;
    for (let i = 0; i < lodGroup.instanceCount; i++) {
      const offset = i * 4;
      const dx = lodGroup.placements[offset] - playerLocalX;
      const dz = lodGroup.placements[offset + 2] - playerLocalZ;
      const squaredDistance = dx * dx + dz * dz + squaredAltitude;
      let level = 0;
      for (; level < levelCount && squaredDistance > squaredRanges[level];) {
        level++;
      }
      if (level == levelCount) {
        continue;
      }
      const attributes = ensureLodMesh(tile, lodGroup, level).geometry.attributes;
      const levelPlacements = attributes.iA.array;
      const levelParameters = attributes.iB.array;
      const targetOffset = counts[level]++ * 4;
      for (let component = 0; component < 4; component++) {
        levelPlacements[targetOffset + component] = lodGroup.placements[offset + component];
        levelParameters[targetOffset + component] = lodGroup.parameters[offset + component];
      }
    }
    lodGroup.levelMeshes.forEach((mesh, level: number) => {
      if (mesh) {
        mesh.userData.on = counts[level] > 0;
        setInstanceCount(mesh.geometry, counts[level]);
      }
    });
  }
}

const setInstanceCount = (geometry: EngineGeometry, count: number) => {
  geometry.instanceCount = count;
  if (count) {
    for (const attributeName of ['iA', 'iB']) {
      const attribute = geometry.attributes[attributeName] as BufferAttribute;
      attribute.clearUpdateRanges();
      attribute.addUpdateRange(0, count * 4);
      attribute.needsUpdate = true;
    }
  }
};

const fillInstances = (geometry: EngineGeometry, placements: Float32Array, parameters: Float32Array, count: number) => {
  geometry.attributes.iA.array.set(placements);
  geometry.attributes.iB.array.set(parameters);
  setInstanceCount(geometry, count);
};

export const leanMode = {
  on: false,
  rangeScale: 1,
};

export const setLeanMode = (isOn: boolean) => {
  if (leanMode.on != isOn) {
    if (frameStats) {
      frameStats.note('k1');
    }
    leanMode.on = isOn;
    leanMode.rangeScale = isOn ? 0.5 : 1;
    farShaderDistances.buildings = isOn ? -1 : 260;
    for (const tileMap of [tiles, detailTiles]) {
      for (const tile of tileMap.values()) {
        if (tile.lodGroups) {
          for (const lodGroup of tile.lodGroups) {
            lodGroup.lodKey = -9;
          }
        }
      }
    }
    visibilityStateVisibility.sceneVersion++;
    if (walkersState.crowd) {
      walkersState.crowd.lean = isOn;
    }
    if (hudState.placeScenes) {
      hudState.placeScenes.lean = isOn;
    }
  }
};

const farWallDistances = [0, 350, 600, 1100];

let visibilityUpdatedAt = 0;

export let visibilityState: (number | boolean)[] = [1000000000, 0, 0, 0, 0];

/** включает и упрощает меши плиток по расстоянию */
export function updateVisibility() {
  const isLight = isLightDesktop();
  sharedUniforms.uSsr.value = gs.refl > 1 ? 1 : 0;
  sharedUniforms.uPud.value = Math.max(currentSky.wet, 0.1 + (sharedUniforms.uPud.value - 0.1) * 0.9998) * (1 - currentSky.win);
  const isWet = sharedUniforms.uWet.value > 0.004;
  if (!(
    Math.abs(player.x - (visibilityState[0] as number)) + Math.abs(player.y - (visibilityState[1] as number)) + Math.abs(player.eyeHeight - (visibilityState[2] as number)) <
      clamp(player.eyeHeight * (requestedQuality ? 0.04 : 0.12), 0.7, 12) &&
    visibilityState[3] == visibilityStateVisibility.sceneVersion &&
    visibilityState[4] == qualityLevel + (isLight as unknown as number) * 4 &&
    visibilityState[5] == isWet
  )) {
    {
      const now = performance.now();
      if (
        quality.mid &&
        !isVeilUp &&
        !placementState.pendingJump &&
        now - visibilityUpdatedAt < 120 &&
        (visibilityState[3] as number) >= 0 &&
        visibilityState[4] == qualityLevel + (isLight as unknown as number) * 4 &&
        Math.abs(player.x - (visibilityState[0] as number)) +
          Math.abs(player.y - (visibilityState[1] as number)) +
          Math.abs(player.eyeHeight - (visibilityState[2] as number)) <
          6
      ) {
        return;
      }
      visibilityUpdatedAt = now;
    }
    visibilityState = [player.x, player.y, player.eyeHeight, visibilityStateVisibility.sceneVersion, qualityLevel + (isLight as unknown as number) * 4, isWet];
    for (const tile of tiles.values()) {
      const distance = vectorLength(
        Math.max(0, Math.abs(tile.originX + 250 - player.x) - 250),
        Math.max(0, Math.abs(tile.originY + 250 - player.y) - 250),
        Math.max(0, player.eyeHeight - 30) * 0.8,
      );
      const hasDetails = detailTiles.has(tile.tileIndex) && detailTiles.get(tile.tileIndex)!.isReady;
      for (const mesh of tile.meshes) {
        mesh.userData.z = distance;
        if (!mesh.userData.lod) {
          mesh.userData.on = true;
        }
      }
      if (isLight) {
        for (const mesh of [tile.corn, tile.chimneys]) {
          if (mesh) {
            mesh.userData.skipsFarReflection = 1;
          }
        }
      }
      if (tile.nearCornices) {
        updateNearCornices(
          tile.nearCornices,
          player.x - tile.originX,
          tile.originY - player.y,
          Math.max(0, player.eyeHeight - 20),
          isLight ? 140 : leanMode.on ? 75 : [190, 350, 500][qualityLevel],
        );
      } else if (tile.corn) {
        tile.corn.userData.on = distance < [260, 500, 700][qualityLevel];
      }
      if (tile.w && isWallShaderFull) {
        const wallInfo = tile.w.userData;
        const shouldUseFar = qualityLevel
          ? distance > farWallDistances[requestedQuality]
          : isMobile || distance > (player.eyeHeight > 60 ? 160 : 260);
        if (wallInfo.alternateMaterial && !!wallInfo.isMaterialSwapped != shouldUseFar) {
          wallInfo.isMaterialSwapped = shouldUseFar;
          [wallInfo.mainMaterial, wallInfo.alternateMaterial] = [wallInfo.alternateMaterial, wallInfo.mainMaterial];
        }
      }
      if (tile.land) {
        const shouldShowLand = !hasDetails || !detailTiles.get(tile.tileIndex)!.meshes.length;
        const roofInfo = tile.roof && tile.roof.userData;
        const isLandMerged = shouldShowLand && roofInfo && roofInfo.alternateMaterial && distance > 200 && !isWet;
        tile.land.userData.on = shouldShowLand && !isLandMerged;
        if (roofInfo && roofInfo.alternateMaterial && !!roofInfo.isMaterialSwapped != !!isLandMerged) {
          roofInfo.isMaterialSwapped = isLandMerged as boolean | undefined;
          [roofInfo.mainMaterial, roofInfo.alternateMaterial] = [roofInfo.alternateMaterial, roofInfo.mainMaterial];
        }
      }
      if (tile.lodGroups) {
        updateTileLods(tile);
      }
      if (tile.shortRangeMeshes) {
        for (const lampMesh of tile.shortRangeMeshes) {
          lampMesh.userData.on = distance < (isLight ? 180 : [260, 900, 900][qualityLevel]);
        }
      }
      if (tile.chimneys) {
        tile.chimneys.userData.on = distance < (isLight ? 380 : [650, 1300, 2600][qualityLevel]);
      }
    }
    for (const detailTile of detailTiles.values()) {
      if (detailTile.lodGroups) {
        updateTileLods(detailTile);
      }
      const distance = vectorLength(
        Math.max(0, Math.abs(detailTile.originX + 250 - player.x) - 250),
        Math.max(0, Math.abs(detailTile.originY + 250 - player.y) - 250),
      );
      for (const mesh of detailTile.meshes) {
        mesh.userData.z = distance + 1;
        const distanceLimit =
          (mesh.userData.visibleDistance || 0) * (leanMode.on && !qualityLevel ? 0.16 : isLight ? 0.28 : qualityLevel ? 1 : 0.4);
        if (mesh.userData.blockStarts) {
          const meshInfo = mesh.userData;
          const heightGap = Math.max(0, player.eyeHeight - 30);
          const blockLimit = qualityLevel && !isLight ? distanceLimit : leanMode.on && !qualityLevel ? 70 : isLight ? 95 : 150;
          meshInfo.lastShadowCascade = qualityLevel ? 0 : -1;
          let visibleBlockCount = 0;
          for (let blockIndex = 0; blockIndex < 16; blockIndex++) {
            const distance = vectorLength(
              Math.max(0, Math.abs(meshInfo.center[0] - 187.5 + (blockIndex % 4) * 125 - player.x) - 62.5),
              Math.max(0, Math.abs(meshInfo.center[1] + 187.5 - (blockIndex >> 2) * 125 - player.y) - 62.5),
              heightGap,
            );
            visibleBlockCount += meshInfo.blockDetails[blockIndex] =
              distance > blockLimit ? 0 : qualityLevel && distance < (isLight ? 40 : 90) ? 2 : 1;
          }
          meshInfo.on = visibleBlockCount > 0;
        } else if (distanceLimit) {
          const center = mesh.userData.center;
          mesh.userData.on =
            vectorLength(
              Math.max(0, Math.abs(center[0] - player.x) - 250),
              Math.max(0, Math.abs(center[1] - player.y) - 250),
              Math.max(0, player.eyeHeight - 30),
            ) < distanceLimit &&
            (!mesh.userData.snow || currentSky.win > 0.4);
        }
      }
    }
    updateLandmarkLevels();
    stepTowerLods();
  }
}
