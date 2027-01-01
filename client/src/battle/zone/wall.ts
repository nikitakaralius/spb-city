import wallFragment from './shaders/wall.frag.wgsl';
import wallVertex from './shaders/wall.vert.wgsl';
import { withDefines } from '../../engine/shared/shader-text.ts';
import { prepareInstances, showInstances } from '../../world/instances.ts';
import type { EngineMesh } from '../../engine/page/render/draw-batching.ts';
import type { Circle } from '../../net/protocol.ts';
import type { DrawKit } from '../../world/instances.ts';

const SIDES = 240;
const BOTTOM = -12;
const TOP = 130;

const FRAGMENT = withDefines(wallFragment, { FADE_HEIGHT: `${TOP - 6}.` });

const createMesh = (kit: DrawKit) => {
  const geometry = new kit.Geometry();
  const ring = Array.from({ length: SIDES }, (_, i) => [Math.cos((i / SIDES) * 2 * Math.PI), Math.sin((i / SIDES) * 2 * Math.PI)]);
  geometry.setAttribute('position', new kit.Attribute(new Float32Array(ring.flatMap(([x, z]) => [x, BOTTOM, z, x, TOP, z])), 3));
  geometry.setIndex(ring.flatMap((_, i) => {
    const [low, next] = [i * 2, ((i + 1) % SIDES) * 2];
    return [low, next, next + 1, low, next + 1, low + 1];
  }));
  prepareInstances(geometry, 1, kit);
  return kit.add(geometry, wallVertex, FRAGMENT, {}, '', { transparent: true, depthWrite: false, noShadow: true, refl: false, renderOrder: 4 });
};

/** Стена вокруг круга { x, y, radius } или ничего. */
export const createWall = () => {
  let mesh: EngineMesh | null = null;
  return (kit: DrawKit, circle: Circle | null) => {
    if (!mesh && !circle) return;
    mesh ??= createMesh(kit);
    showInstances(mesh, circle ? [[[circle.x, -circle.y, circle.radius, 0], [0, 0, 0, 0]]] : []);
  };
};
