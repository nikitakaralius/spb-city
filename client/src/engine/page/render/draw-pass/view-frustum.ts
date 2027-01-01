import { Frustum } from 'three';
import { clipState } from '../reflection.ts';
import { sharedUniforms } from '../shared-uniforms.ts';
import { touchesView } from './bounds.ts';
import type { Sphere } from 'three';
import type { Bounds } from './bounds.ts';

const frustum = new Frustum();

export const frustumPlanes = new Float64Array(24);

/** берёт плоскости обзора из матрицы прохода, под отражением нижняя плоскость не отсекает */
export const readFrustumPlanes = () => {
  frustum.setFromProjectionMatrix(sharedUniforms.uVP.value);
  for (let planeIndex = 0; planeIndex < 6; planeIndex++) {
    const plane = frustum.planes[planeIndex];
    const planeNormal = plane.normal;
    const offset = planeIndex * 4;
    frustumPlanes[offset] = planeNormal.x;
    frustumPlanes[offset + 1] = planeNormal.y;
    frustumPlanes[offset + 2] = planeNormal.z;
    frustumPlanes[offset + 3] = plane.constant;
  }
  if (clipState.on) {
    frustumPlanes[16] = frustumPlanes[17] = frustumPlanes[18] = 0;
    frustumPlanes[19] = 1;
  }
};

export const isSphereVisible = (sphere: Sphere) => {
  const center = sphere.center;
  const minDistance = -sphere.radius;
  for (let i = 0; i < 24; i += 4) {
    if (
      frustumPlanes[i] * center.x + frustumPlanes[i + 1] * center.y + frustumPlanes[i + 2] * center.z + frustumPlanes[i + 3] <
      minDistance
    ) {
      return false;
    }
  }
  return true;
};

export const areBoundsVisible = (bounds: Bounds) => touchesView(frustumPlanes, bounds, 1);

export const isBoxVisible = (box: number[], halfSize: number) => {
  for (let i = 0; i < 24; i += 4) {
    if (
      frustumPlanes[i] * box[0] +
        frustumPlanes[i + 1] * box[1] +
        frustumPlanes[i + 2] * box[2] +
        frustumPlanes[i + 3] +
        (Math.abs(frustumPlanes[i]) + Math.abs(frustumPlanes[i + 2])) * halfSize +
        Math.abs(frustumPlanes[i + 1]) * box[3] <
      0
    ) {
      return false;
    }
  }
  return true;
};
