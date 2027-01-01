import { Matrix4, Vector4 } from 'three';
import type { Vector3 } from 'three';

const clip = new Vector4();
const turned = new Matrix4();

/**
 * Та же матрица, но вместо z она даёт z минус w: ноль на дальней границе. Вычитать это в шейдере поздно,
 * там от разницы уже ничего не остаётся.
 */
export const fromFarthest = (viewProjection: Matrix4) => {
  const { elements } = turned.copy(viewProjection);
  for (let i = 2; i < 16; i += 4) elements[i] -= elements[i + 1];
  return turned;
};

/**
 * Куда на экране попадает сама камера. Здесь большие числа сокращаются, поэтому считаем с двойной точностью,
 * а камеру берём ровно такой, какой её увидит шейдер.
 */
export const eyeClipOf = (viewProjection: Matrix4, { x, y, z }: Vector3) =>
  clip.set(Math.fround(x), Math.fround(y), Math.fround(z), 1).applyMatrix4(viewProjection);
