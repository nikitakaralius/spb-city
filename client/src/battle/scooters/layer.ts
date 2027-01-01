import scooterVertex from './shaders/scooter.vert.wgsl';
import scooterFragment from './shaders/scooter.frag.wgsl';
import { prepareInstances, showInstances } from '../../world/instances.ts';
import { createScooterMesh } from './model.ts';
import type { EngineMesh } from '../../engine/page/render/draw-batching.ts';
import type { DrawKit } from '../../world/instances.ts';

/** самокат на улице; tall и ahead вытягивают и сдвигают свой, чтобы руль было видно от первого лица */
export interface ShownScooter {
  number: number;
  x: number;
  y: number;
  height: number;
  yaw: number;
  lean?: number;
  tall?: number;
  ahead?: number;
}

const COLORS = 3;

/** Рисует все самокаты одной сеткой. */
export const createScooterLayer = (limit: number) => {
  let layer: EngineMesh | null = null;

  const build = (kit: DrawKit) => {
    const mesh = createScooterMesh();
    const geometry = new kit.Geometry();
    ['position', 'normal', 'color'].forEach((name, part) =>
      geometry.setAttribute(name, new kit.Attribute(Float32Array.from({ length: mesh.length / 3 }, (_, i) => mesh[Math.floor(i / 3) * 9 + part * 3 + (i % 3)]), 3)));
    prepareInstances(geometry, limit, kit);
    return kit.add(geometry, scooterVertex, scooterFragment, {}, '', { side: 2, noShadow: true, refl: false });
  };

  return (kit: DrawKit, scooters: ShownScooter[]) => {
    if (!layer && !scooters.length) return;
    layer ??= build(kit);
    showInstances(layer, scooters.slice(0, limit).map(({ number, x, y, height, yaw, lean = 0, tall = 1, ahead = 0 }) => [[x, height, -y, yaw], [lean, number % COLORS, tall, ahead]]));
  };
};
