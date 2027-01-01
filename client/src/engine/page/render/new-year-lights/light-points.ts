import {
  BufferAttribute,
  BufferGeometry,
  CustomBlending,
  DynamicDrawUsage,
  InstancedBufferAttribute,
  InstancedBufferGeometry,
  OneFactor,
  Points,
} from 'three';
import treeGarlandFragment from './shaders/tree-garland.frag.wgsl';
import treeGarlandVertex from './shaders/tree-garland.vert.wgsl';
import { placeTreeBulbs } from './tree-bulbs.ts';
import type { BranchedTree } from './tree-bulbs.ts';
import type { CreateMaterial } from '../materials.ts';
import type { GarlandBuilder } from './garland-builder.ts';
import type { Uniform } from '../shared-uniforms.ts';

const additiveBlend = {
  transparent: true,
  depthWrite: false,
  blending: CustomBlending,
  blendSrc: OneFactor,
  blendDst: OneFactor,
};

/** все лампочки украшений одним набором точек */
interface LightPointTools {
  createShader: CreateMaterial;
  brightness: Uniform<number>;
}

export type TreePoints = ReturnType<typeof createTreePoints>;

export function createDecorPoints({ positions, attributes }: Pick<GarlandBuilder, 'positions' | 'attributes'>, { createShader, brightness }: LightPointTools) {
  const decorGeometry = new BufferGeometry()
    .setAttribute('aP', new BufferAttribute(new Float32Array(positions), 3))
    .setAttribute('aL', new BufferAttribute(new Uint8Array(attributes), 4, true));
  decorGeometry.setDrawRange(0, positions.length / 3);
  return new Points(
    decorGeometry,
    createShader(
      treeGarlandVertex,
      treeGarlandFragment,
      {
        uOn: brightness,
      },
      additiveBlend,
    ),
  );
}

/** гирлянда на дереве одного вида, до 500 деревьев сразу */
export function createTreePoints(species: number, treeModel: BranchedTree, { createShader, brightness }: LightPointTools) {
  const { positions, attributes } = placeTreeBulbs(species, treeModel);
  const treeGeometry = new InstancedBufferGeometry()
    .setAttribute('aP', new BufferAttribute(new Float32Array(positions), 3))
    .setAttribute('aL', new BufferAttribute(new Uint8Array(attributes), 4, true))
    .setAttribute('iT', new InstancedBufferAttribute(new Float32Array(4 * 500), 4).setUsage(DynamicDrawUsage))
    .setAttribute('iH', new InstancedBufferAttribute(new Float32Array(1000), 2).setUsage(DynamicDrawUsage));
  treeGeometry.instanceCount = 0;
  treeGeometry.setDrawRange(0, positions.length / 3);
  return new Points(
    treeGeometry,
    createShader(
      treeGarlandVertex,
      treeGarlandFragment,
      {
        uOn: brightness,
      },
      {
        ...additiveBlend,
        defines: `#define TR
`,
      },
    ),
  );
}
