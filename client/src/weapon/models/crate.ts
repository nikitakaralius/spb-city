import { createMesh } from './mesh.ts';

const OLIVE = [0.1, 0.13, 0.045];
const LID = [0.13, 0.165, 0.06];
const YELLOW = [0.85, 0.52, 0.04];
const POLYMER = [0.035, 0.036, 0.04];
const ANODIZED = [0.8, 0.13, 0.02];
const BRASS = [0.72, 0.42, 0.1];
const LID_TOP = 0.36;
const LENGTH = 0.85;
const VERTEX = 9;

export const buildCrate = () => {
  const { bar, data } = createMesh();
  bar({ at: [0, 0.14, 0], size: [0.36, 0.28, 0.62], bevel: 0.06, color: OLIVE });
  bar({ at: [0, 0.3, 0], size: [0.4, 0.07, 0.66], bevel: 0.2, color: LID });
  for (const z of [-0.2, 0.2]) bar({ at: [0, 0.17, z], size: [0.41, 0.345, 0.035], bevel: 0.05, color: YELLOW });
  for (const z of [-0.33, 0.33]) bar({ at: [0, 0.2, z], size: [0.18, 0.03, 0.03], bevel: 0.3, color: POLYMER });
  for (let i = 0; i < 3; i++) for (const side of [-1, 1]) {
    bar({ at: [side * 0.184, 0.13, (i - 1) * 0.075], size: [0.006, 0.13, 0.035], color: BRASS });
    bar({ at: [side * 0.184, 0.21, (i - 1) * 0.075], size: [0.006, 0.035, 0.02], color: ANODIZED });
  }
  return data;
};

/** Края модели по каждой оси. */
const edgesOf = (mesh: number[]) => {
  const low = [Infinity, Infinity, Infinity];
  const high = [-Infinity, -Infinity, -Infinity];
  for (let i = 0; i < mesh.length; i += VERTEX) for (let axis = 0; axis < 3; axis++) {
    low[axis] = Math.min(low[axis], mesh[i + axis]);
    high[axis] = Math.max(high[axis], mesh[i + axis]);
  }
  return [low, high];
};

/** Кладёт оружие боком на крышку, все виды примерно одной длины, чтобы их было видно издалека. */
export const layOnCrate = (mesh: number[]) => {
  const [low, high] = edgesOf(mesh);
  const scale = Math.min(2, LENGTH / (high[2] - low[2]));
  const middleY = (low[1] + high[1]) / 2;
  const middleZ = (low[2] + high[2]) / 2;
  const laid = mesh.slice();
  for (let i = 0; i < mesh.length; i += VERTEX) {
    laid[i] = (middleY - mesh[i + 1]) * scale;
    laid[i + 1] = LID_TOP + (mesh[i] - low[0]) * scale;
    laid[i + 2] = (mesh[i + 2] - middleZ) * scale;
    laid[i + 3] = -mesh[i + 4];
    laid[i + 4] = mesh[i + 3];
  }
  return laid;
};
