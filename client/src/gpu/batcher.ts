import type { BatchStats, EngineMesh } from '../engine/page/render/draw-batching.ts';

/** Пачки нужны WebGL, чтобы реже обращаться к видеокарте. Здесь весь проход и так уходит одним списком. */
export const createPlainBatcher = () => ({
  batchStats: { off: 0, heads: 0, runs: 0, unit: { misses: 0, units: [] } } as unknown as BatchStats,
  pack: (heads: EngineMesh[], meshes: EngineMesh[]) => {
    for (const mesh of meshes) heads.push(mesh);
  },
});
