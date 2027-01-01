import { Mesh, Scene, Sphere, Vector3 } from 'three';
import basicDecalFragment from '../shaders/lite/basic-decal.frag.glsl';
import liteVehicleFragment from '../shaders/lite/lite-vehicle.frag.glsl';
import wallVertex from '../shaders/wall.vert.glsl';
import genericVertex from '../shaders/surface/generic.vert.glsl';
import instancedFragment from '../shaders/surface/instanced.frag.glsl';
import instancedSimpleFragment from '../shaders/surface/instanced-simple.frag.glsl';
import instancedVertex from '../shaders/surface/instanced.vert.glsl';
import { releaseBuffer } from '../../shared/geometry/mesh-unpack.ts';
import { carFragment } from '../traffic/car-rendering.ts';
import carVertex from '../traffic/shaders/car.vert.glsl';
import { BatchState } from './draw-batching.ts';
import { acquireMaterial, activeMaterialOf, keepLiteDefine, liteFragmentFor, releaseMaterial, shaderIdOf } from './materials.ts';
import { compileScheduler } from './shader-queue.ts';
import { isVeilUp } from '../boot/enter-city.ts';
import { visibilityStateVisibility } from '../tiles/visibility.ts';
import { placementState } from '../player/placement.ts';
import type { BufferAttribute, BufferGeometry, DataTexture, InterleavedBufferAttribute } from 'three';
import type { EngineGeometry, EngineMesh } from './draw-batching.ts';
import type { MaterialOptions } from './materials.ts';
import type { UniformMap } from './three-internals.ts';
import type { BaseTile } from '../tiles/tile-assembly/kit.ts';

export const scene = new Scene();

export function startScene() {
  scene.matrixWorldAutoUpdate = false;
}

export const meshes: EngineMesh[] = [];

const materialSortRank = (vertex: string, defines: string) =>
  vertex === wallVertex
    ? defines.includes('CORN')
      ? 1
      : 0
    : vertex === genericVertex
      ? defines.includes('WETR')
        ? 20
        : defines.includes('LM')
          ? 2
          : 3
      : vertex === instancedVertex || vertex === carVertex
        ? 4 + (shaderIdOf('i' + defines) % 12)
        : 18;

/** добавляет меш с основным, теневым и лёгким материалом */
export const addMesh = (
  geometry: EngineGeometry,
  vertex: string,
  fragment: string,
  uniforms: UniformMap,
  defines = '',
  options: MaterialOptions = {},
): EngineMesh => {
  const material = acquireMaterial(vertex, fragment, uniforms, {
    defines,
    ...options,
  });
  const mesh = new Mesh(geometry, material) as unknown as EngineMesh;
  mesh.frustumCulled = false;
  mesh.matrixAutoUpdate = false;
  mesh.userData = new BatchState({
    mainMaterial: material,
    hasInstanceData: !!geometry.attributes.iA,
    isInstanced: !!geometry.isInstancedBufferGeometry,
    depthMaterial: options.noShadow
      ? null
      : acquireMaterial(vertex, fragment, uniforms, {
          defines:
            defines +
            `#define DEPTH
`,
          colorWrite: false,
        }),
    uO: uniforms.uO && uniforms.uO.value,
    sortRank: (options.renderOrder || 0) * 100000000 + materialSortRank(vertex, defines) * 1000000,
    liteMaterial:
      liteFragmentFor(fragment, defines) && (fragment !== instancedFragment || vertex === instancedVertex)
        ? acquireMaterial(vertex, liteFragmentFor(fragment, defines) as string, uniforms, {
            ...options,
            defines: keepLiteDefine(defines),
          })
        : fragment === instancedFragment && vertex !== instancedVertex && !defines
            ? acquireMaterial(vertex, instancedSimpleFragment, uniforms, {
                defines,
                ...options,
              })
            : null,
    weakMaterial:
      compileScheduler &&
      (fragment === carFragment ||
        defines ==
          `#define DECAL
`)
        ? () =>
            acquireMaterial(vertex, fragment === carFragment ? liteVehicleFragment : basicDecalFragment, uniforms, {
              ...options,
              defines: fragment === carFragment ? '' : defines,
            })
        : undefined,
    refl: options.refl !== false,
    near: 0,
    on: true,
  });
  mesh.renderOrder = options.renderOrder || 0;
  meshes.push(mesh);
  if (!geometry.attributes.iA) {
    mesh.userData.up = 0;
    uploadQueue.push(mesh);
  }
  return mesh;
};

export const uploadQueue: EngineMesh[] = [];

const UPLOAD_BYTES_PER_FRAME = 1200000;

export const tilesAwaitingUpload: BaseTile[] = [];

let uploadBudget = 0;

export const uploadBatch: EngineMesh[] = [];

const geometryByteSize = (geometry: EngineGeometry) => {
  let byteSize = geometry.index ? geometry.index.array.byteLength : 0;
  for (const attributeName in geometry.attributes) {
    byteSize += geometry.attributes[attributeName].array.byteLength;
  }
  return byteSize;
};

/** порциями разрешает загрузку мешей и отмечает готовые плитки */
export const scheduleUploads = () => {
  uploadBudget = placementState.pendingJump || isVeilUp ? 1000000000 : UPLOAD_BYTES_PER_FRAME;
  uploadBatch.length = 0;
  for (let i = uploadQueue.length; i-- && uploadBudget > 0;) {
    const mesh = uploadQueue.shift()!;
    const drawState = mesh.userData;
    if (!drawState.dead) {
      {
        const ticket = activeMaterialOf(drawState).userData.ok;
        if (
          !ticket.r &&
          (drawState.on &&
            ((drawState.z || 0) < 500 ? ticket.see(drawState.liteMaterial ? 3 : 2) : ticket.want(drawState.liteMaterial ? 3 : 1)),
          !drawState.liteMaterial || !drawState.liteMaterial.userData.ok.r)
        ) {
          if (drawState.liteMaterial && drawState.on) {
            if ((drawState.z || 0) < 500) {
              drawState.liteMaterial.userData.ok.see(4);
            } else {
              drawState.liteMaterial.userData.ok.want(4);
            }
          }
          uploadQueue.push(mesh);
          continue;
        }
      }
      drawState.up = 1;
      uploadBudget -= geometryByteSize(mesh.geometry);
      if (uploadBudget < 100000000 && (drawState.z || 0) < 400) {
        uploadBatch.push(mesh);
      }
    }
  }
  for (let tileIndex = tilesAwaitingUpload.length; tileIndex--;) {
    const tile = tilesAwaitingUpload[tileIndex];
    const tileMeshes = tile.meshes;
    if (tileMeshes.length && tileMeshes[0].userData.dead) {
      tilesAwaitingUpload.splice(tileIndex, 1);
    } else if (tileMeshes.every((mesh) => mesh.userData.up !== 0 || !mesh.userData.mainMaterial.userData.ok.r)) {
      tile.isReady = 1;
      visibilityStateVisibility.sceneVersion++;
      tilesAwaitingUpload.splice(tileIndex, 1);
    }
  }
};

/** Массив вершин, память которого мы вернём сами. */
type OwnedAttribute = (BufferAttribute | InterleavedBufferAttribute) & { own?: boolean | number };

const freeAttribute = (attribute: OwnedAttribute | null) => {
  if (attribute && attribute.own && attribute.array.length) {
    releaseBuffer(attribute.array.buffer as ArrayBuffer);
    (attribute as { array: ArrayLike<number> }).array = new (attribute.array.constructor as Float32ArrayConstructor)(0);
  }
};

export const freeTexture = (texture: DataTexture | null | undefined) => {
  if (texture) {
    if (texture.image.data) {
      releaseBuffer(texture.image.data.buffer as ArrayBuffer);
      texture.image.data = null;
    }
    texture.dispose();
  }
};

/** убирает меш и освобождает сетку и материалы */
export const dropMesh = (mesh: EngineMesh | null | undefined) => {
  if (!mesh) {
    return;
  }
  mesh.userData.dead = 1;
  const meshIndex = meshes.indexOf(mesh);
  if (meshIndex >= 0) {
    meshes.splice(meshIndex, 1);
  }
  const geometry = mesh.geometry;
  const attributes = geometry.attributes;
  for (const attributeName in attributes) {
    freeAttribute(attributes[attributeName]);
  }
  freeAttribute(geometry.index);
  if (attributes.iA) {
    for (const attributeName in attributes) {
      if (attributeName != 'iA' && attributeName != 'iB') {
        geometry.deleteAttribute(attributeName);
      }
    }
    geometry.index = null;
  } else if (attributes.aE) {
    geometry.index = null;
  }
  geometry.dispose();
  releaseMaterial(mesh.userData.mainMaterial);
  releaseMaterial(mesh.userData.alternateMaterial);
  releaseMaterial(mesh.userData.farMaterial);
  releaseMaterial(mesh.userData.depthMaterial);
};

export const withBoundingSphere = <Geometry extends BufferGeometry>(geometry: Geometry, x: number, y: number, z: number, radius: number) => {
  geometry.boundingSphere = new Sphere(new Vector3(x, y, z), radius);
  return geometry;
};
