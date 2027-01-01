import { BufferAttribute, DoubleSide, DynamicDrawUsage, InstancedBufferAttribute, InstancedBufferGeometry, Mesh } from 'three';
import { vectorLength } from '../../../../shared/math/vector-length.ts';
import { lampGlintFragment } from '../../../water/shaders.ts';
import { additiveBlend, freeAfterUpload } from './light-mesh.ts';
import waterGlintVertex from './shaders/water-glint.vert.wgsl';
import type { LightTools } from '../create-night-lights.ts';
import type { NightLightData } from '../build-night-light-data.ts';

/** отражения фонарей в воде; слабому телефону достаются только 1200 ближайших */
export function createWaterGlints(built: NightLightData, { createShader, addLightMesh, isWeakGpu }: LightTools & { isWeakGpu: false | (() => boolean) }) {
  let localGlints: Mesh<InstancedBufferGeometry> | null = null;
  let localGlintsCenter = [1000000000, 0];
  const waterCount = built.waterLampIndices.length;
  const positions = new Float32Array(waterCount * 2);
  const attributes = new Uint8Array(waterCount * 4);
  built.waterLampIndices.forEach((source: number, i: number) => {
    positions.set(built.lampPositions.subarray(source * 2, source * 2 + 2), i * 2);
    attributes.set(built.lampAttributes.subarray(source * 4, source * 4 + 4), i * 4);
  });
  const glintGeometry = new InstancedBufferGeometry()
    .setAttribute('position', new BufferAttribute(new Float32Array([-1, -1, 1, -1, 1, 1, -1, 1, -1, 0, 1, 0]), 2))
    .setAttribute('aP', freeAfterUpload(new InstancedBufferAttribute(positions, 2)))
    .setAttribute('aL', freeAfterUpload(new InstancedBufferAttribute(attributes, 4, true)));
  glintGeometry.setIndex([0, 1, 5, 0, 5, 4, 4, 5, 2, 4, 2, 3]);
  glintGeometry.instanceCount = waterCount;
  const glintMaterial = createShader(
    waterGlintVertex,
    lampGlintFragment,
    {},
    {
      ...additiveBlend,
      side: DoubleSide,
    },
  );
  const waterGlints = addLightMesh(new Mesh(glintGeometry, glintMaterial));
  if (isWeakGpu) {
    const localGeometry = new InstancedBufferGeometry()
      .setAttribute('position', glintGeometry.attributes.position)
      .setAttribute('aP', new InstancedBufferAttribute(new Float32Array(2400), 2).setUsage(DynamicDrawUsage))
      .setAttribute('aL', new InstancedBufferAttribute(new Uint8Array(4800), 4, true).setUsage(DynamicDrawUsage));
    localGeometry.setIndex(glintGeometry.index);
    localGeometry.instanceCount = 0;
    localGlints = addLightMesh(new Mesh(localGeometry, glintMaterial));
    localGlints.userData.glintSources = [positions.slice(), attributes.slice(), waterCount];
  }
  const refreshLocalGlints = (x: number, y: number) => {
    localGlintsCenter = [x, y];
    const [positions, attributes, waterCount] = localGlints!.userData.glintSources;
    const geometry = localGlints!.geometry;
    const positionAttr = geometry.attributes.aP as BufferAttribute;
    const paramAttr = geometry.attributes.aL as BufferAttribute;
    let written = 0;
    for (const range of [400, 1300]) {
      for (let i = 0; i < waterCount && written < 1200; i++) {
        const distance = Math.max(Math.abs(positions[i * 2] - x), Math.abs(positions[i * 2 + 1] + y));
        if (distance < range && (range < 500 || distance >= 400)) {
          positionAttr.array[written * 2] = positions[i * 2];
          positionAttr.array[written * 2 + 1] = positions[i * 2 + 1];
          for (let k = 0; k < 4; k++) {
            paramAttr.array[written * 4 + k] = attributes[i * 4 + k];
          }
          written++;
        }
      }
    }
    positionAttr.needsUpdate = paramAttr.needsUpdate = true;
    geometry.instanceCount = written;
  };
  const step = (x: number, y: number) => {
    if (localGlints) {
      const isWeak = (isWeakGpu as () => boolean)();
      waterGlints.visible = !isWeak;
      localGlints.visible = isWeak;
      if (isWeak && vectorLength(x - localGlintsCenter[0], y - localGlintsCenter[1]) > 150) {
        refreshLocalGlints(x, y);
      }
    }
  };
  return { waterCount, step };
}
