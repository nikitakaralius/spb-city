import { allPlaces } from '../../places/registry.ts';
import { TILE_SIZE } from '../../../shared/city/grid.ts';
import { addMesh, meshes, withBoundingSphere } from '../../render/mesh-registry.ts';
import { makeUniform } from '../../render/shared-uniforms.ts';
import { tileMatrixUniform, tileScaleUniform } from '../tile-assembly.ts';
import { streetLightsState } from '../../render/street-lights.ts';
import { finishTile, tileGeometry, tileTexture } from './kit.ts';
import genericFragment from '../../shaders/surface/generic.frag.glsl';
import genericVertex from '../../shaders/surface/generic.vert.glsl';
import instancedFragment from '../../shaders/surface/instanced.frag.glsl';
import instancedVertex from '../../shaders/surface/instanced.vert.glsl';
import { WET_GROUND_DEFINE } from '../../render/materials.ts';
import { DataTexture, LinearFilter, LinearMipmapLinearFilter, RGBAFormat, UnsignedShort4444Type, Vector2, Vector3 } from 'three';
import { releaseBuffer } from '../../../shared/geometry/mesh-unpack.ts';
import { addLodInstances, instancedGeometry, visibilityStateVisibility } from '../visibility.ts';
import { propGeometries, propGeometry } from '../../props/prop-geometries.ts';
import { facadeTrimLodDistances } from '../../geometry/facade-trim.ts';
import { isMobile, renderer } from '../../render/renderer.ts';
import { detailTiles } from '../tile-streaming.ts';
import type { DetailTile, DetailTilePayload, TileMeshData } from './kit.ts';

/** собирает ближнюю плитку: дворы, вывески, мелочь, инстансы */
export function addDetailTile(payload: DetailTilePayload) {
  if (payload.grassMask) {
    for (const place of allPlaces) {
      if (place.pad) {
        const [padWidth, padDepth, padOffsetX, padOffsetY, isRound] = place.pad;
        const padRadius = (padWidth + padDepth) / 2 + 3;
        const yaw = ((place.yaw || 0) * Math.PI) / 180;
        const cosYaw = Math.cos(yaw);
        const sinYaw = Math.sin(yaw);
        const pixelsPerMeter = 1024 / TILE_SIZE;
        const centerColumn = (place.x - payload.originX) * pixelsPerMeter;
        const centerRow = (TILE_SIZE - (place.y - payload.originY)) * pixelsPerMeter;
        const radiusPixels = Math.ceil(padRadius * pixelsPerMeter);
        if (
          centerColumn < -radiusPixels ||
          centerRow < -radiusPixels ||
          centerColumn > 1023 + radiusPixels ||
          centerRow > 1023 + radiusPixels
        ) {
          continue;
        }
        for (let row = Math.max(0, (centerRow - radiusPixels) | 0); row <= Math.min(1023, centerRow + radiusPixels); row++) {
          for (
            let column = Math.max(0, (centerColumn - radiusPixels) | 0);
            column <= Math.min(1023, centerColumn + radiusPixels);
            column++
          ) {
            const dx = (column + 0.5) / pixelsPerMeter + payload.originX - place.x;
            const dy = TILE_SIZE - (row + 0.5) / pixelsPerMeter + payload.originY - place.y;
            const acrossFraction = (-dx * cosYaw + dy * sinYaw - padOffsetX) / (padWidth / 2 + 0.2);
            const alongFraction = (dx * sinYaw + dy * cosYaw - padOffsetY) / (padDepth / 2 + 0.2);
            if (
              isRound
                ? acrossFraction * acrossFraction + alongFraction * alongFraction < 1
                : Math.abs(acrossFraction) < 1 && Math.abs(alongFraction) < 1
            ) {
              const bitIndex = row * 1024 + column;
              payload.grassMask[bitIndex >> 3] &= ~(1 << (bitIndex & 7));
            }
          }
        }
      }
    }
  }
  const firstMeshIndex = meshes.length;
  const { originX, originY, tileIndex } = payload;
  const tileUniforms = {
    uO: makeUniform(new Vector3(originX, 0, -originY)),
    uMat: tileMatrixUniform,
    uS: tileScaleUniform,
  };
  const tile = {
    tileIndex,
    originX,
    originY,
    solidCells: payload.solidCells,
    vases: payload.vases,
    grassMask: payload.grassMask,
    loose: payload.loose,
    meshes: [],
    facadeLights: payload.facadeLights,
    clothMounts: undefined,
    sittersCache: undefined,
  } as unknown as DetailTile;
  if (payload.facadeLights && payload.facadeLights.length) {
    streetLightsState.isLampMapDirty = true;
  }
  tile.groundTexture = tileTexture(payload.groundImage, 1024);
  if (payload.ground) {
    const groundMesh = addMesh(
      tileGeometry(payload.ground, originX, originY, 6),
      genericVertex,
      genericFragment,
      {
        ...tileUniforms,
        uRas: makeUniform(tile.groundTexture),
      },
      WET_GROUND_DEFINE,
      {
        refl: false,
      },
    );
    groundMesh.userData.lastShadowCascade = 1;
    tile.meshes.push(groundMesh);
  }
  for (const [meshData, visibleLimit, isSnow] of [
    [payload.prop, 240, 0],
    [payload.snow, 240, 1],
  ] as [TileMeshData | null, number, number][]) {
    if (meshData) {
      const mesh = addMesh(
        tileGeometry(meshData, originX, originY, 6),
        genericVertex,
        genericFragment,
        isSnow
          ? tileUniforms
          : {
              ...tileUniforms,
              uO: makeUniform(new Vector3(originX + 250, 0, -originY - 250)),
              uS: makeUniform(0.01),
            },
        '',
        {
          refl: false,
          noShadow: !!isSnow,
        },
      );
      Object.assign(mesh.userData, {
        visibleDistance: visibleLimit,
        center: [originX + 250, originY + 250],
        lastShadowCascade: 0,
        snow: isSnow,
        isProp: !isSnow,
        mainIndexCount: isSnow ? 0 : meshData.b,
        totalIndexCount: meshData.indices.length,
      });
      if (meshData.blockStarts) {
        Object.assign(mesh.userData, {
          blockStarts: meshData.blockStarts,
          top: meshData.top,
          blockDetails: new Uint8Array(16),
          groupPool: Array.from(
            {
              length: 32,
            },
            () => ({
              start: 0,
              count: 0,
              materialIndex: 0,
            }),
          ),
        });
      }
      tile.meshes.push(mesh);
    }
  }
  if (payload.decals) {
    tile.meshes.push(
      addMesh(
        tileGeometry(payload.decals, originX, originY, 6),
        genericVertex,
        genericFragment,
        tileUniforms,
        `#define DECAL
`,
        {
          noShadow: true,
          refl: false,
          transparent: true,
          depthWrite: false,
          renderOrder: 2,
        },
      ),
    );
  }
  if (payload.sign) {
    const signTexture = new DataTexture(payload.simg, 2048, payload.signImageHeight, RGBAFormat, UnsignedShort4444Type);
    signTexture.magFilter = LinearFilter;
    signTexture.minFilter = LinearMipmapLinearFilter;
    signTexture.generateMipmaps = true;
    signTexture.anisotropy = 8;
    signTexture.needsUpdate = true;
    signTexture.onUpdate = () => {
      releaseBuffer(signTexture.image.data?.buffer);
      signTexture.image.data = null;
    };
    tile.tex2 = signTexture;
    tile.meshes.push(
      addMesh(
        tileGeometry(payload.sign, originX, originY, 8),
        genericVertex,
        genericFragment,
        {
          ...tileUniforms,
          uRas: makeUniform(signTexture),
          uRasS: makeUniform(new Vector2(2048, payload.signImageHeight)),
        },
        '',
        {
          noShadow: true,
          refl: false,
        },
      ),
    );
  }
  if (payload.park.length / 4) {
    tile.drawnParkedCars = payload.park.slice();
  }
  for (const kind in payload.inst || {}) {
    const instances = payload.inst![kind];
    const count = instances.length / 8;
    const placements = new Float32Array(count * 4);
    const parameters = new Float32Array(count * 4);
    for (let i = 0; i < count; i++) {
      placements.set(instances.subarray(i * 8, i * 8 + 4), i * 4);
      parameters.set(instances.subarray(i * 8 + 4, i * 8 + 8), i * 4);
    }
    if (kind == 'ironBalcony') {
      addLodInstances(
        tile,
        [
          [propGeometries.ironBalcony, [28, 90, 330], 1],
          [propGeometries.ironBalconyLo, [165, 330, 331], 1],
        ],
        placements,
        parameters,
        tileUniforms.uO,
        '',
        {
          refl: false,
        },
      );
      continue;
    }
    if (payload.statueGeometries && payload.statueGeometries[kind]) {
      const closeGeometry = propGeometries[kind + '2'] || (propGeometries[kind + '2'] = propGeometry(payload.statueGeometries[kind]));
      addLodInstances(
        tile,
        [
          [closeGeometry, [40, 110, 240], 1],
          [propGeometries[kind], [500, 900, 1300], 0],
        ],
        placements,
        parameters,
        tileUniforms.uO,
        '',
        {
          refl: false,
        },
      );
      continue;
    }
    if (kind == 'panelBalcony' || kind == 'glazedBalcony') {
      addLodInstances(
        tile,
        [
          [propGeometries[kind], [30, 110, 330], 1],
          [propGeometries[kind + 'Lo'], [165, 330, 331], 1],
        ],
        placements,
        parameters,
        tileUniforms.uO,
        `#define HOME
`,
        {
          refl: false,
        },
      );
      continue;
    }
    if ((facadeTrimLodDistances as Record<string, number[]>)[kind]) {
      addLodInstances(tile, [[propGeometries[kind], (facadeTrimLodDistances as Record<string, number[]>)[kind], 0]], placements, parameters, tileUniforms.uO, '', {
        refl: false,
      });
      continue;
    }
    if (isMobile) {
      const limit =
        ({
          bench: 130,
          crossingSign: 130,
        } as Record<string, number>)[kind] || 150;
      addLodInstances(tile, [[propGeometries[kind], [limit, limit * 2, limit * 3], 0]], placements, parameters, tileUniforms.uO, '', {
        refl: false,
      });
      continue;
    }
    const mesh = addMesh(
      withBoundingSphere(instancedGeometry(propGeometries[kind], placements, parameters, count, 1), originX + 250, 8, -originY - 250, 365),
      instancedVertex,
      instancedFragment,
      {
        uO: tileUniforms.uO,
      },
      kind == 'panelBalcony' || kind == 'glazedBalcony'
        ? `#define HOME
`
        : '',
      {
        refl: false,
      },
    );
    mesh.userData.visibleDistance =
      ({
        bal: 330,
        kb: 330,
        kg: 330,
        bench: 260,
        crossingSign: 260,
        play: 300,
        swing: 300,
      } as Record<string, number>)[kind] || 0;
    mesh.userData.center = [originX + 250, originY + 250];
    mesh.userData.lastShadowCascade = 1;
    tile.meshes.push(mesh);
    if (kind == 'ironBalcony' || kind == 'panelBalcony' || kind == 'glazedBalcony') {
      (tile.balconyMeshes || (tile.balconyMeshes = [])).push(mesh);
    }
  }
  tile.park = payload.park;
  tile.yardPaths = [];
  for (let offset = 0, yardRoads = payload.yardPaths || ([] as unknown as Float32Array); offset < yardRoads.length;) {
    const coordinateCount = yardRoads[offset];
    const roadWidth = yardRoads[offset + 1];
    tile.yardPaths.push({
      roadClass: 4,
      w: roadWidth,
      laneCount: 0,
      nameIndex: 0,
      z: null,
      points: yardRoads.subarray(offset + 2, offset + 2 + coordinateCount),
    });
    offset += 2 + coordinateCount;
  }
  tile.inst = payload.inst;
  tile.seat = payload.seat;
  tile.origin = [originX, originY];
  finishTile(tile, firstMeshIndex);
  detailTiles.set(tileIndex, tile);
  visibilityStateVisibility.sceneVersion++;
  for (const texture of [tile.groundTexture, tile.tex2]) {
    if (texture) {
      renderer.initTexture(texture);
    }
  }
}
