import {
  BufferAttribute,
  BufferGeometry,
  DoubleSide,
  DynamicDrawUsage,
  InstancedBufferAttribute,
  InstancedBufferGeometry,
  Mesh,
  Points,
  Vector4,
} from 'three';
import { additiveBlend, uniformOf } from './light-mesh.ts';
import lampBeamFragment from './shaders/lamp-beam.frag.wgsl';
import lampBeamVertex from './shaders/lamp-beam.vert.wgsl';
import lightDotFragment from './shaders/light-dot.frag.wgsl';
import streetLampVertex from './shaders/street-lamp.vert.wgsl';
import type { LightTools } from '../create-night-lights.ts';
import type { Uniform } from '../../shared-uniforms.ts';

const createNearPoints = ({ createShader, addLightMesh }: LightTools) => {
  const nearGeometry = new BufferGeometry()
    .setAttribute('aP', new BufferAttribute(new Float32Array(2 * 3000), 2).setUsage(DynamicDrawUsage))
    .setAttribute('aL', new BufferAttribute(new Uint8Array(4 * 3000), 4, true).setUsage(DynamicDrawUsage));
  nearGeometry.setDrawRange(0, 0);
  return addLightMesh(
    new Points(
      nearGeometry,
      createShader(
        streetLampVertex,
        lightDotFragment,
        {
          uNr: uniformOf(new Vector4(0, 0, -2, -1)),
        },
        additiveBlend,
      ),
    ),
  );
};

/** конусы света под фонарями */
const createLampBeams = ({ createShader, addLightMesh }: LightTools) => {
  const beamGeometry = new InstancedBufferGeometry()
    .setAttribute('position', new BufferAttribute(new Float32Array([-1, 0, 1, 0, 1, 1, -1, 1]), 2))
    .setAttribute('aL4', new InstancedBufferAttribute(new Float32Array(1600), 4).setUsage(DynamicDrawUsage));
  beamGeometry.setIndex([0, 1, 2, 0, 2, 3]);
  beamGeometry.instanceCount = 0;
  return addLightMesh(
    new Mesh(
      beamGeometry,
      createShader(
        lampBeamVertex,
        lampBeamFragment,
        {},
        {
          ...additiveBlend,
          side: DoubleSide,
        },
      ),
    ),
    4,
  );
};

/** фонари рядом с игроком: до 3000 точек, у 400 ближайших виден луч */
export function createNearLamps({ createShader, addLightMesh, nearRange }: LightTools & { nearRange: Uniform<Vector4> }) {
  const nearLampPoints = createNearPoints({ createShader, addLightMesh });
  const lampBeams = createLampBeams({ createShader, addLightMesh });
  const place = (lamps: Float32Array, lampCount: number, x: number, y: number, radius: number) => {
    const nearCount = Math.min(lampCount, 3000);
    const attributes = nearLampPoints.geometry.attributes;
    const positions = attributes.aP.array;
    const params = attributes.aL.array;
    const beamData = lampBeams.geometry.attributes.aL4.array;
    let beamCount = 0;
    for (let i = 0; i < nearCount; i++) {
      const offset = i * 5;
      positions[i * 2] = lamps[offset];
      positions[i * 2 + 1] = -lamps[offset + 1];
      params[i * 4] = Math.min(255, lamps[offset + 2] * 4);
      params[i * 4 + 1] = lamps[offset + 3];
      params[i * 4 + 2] = 90;
      if (beamCount < 400 && Math.abs(lamps[offset] - x) < 200 && Math.abs(lamps[offset + 1] - y) < 200) {
        beamData[beamCount * 4] = lamps[offset];
        beamData[beamCount * 4 + 1] = lamps[offset + 2];
        beamData[beamCount * 4 + 2] = -lamps[offset + 1];
        beamData[beamCount * 4 + 3] = lamps[offset + 3] + Math.min(0.98, Math.max(0, lamps[offset + 4]) / 64);
        beamCount++;
      }
    }
    attributes.aP.needsUpdate = attributes.aL.needsUpdate = true;
    lampBeams.geometry.attributes.aL4.needsUpdate = true;
    nearLampPoints.geometry.setDrawRange(0, nearCount);
    lampBeams.geometry.instanceCount = beamCount;
    nearRange.value.set(x, -y, radius * 0.8, radius);
  };
  return { lampBeams, place };
}
