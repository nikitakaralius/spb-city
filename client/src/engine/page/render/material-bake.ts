import plasterMaterial from './shaders/materials/plaster.wgsl';
import peelingPlasterMaterial from './shaders/materials/peeling-plaster.wgsl';
import graniteMaterial from './shaders/materials/granite.wgsl';
import asphaltMaterial from './shaders/materials/asphalt.wgsl';
import cobblestoneMaterial from './shaders/materials/cobblestone.wgsl';
import pavingSlabsMaterial from './shaders/materials/paving-slabs.wgsl';
import brickMaterial from './shaders/materials/brick.wgsl';
import metalRoofMaterial from './shaders/materials/metal-roof.wgsl';
import concreteMaterial from './shaders/materials/concrete.wgsl';
import dirtStreaksMaterial from './shaders/materials/dirt-streaks.wgsl';
import grassMaterial from './shaders/materials/grass.wgsl';
import soilMaterial from './shaders/materials/soil.wgsl';
import ripplesMaterial from './shaders/materials/ripples.wgsl';
import noiseMaterial from './shaders/materials/noise.wgsl';
import barkMaterial from './shaders/materials/bark.wgsl';
import marbleMaterial from './shaders/materials/marble.wgsl';
import cracksMaterial from './shaders/materials/cracks.wgsl';
import bakeTriangleVertex from './shaders/bake-triangle.vert.wgsl';
import materialBakeHeader from './shaders/material-bake-header.wgsl';
import plainPackMain from './shaders/plain-pack-main.wgsl';
import heightPackMain from './shaders/height-pack-main.wgsl';
import normalOcclusionFragment from './shaders/normal-occlusion.frag.wgsl';
/** рецепты текстур: размер, глубина, функция слоя */
/** Рецепт слоя: метров в плитке, глубина рельефа, сила затенения, сила уклона, код шейдера. */
type MaterialRecipe = [tileMeters: number, heightDepth: number, occlusionStrength: number, slopeScale: number, source: string];

const materialRecipes: MaterialRecipe[] = [
  [
    3,
    0.012,
    240,
    1,
    plasterMaterial,
  ],
  [
    4,
    0.05,
    75,
    1,
    peelingPlasterMaterial,
  ],
  [
    1.5,
    0.012,
    300,
    1,
    graniteMaterial,
  ],
  [
    2,
    0.02,
    150,
    1,
    asphaltMaterial,
  ],
  [
    2.4,
    0.06,
    26,
    1,
    cobblestoneMaterial,
  ],
  [
    3,
    0.02,
    90,
    1,
    pavingSlabsMaterial,
  ],
  [
    3,
    0.035,
    75,
    1,
    brickMaterial,
  ],
  [
    2.4,
    0.06,
    22,
    1,
    metalRoofMaterial,
  ],
  [
    3,
    0.012,
    200,
    1,
    concreteMaterial,
  ],
  [
    4,
    1,
    0,
    0,
    dirtStreaksMaterial,
  ],
  [
    2,
    0.09,
    20,
    0.55,
    grassMaterial,
  ],
  [
    2,
    0.05,
    20,
    1,
    soilMaterial,
  ],
  [
    4,
    0.3,
    0,
    1,
    ripplesMaterial,
  ],
  [
    16,
    1,
    0,
    0,
    noiseMaterial,
  ],
  [
    1,
    0.09,
    22,
    1,
    barkMaterial,
  ],
  [
    2,
    0.004,
    0,
    1,
    marbleMaterial,
  ],
  [
    8,
    0.02,
    0,
    1,
    cracksMaterial,
  ],
];

/** Сворачивает одинаковые вызовы шума в циклы: видеокарте так собирать шейдер гораздо быстрее. */
const optimizeMaterialRecipe = (source: string) => {
  const noiseCalls: string[] = [];
  const crackCalls: [cells: string, width: string, seed: string, noise: number, widthNoise: number][] = [];
  const pitCalls: string[][] = [];
  const entryMarker = 'fn L(u: vec2f) -> vec4f {\n';
  const addNoiseCall = (cellsX: string | number, cellsY: string | number, octaves: string | number, seed: string | number) => {
    const call = `vec4i(${cellsX}, ${cellsY}, ${octaves}, ${seed})`;
    const found = noiseCalls.indexOf(call);
    return found < 0 ? noiseCalls.push(call) - 1 : found;
  };
  const addCrackCall = (cells: string, width: string, seed: string) => {
    const addDistortion = (shift: number) => addNoiseCall(Number(cells) * 2, Number(cells) * 2, 4, Number(seed) + shift);
    return crackCalls.push([cells, width, seed, addDistortion(5), addDistortion(9)]) - 1;
  };
  const bodyStart = source.indexOf(entryMarker) + entryMarker.length;
  if (bodyStart < entryMarker.length) return source;
  const body = source
    .slice(bodyStart)
    .replace(/\bcr\(u, vec2i\((\d+)\), ([\d.]+), (\d+)\)/g, (_, cells: string, width: string, seed: string) => `cracks[${addCrackCall(cells, width, seed)}]`)
    .replace(/\bpt\(u, (\d+), (\d+), ([\d.]+)\)/g, (_, ...pit: string[]) => `pits[${pitCalls.push(pit.slice(0, 3)) - 1}]`)
    .replace(
      /\bfb\(u, vec2i\((\d+)(?:, (\d+))?\), (\d+), (\d+)\)/g,
      (_, cellsX: string, cellsY: string | undefined, octaves: string, seed: string) => `noises[${addNoiseCall(cellsX, cellsY ?? cellsX, octaves, seed)}]`,
    );
  const constants = (name: string, type: string, values: string[]) => `  const ${name} = array<${type}, ${values.length}>(${values.join(', ')});\n`;
  const loop = (name: string, calls: unknown[], value: string) =>
    `  var ${name}: array<f32, ${calls.length}>;\n  for (var i = 0; i < ${calls.length} + uI; i++) {\n    ${name}[i] = ${value};\n  }\n`;
  let prelude = '';
  if (noiseCalls.length) {
    prelude += constants('NOISES', 'vec4i', noiseCalls) + loop('noises', noiseCalls, 'fb(u, NOISES[i].xy, NOISES[i].z, NOISES[i].w)');
  }
  if (crackCalls.length) {
    const settings = crackCalls.map(([cells, , seed, noise, widthNoise]) => `vec4i(${cells}, ${seed}, ${noise}, ${widthNoise})`);
    prelude +=
      constants('CRACKS', 'vec4i', settings) +
      constants('CRACK_WIDTHS', 'f32', crackCalls.map(([, width]) => width)) +
      loop('cracks', crackCalls, 'cf(u, CRACKS[i].xx, CRACK_WIDTHS[i], CRACKS[i].y, noises[CRACKS[i].z], noises[CRACKS[i].w])');
  }
  if (pitCalls.length) {
    prelude +=
      constants('PITS', 'vec2i', pitCalls.map(([cells, seed]) => `vec2i(${cells}, ${seed})`)) +
      constants('PIT_SIZES', 'f32', pitCalls.map(([, , size]) => size)) +
      loop('pits', pitCalls, 'pt(u, PITS[i].x, PITS[i].y, PIT_SIZES[i])');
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
