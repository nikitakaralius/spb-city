import { BufferAttribute, DynamicDrawUsage, InstancedBufferAttribute, InstancedBufferGeometry, Vector3 } from 'three';
import breathFragment from './shaders/breath.frag.wgsl';
import breathVertex from './shaders/breath.vert.wgsl';
import type { AddMesh } from './crowd-meshes.ts';
import type { EngineMesh } from '../../../render/draw-batching.ts';
import type { CrowdPerson } from '../../walkers/kit.ts';
import type { Appearance } from './appearance.ts';

/** пар изо рта у ближних прохожих зимой */
export function createBreath(addMesh: AddMesh) {
  let breathMesh: EngineMesh | null = null;
  const getBreathMesh = () => {
    if (breathMesh) {
      return breathMesh;
    }
    const geometry = new InstancedBufferGeometry();
    geometry.setAttribute(
      'position',
      new BufferAttribute(new Float32Array([...Array(3)].flatMap(() => [-1.4, -1.4, 1.4, -1.4, 1.4, 1.4, -1.4, 1.4])), 2),
    );
    geometry.setIndex([0, 1, 2].flatMap((quad) => [0, 1, 2, 0, 2, 3].map((vertex) => vertex + quad * 4)));
    for (const attributeName of ['iA', 'iB']) {
      geometry.setAttribute(attributeName, new InstancedBufferAttribute(new Float32Array(160), 4).setUsage(DynamicDrawUsage));
    }
    geometry.instanceCount = 0;
    const origin = {
      value: new Vector3(),
    };
    const mesh = addMesh(
      geometry,
      breathVertex,
      breathFragment,
      {
        uO: origin,
      },
      '',
      {
        transparent: true,
        depthWrite: false,
        noShadow: true,
        refl: false,
        renderOrder: 40,
      },
    );
    mesh.userData.originUniform = origin;
    return (breathMesh = mesh);
  };
  return {
    getMesh: () => breathMesh,
    add(person: CrowdPerson, look: Appearance, origin: number[], breathCount: number) {
      const breath = getBreathMesh().geometry.attributes;
      const headYaw = person.yaw - (person.headYaw || 0);
      const mouthHeight =
        person.heightScale < 0.8 ? ((1.12 * look.heightScale) / 0.6) * 0.66 : look.heightScale * (person.sit ? 1.12 : 1.6);
      breath.iA.setXYZW(
        breathCount,
        person.x - origin[0] + Math.sin(headYaw) * 0.12,
        (person.z || 0) + 0.17 + mouthHeight,
        -(person.y - origin[1]) - Math.cos(headYaw) * 0.12,
        Math.PI - headYaw,
      );
      breath.iB.setXYZW(breathCount, (person.seed * 7.3) % 1, 0, 0, 0);
    },
    show(breathCount: number, origin: number[]) {
      if (!breathMesh) {
        return;
      }
      breathMesh.userData.on = breathCount > 0;
      breathMesh.geometry.instanceCount = breathCount;
      if (breathCount) {
        breathMesh.userData.originUniform.value.set(origin[0], 0, -origin[1]);
        for (const attributeName of ['iA', 'iB']) {
          breathMesh.geometry.attributes[attributeName].needsUpdate = true;
        }
      }
    },
  };
}
