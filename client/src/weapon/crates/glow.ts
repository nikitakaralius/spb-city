import glowVertex from './shaders/find-glow.vert.wgsl';
import glowFragment from './shaders/find-glow.frag.wgsl';
import { prepareInstances, showInstances } from '../../world/instances.ts';
import type { EngineMesh } from '../../engine/page/render/draw-batching.ts';
import type { DrawKit } from '../../world/instances.ts';

interface LitSpot {
  x: number;
  y: number;
  height: number;
  color: number[];
}

export const YELLOW = [1, 0.66, 0.12];
export const GREEN = [0.12, 0.85, 0.36];
export const BLUE = [0.1, 0.45, 1];
export const ORANGE = [1, 0.34, 0.1];

const HALO = [[-1, -1, 0], [1, -1, 0], [1, 1, 0], [-1, 1, 0]];
/** радиус свечения в метрах */
const SIZE = 1.15;
const SPOT = [[-1, -1, 1], [1, -1, 1], [1, 1, 1], [-1, 1, 1]];

/** Мягкое свечение вокруг вещи и пятно на земле. Издалека и с парашюта его не видно. */
export const createGlow = (limit: number) => {
  let mesh: EngineMesh | null = null;

  const build = (kit: DrawKit) => {
    const geometry = new kit.Geometry();
    geometry.setAttribute('position', new kit.Attribute(new Float32Array([...HALO, ...SPOT].flat()), 3));
    geometry.setIndex([0, 1, 2, 0, 2, 3, 4, 5, 6, 4, 6, 7]);
    prepareInstances(geometry, limit, kit);
    return kit.add(geometry, glowVertex, glowFragment, {}, '', { side: 2, transparent: true, depthWrite: false, renderOrder: 3, noShadow: true, refl: false });
  };

  return (kit: DrawKit, spots: LitSpot[]) => {
    if (!mesh && !spots.length) return;
    mesh ??= build(kit);
    showInstances(mesh, spots.slice(0, limit).map(({ x, y, height, color }) => [[x, height, -y, 0], [...color, SIZE]]));
  };
};
