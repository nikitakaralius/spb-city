import plasterMaterialGlsl from './shaders/materials/plaster.glsl';
import peelingPlasterMaterialGlsl from './shaders/materials/peeling-plaster.glsl';
import graniteMaterialGlsl from './shaders/materials/granite.glsl';
import asphaltMaterialGlsl from './shaders/materials/asphalt.glsl';
import cobblestoneMaterialGlsl from './shaders/materials/cobblestone.glsl';
import pavingSlabsMaterialGlsl from './shaders/materials/paving-slabs.glsl';
import brickMaterialGlsl from './shaders/materials/brick.glsl';
import metalRoofMaterialGlsl from './shaders/materials/metal-roof.glsl';
import concreteMaterialGlsl from './shaders/materials/concrete.glsl';
import dirtStreaksMaterialGlsl from './shaders/materials/dirt-streaks.glsl';
import grassMaterialGlsl from './shaders/materials/grass.glsl';
import soilMaterialGlsl from './shaders/materials/soil.glsl';
import ripplesMaterialGlsl from './shaders/materials/ripples.glsl';
import noiseMaterialGlsl from './shaders/materials/noise.glsl';
import barkMaterialGlsl from './shaders/materials/bark.glsl';
import marbleMaterialGlsl from './shaders/materials/marble.glsl';
import cracksMaterialGlsl from './shaders/materials/cracks.glsl';
import bakeTriangleVertex from './shaders/bake-triangle.vert.glsl';
import materialBakeHeader from './shaders/material-bake-header.glsl';
import plainPackMain from './shaders/plain-pack-main.glsl';
import heightPackMain from './shaders/height-pack-main.glsl';
import normalOcclusionFragment from './shaders/normal-occlusion.frag.glsl';
/** рецепты текстур: размер, глубина, функция слоя */
/** Рецепт слоя: метров в плитке, глубина рельефа, сила затенения, сила уклона, код шейдера. */
type MaterialRecipe = [tileMeters: number, heightDepth: number, occlusionStrength: number, slopeScale: number, source: string];

const materialRecipes: MaterialRecipe[] = [
  [
    3,
    0.012,
    240,
    1,
    plasterMaterialGlsl,
  ],
  [
    4,
    0.05,
    75,
    1,
    peelingPlasterMaterialGlsl,
  ],
  [
    1.5,
    0.012,
    300,
    1,
    graniteMaterialGlsl,
  ],
  [
    2,
    0.02,
    150,
    1,
    asphaltMaterialGlsl,
  ],
  [
    2.4,
    0.06,
    26,
    1,
    cobblestoneMaterialGlsl,
  ],
  [
    3,
    0.02,
    90,
    1,
    pavingSlabsMaterialGlsl,
  ],
  [
    3,
    0.035,
    75,
    1,
    brickMaterialGlsl,
  ],
  [
    2.4,
    0.06,
    22,
    1,
    metalRoofMaterialGlsl,
  ],
  [
    3,
    0.012,
    200,
    1,
    concreteMaterialGlsl,
  ],
  [
    4,
    1,
    0,
    0,
    dirtStreaksMaterialGlsl,
  ],
  [
    2,
    0.09,
    20,
    0.55,
    grassMaterialGlsl,
  ],
  [
    2,
    0.05,
    20,
    1,
    soilMaterialGlsl,
  ],
  [
    4,
    0.3,
    0,
    1,
    ripplesMaterialGlsl,
  ],
  [
    16,
    1,
    0,
    0,
    noiseMaterialGlsl,
  ],
  [
    1,
    0.09,
    22,
    1,
    barkMaterialGlsl,
  ],
  [
    2,
    0.004,
    0,
    1,
    marbleMaterialGlsl,
  ],
  [
    8,
    0.02,
    0,
    1,
    cracksMaterialGlsl,
  ],
];

/** сворачивает вызовы шума в циклы ради быстрой компиляции */
const optimizeMaterialRecipe = (source: string) => {
  const noiseCalls: string[] = [];
  const crackCalls: [cells: string, width: string, seed: string, noise: number, widthNoise: number][] = [];
  const pitCalls: string[][] = [];
  const entryMarker = 'vec4 L(vec2 u){';
  const addNoiseCall = (cellsX: string | number, cellsY: string | number, octaves: string | number, seed: string | number) => {
    const call = `ivec4(${cellsX},${cellsY},${octaves},${seed})`;
    const found = noiseCalls.indexOf(call);
    return found < 0 ? noiseCalls.push(call) - 1 : found;
  };
  let bodyStart = source.indexOf(entryMarker);
  if (bodyStart < 0) {
    return source;
  }
  bodyStart += entryMarker.length;
  const body = source
    .slice(bodyStart)
    .replace(
      /\bcr\(u,ivec2\((\d+)\),(\.\d+),(\d+)\)/g,
      (match: string, cells: string, width: string, seed: string) =>
        `C_[${crackCalls.push([cells, width, seed, addNoiseCall((cells as unknown as number) * 2, (cells as unknown as number) * 2, 4, +seed + 5), addNoiseCall((cells as unknown as number) * 2, (cells as unknown as number) * 2, 4, +seed + 9)]) - 1}]`,
    )
    .replace(/\bpt\(u,(\d+),(\d+),(\.\d+)\)/g, (match: string, cells: string, seed: string, threshold: string) => `P_[${pitCalls.push([cells, seed, threshold]) - 1}]`)
    .replace(
      /\bfb\(u,ivec2\((\d+)(?:,(\d+))?\),(\d+),(\d+)\)/g,
      (match: string, cellsX: string, cellsY: string | undefined, octaves: string, seed: string) => `F_[${addNoiseCall(cellsX, cellsY || cellsX, octaves, seed)}]`,
    );
  const makeLoop = (calls: unknown[], statement: string) => `for(int i=0;i<${calls.length}+uI;i++){${statement}}`;
  const makeConstArray = (type: string, arrayName: string, values: string[]) =>
    `const ${type} ${arrayName}[${values.length}]=${type}[${values.length}](${values.join()});`;
  let prelude = '';
  if (noiseCalls.length) {
    prelude +=
      makeConstArray('ivec4', 'TF', noiseCalls) +
      `float F_[${noiseCalls.length}];` +
      makeLoop(noiseCalls, 'ivec4 t=TF[i];F_[i]=fb(u,t.xy,t.z,t.w);');
  }
  if (crackCalls.length) {
    prelude +=
      makeConstArray(
        'ivec4',
        'TC',
        crackCalls.map((crack) => `ivec4(${crack[0]},${crack[2]},${crack[3]},${crack[4]})`),
      ) +
      makeConstArray(
        'float',
        'TW',
        crackCalls.map((crack) => crack[1]),
      ) +
      `float C_[${crackCalls.length}];` +
      makeLoop(crackCalls, 'ivec4 t=TC[i];C_[i]=cf(u,t.xx,TW[i],t.y,F_[t.z],F_[t.w]);');
  }
  if (pitCalls.length) {
    prelude +=
      makeConstArray(
        'ivec2',
        'TP',
        pitCalls.map((pit) => `ivec2(${pit[0]},${pit[1]})`),
      ) +
      makeConstArray(
        'float',
        'TH',
        pitCalls.map((pit) => pit[2]),
      ) +
      `float P_[${pitCalls.length}];` +
      makeLoop(pitCalls, 'P_[i]=pt(u,TP[i].x,TP[i].y,TH[i]);');
  }
  return source.slice(0, bodyStart) + prelude + body;
};

export const layerCount = materialRecipes.length;

export const layerNumbers = (layer: number) => {
  const [tile, depth, occlusion, slope] = materialRecipes[layer];
  return { tile, depth, occlusion, slope };
};

const layerShader = (layer: number) =>
  materialBakeHeader + optimizeMaterialRecipe(materialRecipes[layer][4]) + (layer == 13 ? plainPackMain : heightPackMain);

export const bakeShaders = { vertex: bakeTriangleVertex, slopes: normalOcclusionFragment, layer: layerShader };
