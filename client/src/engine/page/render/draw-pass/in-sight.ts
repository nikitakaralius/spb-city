import { Sphere } from 'three';
import { horizonOcclusion } from '../draw-pass.ts';
import { isSphereVisible } from './view-frustum.ts';

const sphere = new Sphere();

/** виден ли проходу предмет радиуса radius: он в поле зрения и не за домами. Спрашивать только из cut, пока проход идёт */
export const isInSight = (pass: string, x: number, y: number, z: number, radius: number) => {
  sphere.center.set(x, y, z);
  sphere.radius = radius;
  return isSphereVisible(sphere) && (pass == 'd' || !horizonOcclusion?.isBoxHidden(x - radius, -z - radius, x + radius, -z + radius, y + radius));
};
