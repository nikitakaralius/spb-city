import { DynamicDrawUsage, InstancedBufferAttribute, Vector3 } from 'three';
import * as THREE from 'three';
import { LITE_DEFINE } from '../../render/materials.ts';
import { addMesh } from '../../render/mesh-registry.ts';
import { makeUniform } from '../../render/shared-uniforms.ts';
import instancedFragment from '../../shaders/surface/instanced.frag.wgsl';
import instancedVertex from '../../shaders/surface/instanced.vert.wgsl';
import { instancedGeometry } from '../../tiles/visibility.ts';
import { attachCarInstanceBuffer } from '../../traffic/car-effects.ts';
import { carFragment } from '../../traffic/car-rendering.ts';
import carVertex from '../../traffic/shaders/car.vert.wgsl';
import type { BufferAttribute, BufferGeometry } from 'three';

/** меш из множества копий, положение которых меняется каждый кадр */
export function addDynamicInstances(geometry: BufferGeometry, capacity: number, defines: string) {
  const originUniform = makeUniform(new Vector3());
  const meshGeometry = instancedGeometry(geometry, new Float32Array(capacity * 4), new Float32Array(capacity * 4).fill(1), 0);
  (meshGeometry.attributes.iA as BufferAttribute).setUsage(DynamicDrawUsage);
  const mesh = addMesh(
    meshGeometry,
    instancedVertex,
    instancedFragment,
    {
      uO: originUniform,
    },
    defines,
    {},
  );
  mesh.userData.originUniform = originUniform;
  mesh.userData.on = true;
  mesh.userData.lastShadowCascade = 1;
  return mesh;
}

/** то же для машин и трамваев: у каждой копии есть свой цвет и поворот колёс */
export function addVehicleInstances(geometry: BufferGeometry, capacity: number, isInterleaved?: unknown) {
  const originUniform = makeUniform(new Vector3());
  const meshGeometry = instancedGeometry(geometry, new Float32Array(capacity * 4), new Float32Array(capacity * 4).fill(1), 0);
  meshGeometry.setAttribute(
    'iC',
    new InstancedBufferAttribute(
      new Float32Array(capacity * 4).map((unusedValue, componentIndex) => (componentIndex % 4 == 3 ? 1 : 0)),
      4,
    ),
  );
  for (const attributeName of ['iA', 'iB', 'iC']) {
    (meshGeometry.attributes[attributeName] as BufferAttribute).setUsage(DynamicDrawUsage);
  }
  if (isInterleaved) {
    attachCarInstanceBuffer(THREE, meshGeometry, new Float32Array(capacity * 12));
  }
  const mesh = addMesh(
    meshGeometry,
    carVertex,
    carFragment,
    {
      uO: originUniform,
    },
    LITE_DEFINE,
  );
  mesh.userData.originUniform = originUniform;
  mesh.userData.on = true;
  mesh.userData.lastShadowCascade = 1;
  return mesh;
}
