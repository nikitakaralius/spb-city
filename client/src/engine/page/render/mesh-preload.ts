import type { EngineMesh } from './draw-batching.ts';
import type { EngineMaterial } from './materials.ts';

/** сколько миллисекунд кадра можно тратить на предзагрузку */
const BUDGET = 2;

const waiting: EngineMesh[] = [];

export const preloadLater = (mesh: EngineMesh) => void waiting.push(mesh);

/**
 * Понемногу отправляет на видеокарту сетки, которых ещё не видно. Иначе при развороте или взлёте
 * они загружаются все в одном кадре.
 */
export const preloadMeshes = (
  upload: (geometry: EngineMesh['geometry'], material: EngineMaterial) => void,
  now = () => performance.now(),
) => {
  const deadline = now() + BUDGET;
  while (waiting.length) {
    const { geometry, userData } = waiting.shift()!;
    if (userData.dead) continue;
    upload(geometry, userData.mainMaterial);
    if (now() >= deadline) return;
  }
};
