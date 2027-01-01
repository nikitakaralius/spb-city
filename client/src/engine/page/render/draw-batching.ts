import type { BatchState } from './draw-batching/batch-state.ts';
import type { BufferGeometry, Mesh } from 'three';
import type { EngineMaterial } from './materials.ts';

export { BatchState } from './draw-batching/batch-state.ts';

/** Сетка, которую рисует движок. */
export interface EngineMesh extends Mesh<EngineGeometry, EngineMaterial | EngineMaterial[]> {
  userData: BatchState;
}

/** Геометрия three; у размноженной есть ещё число экземпляров. */
export interface EngineGeometry extends BufferGeometry {
  isInstancedBufferGeometry?: boolean;
  instanceCount?: number;
}
