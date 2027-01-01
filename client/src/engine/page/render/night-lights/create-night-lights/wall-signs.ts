import {
  BufferAttribute,
  CustomBlending,
  DoubleSide,
  DynamicDrawUsage,
  InstancedBufferAttribute,
  InstancedBufferGeometry,
  Mesh,
  OneFactor,
  OneMinusSrcAlphaFactor,
} from 'three';
import { hash01 } from '../../../../shared/city/grid.ts';
import wallSignFragment from './shaders/wall-sign.frag.wgsl';
import wallSignVertex from './shaders/wall-sign.vert.wgsl';
import type { CreateMaterial } from '../../materials.ts';
import type { Scene } from 'three';

/** неоновые значки на стенах и лампы под козырьками, до 800 */
export function createWallSigns({ createShader, scene }: { createShader: CreateMaterial; scene: Scene }) {
  const signGeometry = new InstancedBufferGeometry()
    .setAttribute('position', new BufferAttribute(new Float32Array([-1, -1, 1, -1, 1, 1, -1, 1]), 2))
    .setAttribute('iA', new InstancedBufferAttribute(new Float32Array(4 * 800), 4).setUsage(DynamicDrawUsage))
    .setAttribute('iB', new InstancedBufferAttribute(new Float32Array(3 * 800), 3).setUsage(DynamicDrawUsage));
  signGeometry.setIndex([0, 1, 2, 0, 2, 3]);
  signGeometry.instanceCount = 0;
  const signMesh = new Mesh(
    signGeometry,
    createShader(
      wallSignVertex,
      wallSignFragment,
      {},
      {
        side: DoubleSide,
        transparent: true,
        blending: CustomBlending,
        blendSrc: OneFactor,
        blendDst: OneMinusSrcAlphaFactor,
      },
    ),
  );
  signMesh.frustumCulled = false;
  signMesh.matrixAutoUpdate = false;
  signMesh.renderOrder = 2;
  signMesh.visible = false;
  scene.add(signMesh);
  const setSigns = (signs: Float32Array[]) => {
    const signPlace = signGeometry.attributes.iA as BufferAttribute;
    const signParams = signGeometry.attributes.iB as BufferAttribute;
    let count = 0;
    for (const sign of signs) {
      if (count >= 800) {
        break;
      }
      if (sign[6] < -2.5) {
        continue;
      }
      const offset = sign[5];
      signPlace.setXYZW(count, sign[0] + -sign[3] * offset, sign[1] + sign[2] * offset, sign[2], sign[3]);
      signParams.setXYZ(
        count++,
        sign[4] + (sign[6] < 0 ? 0 : sign[6] < 2 ? 0.45 : 0.35),
        hash01((sign[0] * 9) | 0, (sign[1] * 7) | 0),
        sign[6],
      );
    }
    signPlace.needsUpdate = signParams.needsUpdate = true;
    signGeometry.instanceCount = count;
    signMesh.visible = count > 0;
  };
  return setSigns;
}
