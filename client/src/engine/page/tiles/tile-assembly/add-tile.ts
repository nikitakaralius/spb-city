import { isMobile } from '../../render/renderer.ts';
import { BufferAttribute, InstancedBufferAttribute, InstancedBufferGeometry, Vector3 } from 'three';
import { segmentBuilders, wallSegmentsByTile, yardSegmentsByTile } from '../../player/collision.ts';
import { addMesh, meshes, withBoundingSphere } from '../../render/mesh-registry.ts';
import { makeUniform } from '../../render/shared-uniforms.ts';
import { corniceIndex, isWallShaderFull, tileMatrixUniform, tileScaleUniform, wallDefines } from '../tile-assembly.ts';
import { unpackTrees } from '../../city/spatial-queries.ts';
import { finishTile, releaseAfterUpload, tileGeometry, tileTexture } from './kit.ts';
import wallFragment from '../../shaders/wall.frag.wgsl';
import wallVertex from '../../shaders/wall.vert.wgsl';
import { WET_GROUND_DEFINE, acquireMaterial } from '../../render/materials.ts';
import { isIntegratedGpu } from '../../boot/quality-level.ts';
import farDetailFragment from '../../shaders/far-lite/far-detail.frag.wgsl';
import farDetailVertex from '../../shaders/far-lite/far-detail.vert.wgsl';
import farFacadeVertex from '../../shaders/far-lite/far-facade.vert.wgsl';
import farFacadeFragment from '../../shaders/far-lite/far-facade.frag.wgsl';
import { createNearCornices } from '../../render/near-cornices.ts';
import genericFragment from '../../shaders/surface/generic.frag.wgsl';
import genericVertex from '../../shaders/surface/generic.vert.wgsl';
import instancedFragment from '../../shaders/surface/instanced.frag.wgsl';
import instancedVertex from '../../shaders/surface/instanced.vert.wgsl';
import { tileStreamingState, tiles } from '../tile-streaming.ts';
import { hash01 } from '../../../shared/city/grid.ts';
import { addLodInstances, instancedGeometry, visibilityStateVisibility } from '../visibility.ts';
import { propGeometries } from '../../props/prop-geometries.ts';
import { placeParapetPosts } from '../../props/parapet-posts.ts';
import { releaseBuffer } from '../../../shared/geometry/mesh-unpack.ts';
import { streetLightsState } from '../../render/street-lights.ts';
import type { BufferGeometry, TypedArray } from 'three';
import type { RoofArray, RoofReadback, Tile, TilePayload } from './kit.ts';

/** свою копию крыши геометрия отдаёт сразу после загрузки, а по крышам ещё ходят */
const keepArray = (attribute: BufferAttribute, registry: RoofReadback, key: 'positions' | 'normals' | 'indices') => {
  const previousCallback = attribute.onUploadCallback;
  attribute.onUploadCallback = function (this: BufferAttribute) {
    registry[key] = this.array.slice() as RoofArray;
    previousCallback.call(this);
  };
};

const quadIndex = new BufferAttribute(new Uint16Array([0, 1, 2, 0, 2, 3]), 1);

/** собирает дальнюю плитку: фасады, крыши, земля, фонари, трубы */
export function addTile(payload: TilePayload) {
  if (payload.fences.length && !yardSegmentsByTile.has(payload.tileIndex)) {
    yardSegmentsByTile.set(payload.tileIndex, payload.fences);
    wallSegmentsByTile.delete(payload.tileIndex);
    segmentBuilders.delete(payload.tileIndex);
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
    meshes: [],
    top: payload.top,
    ...unpackTrees(payload.trees),
    lampN: payload.lamps.length / 5,
    lamps: payload.lamps,
    parapets: payload.parapets,
    waterStairs: payload.waterStairs,
    plants: undefined,
    isOccluded: false,
  } as unknown as Tile;
  if (payload.wallCount) {
    const wallGeometry = (index: BufferAttribute, instanceArrays: TypedArray[]) => {
      const geometry = new InstancedBufferGeometry();
      ['aE', 'aY', 'aC', 'aF'].forEach((attributeName, i) =>
        geometry.setAttribute(attributeName, releaseAfterUpload(new InstancedBufferAttribute(instanceArrays[i], 4))),
      );
      geometry.setIndex(index);
      geometry.instanceCount = instanceArrays[0].length / 4;
      return withBoundingSphere(geometry, originX + 250, payload.top / 2, -originY - 250, 430 + payload.top / 2);
    };
    tile.meshes.push(
      (tile.w = addMesh(
        wallGeometry(quadIndex, payload.walls),
        wallVertex,
        wallFragment,
        {
          uO: tileUniforms.uO,
        },
        isWallShaderFull
          ? wallDefines
          : `#define LITE
`,
      )),
    );
    if (isWallShaderFull) {
      tile.w.userData.alternateMaterial = acquireMaterial(
        wallVertex,
        wallFragment,
        {},
        {
          defines: `#define LITE
`,
        },
      );
    }
    if (isIntegratedGpu) {
      tile.w.userData.farMaterial = acquireMaterial(
        farFacadeVertex,
        farFacadeFragment,
        {},
        {
          defines: '',
        },
      );
    }
    if (payload.corn[0].length) {
      tile.corn = addMesh(
        wallGeometry(corniceIndex, payload.corn),
        wallVertex,
        wallFragment,
        {
          uO: tileUniforms.uO,
        },
        `#define CORN
`,
        {},
      );
      tile.corn.userData.lastShadowCascade = 1;
      tile.meshes.push(tile.corn);
      if (isMobile || isIntegratedGpu) {
        tile.nearCornices = createNearCornices(tile.corn, payload.corn);
        tile.corn.userData.lastShadowCascade = 0;
      }
    }
  }
  tile.solid = [];
  if (payload.roof) {
    tile.meshes.push(
      (tile.roof = addMesh(tileGeometry(payload.roof, originX, originY, payload.top), genericVertex, genericFragment, tileUniforms)),
    );
    if (payload.roofIndexCount) {
      const roofGeometry = tile.roof.geometry;
      const readback: RoofReadback = (tile.roofReadback = {
        roofIndexCount: payload.roofIndexCount,
        roofIndexStart: payload.roofIndexStart,
      });
      keepArray(roofGeometry.attributes.aP as BufferAttribute, readback, 'positions');
      keepArray(roofGeometry.attributes.aN as BufferAttribute, readback, 'normals');
      keepArray(roofGeometry.index!, readback, 'indices');
    }
    tile.roof.userData.drawEnd = payload.fullRangeEnd;
    tile.roof.userData.midRangeStart = payload.startWithoutTiny;
    tile.roof.userData.farRangeStart = payload.startWithoutSmall;
    tile.roof.userData.compactRange = (payload.roofCapRange && [payload.compactRangeStart, ...payload.roofCapRange]) as number[] | undefined;
  }
  tile.groundTexture = tileTexture(payload.groundImage, 256);
  if (payload.land) {
    const texturedUniforms = {
      ...tileUniforms,
      uRas: makeUniform(tile.groundTexture),
    };
    tile.meshes.push(
      (tile.land = addMesh(
        tileGeometry(payload.land, originX, originY, 1),
        genericVertex,
        genericFragment,
        texturedUniforms,
        WET_GROUND_DEFINE,
        {
          noShadow: true,
          refl: false,
        },
      )),
    );
    if (tile.roof && (Math.abs(originX + 250) > 430 || Math.abs(originY + 250) > 430)) {
      tile.roof.userData.alternateMaterial = acquireMaterial(genericVertex, genericFragment, texturedUniforms, {
        defines: '',
      });
      if (isIntegratedGpu) {
        tile.roof.userData.farMaterial = acquireMaterial(farDetailVertex, farDetailFragment, texturedUniforms, {
          defines: '',
        });
      }
    }
    if (isIntegratedGpu) {
      tile.land.userData.isGround = 1;
      tile.land.userData.farMaterial = acquireMaterial(farDetailVertex, farDetailFragment, texturedUniforms, {
        defines: '',
      });
    }
  }
  if (isIntegratedGpu && tile.roof && !tile.roof.userData.farMaterial) {
    tile.roof.userData.farMaterial = acquireMaterial(
      farDetailVertex,
      farDetailFragment,
      {
        ...tileUniforms,
        uRas: makeUniform(tile.groundTexture),
      },
      {
        defines: '',
      },
    );
  }
  tileStreamingState.treeField.tile(tile, payload);
  for (const mesh of [tile.roof, tile.chimneys]) {
    if (mesh) {
      mesh.userData.cut = (passKind: string) => passKind != 'r' || mesh.userData.z! < 900;
    }
  }
  if (tile.lampN) {
    const lampCount = tile.lampN;
    const lampPlacements = new Float32Array(lampCount * 4);
    const lampParameters = new Float32Array(lampCount * 4);
    const countsByKind = [0, 0, 0, 0];
    for (let i = 0; i < lampCount; i++) {
      countsByKind[payload.lamps[i * 5 + 4]]++;
    }
    const oldLampCount = countsByKind[0];
    const nextIndexByKind = [0, oldLampCount, oldLampCount + countsByKind[1], lampCount - countsByKind[3]];
    for (let i = 0; i < lampCount; i++) {
      const lamps = payload.lamps;
      const sourceOffset = i * 5;
      const targetOffset = nextIndexByKind[lamps[sourceOffset + 4]]++ * 4;
      lampPlacements[targetOffset] = lamps[sourceOffset];
      lampPlacements[targetOffset + 1] = lamps[sourceOffset + 1];
      lampPlacements[targetOffset + 2] = lamps[sourceOffset + 2];
      lampPlacements[targetOffset + 3] = lamps[sourceOffset + 3];
      lampParameters[targetOffset] = lampParameters[targetOffset + 1] = lampParameters[targetOffset + 2] = 1;
      lampParameters[targetOffset + 3] = hash01(i, tileIndex);
    }
    const addLampKind = (geometry: BufferGeometry, first: number, count: number, farGeometry: BufferGeometry | false) => {
      if (!count) {
        return;
      }
      if (farGeometry) {
        addLodInstances(
          tile,
          [
            [geometry, [40, 110, 300], 0],
            [farGeometry, [farGeometry === geometry ? 340 : 520, 900, 901], 0],
          ],
          lampPlacements.slice(first * 4, (first + count) * 4),
          lampParameters.slice(first * 4, (first + count) * 4),
          tileUniforms.uO,
          '',
          {
            refl: false,
          },
        );
        tile.lodGroups![tile.lodGroups!.length - 1].isLampGroup = 1;
        return;
      }
      const mesh = addMesh(
        withBoundingSphere(
          instancedGeometry(
            geometry,
            lampPlacements.slice(first * 4, (first + count) * 4),
            lampParameters.slice(first * 4, (first + count) * 4),
            count,
            1,
          ),
          originX + 250,
          5,
          -originY - 250,
          370,
        ),
        instancedVertex,
        instancedFragment,
        {
          uO: tileUniforms.uO,
        },
        '',
        {
          refl: false,
        },
      );
      mesh.userData.lastShadowCascade = 0;
      tile.meshes.push(mesh);
      (tile.shortRangeMeshes || (tile.shortRangeMeshes = [])).push(mesh);
    };
    addLampKind(propGeometries.lampOld, 0, oldLampCount, propGeometries.lampLo);
    addLampKind(propGeometries.lampNew, oldLampCount, countsByKind[1], isMobile && propGeometries.lampNew);
    addLampKind(propGeometries.lampNev, oldLampCount + countsByKind[1], countsByKind[2], propGeometries.lampNvL);
  }
  {
    const [postPlacements, postParameters] = placeParapetPosts(tile, payload.parapets);
    if (postPlacements.length) {
      addLodInstances(
        tile,
        [
          [propGeometries.post, [0, 45, 80], 0],
          [propGeometries.postLo, [180, 260, 420], 0],
        ],
        postPlacements,
        postParameters,
        tileUniforms.uO,
        '',
        {
          refl: false,
        },
      );
    }
  }
  {
    const placementsByKind: number[][] = [[], []];
    const parametersByKind: number[][] = [[], []];
    for (let i = 0; i < payload.dormersAndAntennas.length; i += 5) {
      const [x, y, z, angle, kind] = payload.dormersAndAntennas.subarray(i, i + 5);
      placementsByKind[kind].push(x, y, z, angle);
      parametersByKind[kind].push(1, 1, 1, hash01(x * 7, z * 7));
      tile.solid.push(
        kind ? [x, z, angle, 0.12, 0.12, y + 3.4] : [x - Math.sin(angle) * 0.75, z - Math.cos(angle) * 0.75, angle, 0.8, 0.9, y + 1.2],
      );
    }
    [propGeometries.dorm, propGeometries.antenna].forEach((geometry, kind) => {
      const count = placementsByKind[kind].length / 4;
      if (!count) {
        return;
      }
      if (isMobile) {
        return addLodInstances(
          tile,
          [[geometry, [kind ? 170 : 260, 900, 900], -1]],
          new Float32Array(placementsByKind[kind]),
          new Float32Array(parametersByKind[kind]),
          tileUniforms.uO,
          '',
          {
            refl: false,
          },
        );
      }
      const mesh = addMesh(
        withBoundingSphere(
          instancedGeometry(geometry, new Float32Array(placementsByKind[kind]), new Float32Array(parametersByKind[kind]), count, 1),
          originX + 250,
          15,
          -originY - 250,
          400,
        ),
        instancedVertex,
        instancedFragment,
        {
          uO: tileUniforms.uO,
        },
        '',
        {
          refl: false,
        },
      );
      mesh.userData.lastShadowCascade = 1;
      tile.meshes.push(mesh);
      (tile.shortRangeMeshes || (tile.shortRangeMeshes = [])).push(mesh);
    });
  }
  const chimneyCount = payload.chimneys.length / 4;
  if (chimneyCount) {
    const placements = new Float32Array(chimneyCount * 4);
    const sizes = new Float32Array(chimneyCount * 4);
    for (let i = 0; i < chimneyCount; i++) {
      const offset = i * 4;
      const x = payload.chimneys[offset];
      const y = payload.chimneys[offset + 1];
      const z = payload.chimneys[offset + 2];
      const packedKind = payload.chimneys[offset + 3];
      const kind = Math.round(packedKind);
      const angle = (packedKind - kind) * 20;
      const jitter = hash01(x * 9, z * 9);
      const isShaft = kind == 4 || kind == 5;
      const isVent = kind > 5;
      const width = isShaft ? 4 + jitter * 3 : isVent ? 1.7 : kind == 1 ? 1.9 : 0.9;
      const height = isShaft ? 2.4 + jitter : isVent ? 1.3 + jitter * 0.5 : 1.5 + jitter * 1.2;
      const depth = isShaft ? 3.2 + jitter * 2 : isVent ? 0.8 : 0.7;
      placements[offset] = x;
      placements[offset + 1] = y;
      placements[offset + 2] = z;
      placements[offset + 3] = angle;
      tile.solid.push([x, z, angle, width / 2 + 0.28, depth / 2 + 0.28, y + height * 1.08]);
      sizes[offset] = width;
      sizes[offset + 1] = height;
      sizes[offset + 2] = depth;
      sizes[offset + 3] = isShaft ? (kind == 5 ? 0.97 : 0.9) : kind == 6 ? 0.97 : jitter * 0.8;
    }
    if (isMobile) {
      addLodInstances(tile, [[propGeometries.chim, [420, 1600, 2500], -1]], placements, sizes, tileUniforms.uO, '', {
        refl: false,
      });
    } else {
      tile.meshes.push(
        (tile.chimneys = addMesh(
          withBoundingSphere(
            instancedGeometry(propGeometries.chim, placements, sizes, chimneyCount, 1),
            originX + 250,
            15,
            -originY - 250,
            400,
          ),
          instancedVertex,
          instancedFragment,
          {
            uO: tileUniforms.uO,
          },
        )),
      );
      tile.chimneys.userData.lastShadowCascade = 1;
      tile.chimneys.userData.reflectionDistance = 800;
    }
  }
  for (const usedArray of [payload.trees, payload.chimneys, payload.dormersAndAntennas]) {
    releaseBuffer(usedArray.buffer);
  }
  for (let meshIndex = firstMeshIndex; meshIndex < meshes.length; meshIndex++) {
    meshes[meshIndex].userData.reflectionDistance ||= 5000;
  }
  finishTile(tile, firstMeshIndex);
  tiles.set(tileIndex, tile);
  visibilityStateVisibility.sceneVersion++;
  streetLightsState.isLampMapDirty = true;
}
