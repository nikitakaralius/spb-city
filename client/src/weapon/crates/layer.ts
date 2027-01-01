import crateVertex from './shaders/crate.vert.wgsl';
import crateFragment from './shaders/crate.frag.wgsl';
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

const VERTEX = 9;

/** Раскладывает вершины по массивам видеокарты: место, нормаль, цвет. */
const split = (mesh: number[]) =>
  [0, 3, 6].map((from) => {
    const part = new Float32Array(mesh.length / 3);
    for (let i = from, to = 0; i < mesh.length; i += VERTEX) for (let axis = 0; axis < 3; axis++) part[to++] = mesh[i + axis];
    return part;
  });

/** Рисует одинаковые ящики одной сеткой: до limit штук сразу. Сетка собирается к первому ящику. */
export const createLayer = (createMesh: () => number[], limit: number) => {
  let layer: EngineMesh | null = null;
  let radius = 0;

  const build = (kit: DrawKit) => {
    const mesh = createMesh();
    const geometry = new kit.Geometry();
    for (let i = 0; i < mesh.length; i += VERTEX) radius = Math.max(radius, Math.hypot(mesh[i], mesh[i + 1], mesh[i + 2]));
    const [position, normal, color] = split(mesh);
    for (const [name, values] of Object.entries({ position, normal, color })) geometry.setAttribute(name, new kit.Attribute(values, 3));
    prepareInstances(geometry, limit, kit);
    return kit.add(geometry, crateVertex, crateFragment, {}, '', { side: 2, noShadow: true, refl: false });
  };

  const show = (kit: DrawKit, crates: Laid[]) => {
    if (!layer && !crates.length) return;
    layer ??= build(kit);
    showInSight(layer, crates.map(({ x, y, height, yaw, size }) => [[x, height, -y, yaw], [size, 0, 0, 0]]), radius, kit);
  };

  return {
    show,
    /** Собирает сетку заранее, пока игроку не до неё. false: она уже готова. */
    prepare(kit: DrawKit) {
      if (layer) return false;
      layer = build(kit);
      show(kit, []);
      return true;
    },
  };
};
