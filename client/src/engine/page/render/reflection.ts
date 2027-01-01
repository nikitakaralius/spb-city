import { Matrix4 } from 'three';
import type { PerspectiveCamera } from 'three';

export const clipState = {
  on: 0,
};

/** Снимает в шейдере отсечение по уровню воды: отражение отсекает косая плоскость. */
export const NO_CLIP_DEFINE = '#define NO_CLIP\n';

/** косая ближняя плоскость по уровню воды для отражения */
export function applyObliqueClipPlane(viewProjection: Matrix4, camera: PerspectiveCamera, waterLevel: number) {
  const view = camera.matrixWorldInverse.elements;
  const projection = new Matrix4().copy(camera.projectionMatrix);
  const elements = projection.elements;
  const normalX = view[4];
  const normalY = view[5];
  const normalZ = view[6];
  const planeDistance = camera.matrixWorld.elements[13] - waterLevel;
  if (planeDistance >= 0) {
    return;
  }
  const cornerX = (Math.sign(normalX) + elements[8]) / elements[0];
  const cornerY = (Math.sign(normalY) + elements[9]) / elements[5];
  const cornerW = (1 + elements[10]) / elements[14];
  const scale = 2 / (normalX * cornerX + normalY * cornerY - normalZ + planeDistance * cornerW);
  elements[2] = normalX * scale;
  elements[6] = normalY * scale;
  elements[10] = normalZ * scale + 1;
  elements[14] = planeDistance * scale;
  viewProjection.multiplyMatrices(projection, camera.matrixWorldInverse);
  clipState.on = 1;
}
