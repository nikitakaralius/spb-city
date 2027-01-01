import { prepareInstances, showInstances } from '../world/instances.ts';
import type { DrawKit, Instance } from '../world/instances.ts';
import vertex from './burst.vert.wgsl';
import fragment from './burst.frag.wgsl';

const LIMIT = 96;
function make(kit: DrawKit) {
  const geo = new kit.Geometry();
  geo.setAttribute('position', new kit.Attribute(new Float32Array([-1, -1, 1, -1, 1, 1, -1, 1]), 2));
  geo.setIndex([0, 1, 2, 0, 2, 3]);
  prepareInstances(geo, LIMIT * 2, kit);
  return kit.add(geo, vertex, fragment, {}, '', { transparent: true, depthWrite: false, noShadow: true, refl: false, renderOrder: 6 });
}

// Общая сетка для всех очередей, в том числе на низком качестве без городских частиц.
export function burstLayer() {
  let mesh: ReturnType<typeof make> | undefined;
  const queue: { from: number[]; point: number[]; impact: boolean; time: number }[] = [];
  return {
    add(from: number[], point: number[], impact: boolean) {
      if (queue.length === LIMIT) queue.shift();
      queue.push({ from, point, impact, time: performance.now() });
    },
    draw(kit: DrawKit) {
      if (!queue.length && !mesh?.geometry.instanceCount) return;
      mesh ??= make(kit);
      const now = performance.now();
      const data: Instance[] = [];
      while (queue.length && now - queue[0].time > 1050) queue.shift();
      for (const { from, point, impact, time } of queue) {
        const age = (now - time) / 1000;
        if (impact)
          data.push([
            [...from, age],
            [...point, 0],
          ]);
        if (age < 0.14 && from !== point)
          data.push([
            [...from, age],
            [...point, 1],
          ]);
      }
      showInstances(mesh, data);
    },
  };
}
