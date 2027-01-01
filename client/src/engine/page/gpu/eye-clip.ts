import { Vector4 } from 'three';
import type { Matrix4, Vector3 } from 'three';

const clip = new Vector4();

/**
 * Куда на экране попадает сама камера. Здесь большие числа сокращаются, поэтому считаем с двойной точностью,
 * а камеру берём ровно такой, какой её увидит шейдер.
 */
export const eyeClipOf = (viewProjection: Matrix4, { x, y, z }: Vector3) =>
  clip.set(Math.fround(x), Math.fround(y), Math.fround(z), 1).applyMatrix4(viewProjection);
