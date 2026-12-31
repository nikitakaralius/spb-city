import fragment from './shaders/rope.frag.glsl';
import vertex from './shaders/rope.vert.glsl';
import { prepareInstances, showInstances } from './instances.ts';
import type { EngineMesh } from '../engine/page/render/draw-batching.ts';
import type { DrawKit } from './instances.ts';

/** натянутый трос от руки до точки зацепа, в координатах сцены */
export interface Line {
  from: number[];
  to: number[];
}

const LIMIT = 24;

const createMesh = (kit: DrawKit) => {
  const geometry = new kit.Geometry();
  geometry.setAttribute('position', new kit.Attribute(new Float32Array([-1, 0, 1, 0, 1, 1, -1, 1]), 2));
  geometry.setIndex([0, 1, 2, 0, 2, 3]);
  prepareInstances(geometry, LIMIT, kit);
  return kit.add(geometry, vertex, fragment, {}, '', { noShadow: true, refl: false });
};

/** Рисует все тросы одной сеткой. */
export const createRopeLayer = () => {
  let mesh: EngineMesh | null = null;
  return (kit: DrawKit, lines: Line[]) => {
    if (!mesh && !lines.length) return;
    mesh ??= createMesh(kit);
    showInstances(mesh, lines.slice(0, LIMIT).map(({ from, to }) => [[...from, 0], [...to, 0]]));
  };
};
