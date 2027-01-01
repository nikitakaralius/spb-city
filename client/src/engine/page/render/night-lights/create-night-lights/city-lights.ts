import { BufferAttribute, BufferGeometry, Points } from 'three';
import { additiveBlend, freeAfterUpload } from './light-mesh.ts';
import farCarLightsVertex from './shaders/far-car-lights.vert.wgsl';
import lightDotFragment from './shaders/light-dot.frag.wgsl';
import streetLampVertex from './shaders/street-lamp.vert.wgsl';
import type { LightTools } from '../create-night-lights.ts';
import type { NightLightData } from '../build-night-light-data.ts';
import type { Uniform } from '../../shared-uniforms.ts';
import type { Vector4 } from 'three';

/** фонари всего города точками */
export function createLampPoints(built: NightLightData, { createShader, addLightMesh, nearRange }: LightTools & { nearRange: Uniform<Vector4> }) {
  const lampCount = built.lampPositions.length / 2;
  const geometry = new BufferGeometry()
    .setAttribute('aP', freeAfterUpload(new BufferAttribute(built.lampPositions, 2)))
    .setAttribute('aL', freeAfterUpload(new BufferAttribute(built.lampAttributes, 4, true)));
  geometry.setDrawRange(0, lampCount);
  return addLightMesh(
    new Points(
      geometry,
      createShader(
        streetLampVertex,
        lightDotFragment,
        {
          uNr: nearRange,
        },
        additiveBlend,
      ),
    ),
  );
}

/** фары и стоп-сигналы далёкого потока */
export function createCarPoints(built: NightLightData, { createShader, addLightMesh, carDensity }: LightTools & { carDensity: Uniform<number> }) {
  const carCount = built.carPaths.length / 4;
  const carGeometry = new BufferGeometry()
    .setAttribute('aA', freeAfterUpload(new BufferAttribute(built.carPaths, 4)))
    .setAttribute('aB', freeAfterUpload(new BufferAttribute(built.carParams, 4)));
  carGeometry.setDrawRange(0, carCount);
  return addLightMesh(
    new Points(
      carGeometry,
      createShader(
        farCarLightsVertex,
        lightDotFragment,
        {
          uCd: carDensity,
        },
        additiveBlend,
      ),
    ),
  );
}
