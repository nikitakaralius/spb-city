import { BufferAttribute, BufferGeometry, Vector3 } from 'three';
import { buildPropGeometry } from './build-shape.ts';
export { buildPropGeometry };
import { TILE_SIZE, tileIndexAt } from '../../shared/city/grid.ts';
import instancedFragment from '../shaders/surface/instanced.frag.wgsl';
import instancedVertex from '../shaders/surface/instanced.vert.wgsl';
import { createGrassField } from './grass.ts';
import { currentSky } from '../weather/day-state.ts';
import { makeUniform } from '../render/shared-uniforms.ts';
import { isMobile } from '../render/renderer.ts';
import { isLightDesktop, qualityLevel, qualityLevelState } from '../boot/quality-level.ts';
import { addMesh } from '../render/mesh-registry.ts';
import { detailTiles, tileStreamingState } from '../tiles/tile-streaming.ts';
import { instancedGeometry, leanMode } from '../tiles/visibility.ts';
import { placementState, player } from '../player/placement.ts';
import { roadsNear } from '../city/ground-height.ts';
import { floodState } from '../water/flood.ts';
import type { DrawProp } from '../../shared/geometry/prop-shape.ts';
import type { EngineMesh } from '../render/draw-batching.ts';

export const propGeometriesState = {
  grassMesh: undefined as unknown as EngineMesh,
  instanceOrigin: undefined as unknown as number[],
};

/** готовые модели предметов по именам; у машин по списку: кузов за кузовом */
export type PropGeometries = { [name: string]: BufferGeometry } & {
  cars: BufferGeometry[];
  carsLo: BufferGeometry[];
  kinds: BufferGeometry[];
  kindsLo: BufferGeometry[];
  /** подробные кузова, строятся по требованию */
  hero: (() => BufferGeometry)[];
};

export type BuildPropGeometry = typeof buildPropGeometry;

export const propGeometries = {} as PropGeometries;

/** сетка, пришедшая из воркера плоскими массивами */
interface PackedMesh {
  positions: Float32Array;
  normals: Int8Array | Float32Array;
  colors: Uint8Array | Float32Array;
  indices: Uint16Array | Uint32Array;
}

export function propGeometry(meshData: PackedMesh) {
  const geometry = new BufferGeometry();
  geometry.setAttribute('position', new BufferAttribute(meshData.positions, 3));
  geometry.setAttribute('normal', new BufferAttribute(meshData.normals, 3));
  geometry.setAttribute('color', new BufferAttribute(meshData.colors, 4));
  geometry.setIndex(new BufferAttribute(meshData.indices, 1));
  return geometry;
}

export let grassField: ReturnType<typeof createGrassField>;

export function startGrass() {
  grassField = createGrassField({
    detailTiles,
    tileOf: tileIndexAt,
    tileSize: TILE_SIZE,
    roadsNear,
    player,
  });
}

export function updateGrass() {
  const isVisible =
    !!tileStreamingState.city &&
    placementState.playerMode != 'sub' &&
    placementState.playerMode != 'intro' &&
    player.eyeHeight < 16 &&
    currentSky.win < 0.5 &&
    floodState.waterLevel < 0.05;
  propGeometriesState.grassMesh.userData.on =
    isVisible &&
    !qualityLevelState.economyLevel &&
    !leanMode.on &&
    grassField.update(propGeometriesState.grassMesh, (isMobile ? [5, 6, 6] : isLightDesktop() ? [4, 4] : [5, 9, 12])[qualityLevel]);
}

export const createPropInstances = (describeShape: DrawProp, capacity: number) => {
  const originUniform = makeUniform(new Vector3());
  const geometry = instancedGeometry(
    buildPropGeometry(describeShape),
    new Float32Array(capacity * 4),
    new Float32Array(capacity * 4).fill(1),
    0,
  );
  const mesh = addMesh(
    geometry,
    instancedVertex,
    instancedFragment,
    {
      uO: originUniform,
    },
    '',
    {},
  );
  mesh.userData.originUniform = originUniform;
  mesh.userData.on = false;
  mesh.userData.lastShadowCascade = 1;
  return mesh;
};

propGeometriesState.instanceOrigin = [0, 0];

export const placeInstances = (mesh: EngineMesh, instances: number[][]) => {
  const attributes = mesh.geometry.attributes;
  instances.forEach(([x, y, height, yaw, colorSeed, scaleY], instanceIndex) => {
    attributes.iA.setXYZW(
      instanceIndex,
      x - propGeometriesState.instanceOrigin[0],
      height,
      -(y - propGeometriesState.instanceOrigin[1]),
      Math.PI - yaw,
    );
    attributes.iB.setXYZW(instanceIndex, 1, scaleY ?? 1, 1, colorSeed);
  });
  attributes.iA.needsUpdate = attributes.iB.needsUpdate = true;
  mesh.geometry.instanceCount = instances.length;
  mesh.userData.originUniform.value.set(propGeometriesState.instanceOrigin[0], 0, -propGeometriesState.instanceOrigin[1]);
};
