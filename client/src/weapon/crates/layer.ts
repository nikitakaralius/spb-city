import crateVertex from './shaders/crate.vert.glsl';
import crateFragment from './shaders/crate.frag.glsl';
import { prepareInstances, showInSight } from '../../world/instances.ts';
import type { EngineMesh } from '../../engine/page/render/draw-batching.ts';
import type { DrawKit } from '../../world/instances.ts';

/** ящик или сумка на земле, size: доля полного размера */
interface Laid {
  x: number;
  y: number;
  height: number;
  yaw: number;
  size: number;
}

/** Рисует одинаковые ящики одной сеткой: до limit штук сразу. Сетка собирается к первому ящику. */
export const createLayer = (createMesh: () => number[], limit: number) => {
  let layer: EngineMesh | null = null;
  let radius = 0;

  const build = (kit: DrawKit) => {
    const mesh = createMesh();
    const geometry = new kit.Geometry();
    for (let i = 0; i < mesh.length; i += 9) radius = Math.max(radius, Math.hypot(mesh[i], mesh[i + 1], mesh[i + 2]));
    ['position', 'normal', 'color'].forEach((name, part) =>
      geometry.setAttribute(name, new kit.Attribute(Float32Array.from({ length: mesh.length / 3 }, (_, i) => mesh[Math.floor(i / 3) * 9 + part * 3 + (i % 3)]), 3)));
    prepareInstances(geometry, limit, kit);
    return kit.add(geometry, crateVertex, crateFragment, {}, '', { side: 2, noShadow: true, refl: false });
  };

  return (kit: DrawKit, crates: Laid[]) => {
    if (!layer && !crates.length) return;
    layer ??= build(kit);
    showInSight(layer, crates.map(({ x, y, height, yaw, size }) => [[x, height, -y, yaw], [size, 0, 0, 0]]), radius, kit);
  };
};
