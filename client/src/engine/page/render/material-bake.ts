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

/** по слою за шаг печёт массив текстур материалов */
interface MaterialBakerParts {
  gpuFences: GpuFences | false;
  size?: number;
  anisotropy?: number;
  done: (texture: WebGLTexture) => void;
  /** печь ли только самые нужные слои */
  isReducedSet: () => boolean;
}

export type MaterialBaker = ReturnType<typeof createMaterialBaker>;

export function createMaterialBaker(gl: WebGL2RenderingContext, { gpuFences: fences, size, anisotropy = 8, done: onReady, isReducedSet }: MaterialBakerParts) {
  const parallelCompile = gl.getExtension('KHR_parallel_shader_compile');
  const anisotropyExt = gl.getExtension('EXT_texture_filter_anisotropic');
  const compileShader = (type: number, source: string) => {
    const shader = gl.createShader(type)!;
    gl.shaderSource(shader, source);
    gl.compileShader(shader);
    return shader;
  };
  const vertexShader = compileShader(gl.VERTEX_SHADER, bakeTriangleVertex);
  const linkProgram = (fragmentSource: string) => {
    const program = gl.createProgram()!;
    const fragmentShader = compileShader(gl.FRAGMENT_SHADER, fragmentSource);
    gl.attachShader(program, vertexShader);
    gl.attachShader(program, fragmentShader);
    gl.linkProgram(program);
    gl.deleteShader(fragmentShader);
    return program;
  };
  const fullLayerOrder = [13, 3, 0, 4, 5, 2, 1, 6, 9, 8, 10, 12, 16, 7, 11, 14, 15];
  let readyTexture: WebGLTexture | null = null;
  let heightTexture: WebGLTexture | null;
  let layerFramebuffer: WebGLFramebuffer;
  let heightFramebuffer: WebGLFramebuffer;
  const layerPrograms: WebGLProgram[] = [];
  let normalProgram: WebGLProgram;
  let queue: number[] = [];
  let fence: GpuFence | null = null;
  let bakedCount = 0;
  let textureSize = 0;
  const setSampling = (target: number, filter: number) => {
    gl.texParameteri(target, gl.TEXTURE_WRAP_S, gl.REPEAT);
    gl.texParameteri(target, gl.TEXTURE_WRAP_T, gl.REPEAT);
    gl.texParameteri(target, gl.TEXTURE_MIN_FILTER, filter);
    gl.texParameteri(target, gl.TEXTURE_MAG_FILTER, filter == gl.NEAREST ? filter : gl.LINEAR);
  };
  const buildLayerProgram = (layer: number) =>
    (layerPrograms[layer] = linkProgram(layerShader(layer)));
  let isReduced = false;
  const start = (newSize: number, newAnisotropy: number) => {
    if (newSize == textureSize && !(isReduced && !isReducedSet())) {
      setAnisotropy(newAnisotropy);
      return;
    }
    textureSize = newSize;
    anisotropy = newAnisotropy;
    if (buildingTexture) {
      if (buildingTexture != readyTexture) {
        gl.deleteTexture(buildingTexture);
      }
      gl.deleteTexture(heightTexture);
      buildingTexture = null;
    }
    queue = (isReduced = isReducedSet && isReducedSet()) ? [13, 3, 0, 2, 5, 10, 11, 9, 7] : fullLayerOrder.slice();
    bakedCount = 0;
    if (!normalProgram) {
      buildLayerProgram(13);
      normalProgram = linkProgram(normalOcclusionFragment);
      layerFramebuffer = gl.createFramebuffer();
      heightFramebuffer = gl.createFramebuffer();
      if (fences) {
        fence = fences.mark();
      }
    }
  };
  const setAnisotropy = (level: number) => {
    anisotropy = level;
    if (!(!readyTexture || !anisotropyExt)) {
      gl.bindTexture(gl.TEXTURE_2D_ARRAY, readyTexture);
      gl.texParameterf(
        gl.TEXTURE_2D_ARRAY,
        anisotropyExt.TEXTURE_MAX_ANISOTROPY_EXT,
        Math.min(level, gl.getParameter(anisotropyExt.MAX_TEXTURE_MAX_ANISOTROPY_EXT)),
      );
    }
  };
  const makeMipmaps = () => {
    gl.bindTexture(gl.TEXTURE_2D_ARRAY, buildingTexture);
    gl.generateMipmap(gl.TEXTURE_2D_ARRAY);
  };
  let buildingTexture: WebGLTexture | null = null;
  const createTargets = () => {
    buildingTexture = gl.createTexture();
    gl.bindTexture(gl.TEXTURE_2D_ARRAY, buildingTexture);
    gl.texStorage3D(gl.TEXTURE_2D_ARRAY, Math.log2(textureSize) + 1, gl.RGBA8, textureSize, textureSize, materialRecipes.length);
    setSampling(gl.TEXTURE_2D_ARRAY, gl.LINEAR_MIPMAP_LINEAR);
    heightTexture = gl.createTexture();
    gl.bindTexture(gl.TEXTURE_2D, heightTexture);
    gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGBA8, textureSize, textureSize);
    setSampling(gl.TEXTURE_2D, gl.NEAREST);
    gl.bindFramebuffer(gl.FRAMEBUFFER, heightFramebuffer);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, heightTexture, 0);
    gl.bindFramebuffer(gl.FRAMEBUFFER, layerFramebuffer);
    for (let layer = 0; layer < materialRecipes.length; layer++) {
      gl.clearColor(0.5, 0.5, 1, layer == 16 ? 1 : 0.5);
      gl.framebufferTextureLayer(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, buildingTexture, 0, layer);
      gl.clear(gl.COLOR_BUFFER_BIT);
    }
  };
  const isLinked = (program: WebGLProgram) => !parallelCompile || gl.getProgramParameter(program, parallelCompile.COMPLETION_STATUS_KHR);
  return {
    start,
    step: () => {
      if (!queue.length || gl.isContextLost()) {
        return false;
      }
      if (fence) {
        if (!(fences as GpuFences).done(fence)) {
          return false;
        }
        fence = null;
      }
      for (let i = 0; i < Math.min(fences ? 1 : 2, queue.length); i++) {
        if (!layerPrograms[queue[i]] && (buildLayerProgram(queue[i]), fences)) {
          fence = fences.mark();
          return false;
        }
      }
      if (!isLinked(normalProgram)) {
        return false;
      }
      const queueIndex = queue.findIndex((layer) => layerPrograms[layer] && isLinked(layerPrograms[layer]));
      if (queueIndex < 0 || (!buildingTexture && !isLinked(layerPrograms[13]))) {
        return false;
      }
      const layer = buildingTexture ? queue[queueIndex] : 13;
      queue.splice(queue.indexOf(layer), 1);
      gl.bindVertexArray(null);
      for (const capability of [gl.DEPTH_TEST, gl.BLEND, gl.CULL_FACE, gl.SCISSOR_TEST, gl.STENCIL_TEST, gl.SAMPLE_ALPHA_TO_COVERAGE]) {
        gl.disable(capability);
      }
      gl.colorMask(true, true, true, true);
      gl.activeTexture(gl.TEXTURE0);
      if (!buildingTexture) {
        createTargets();
      }
      gl.viewport(0, 0, textureSize, textureSize);
      const [tileMeters, heightDepth, occlusionStrength, slopeScale] = materialRecipes[layer];
      const isNoiseLayer = layer == 13;
      const program = layerPrograms[layer];
      if (gl.getProgramParameter(program, gl.LINK_STATUS)) {
        gl.bindFramebuffer(gl.FRAMEBUFFER, isNoiseLayer ? layerFramebuffer : heightFramebuffer);
        if (isNoiseLayer) {
          gl.framebufferTextureLayer(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, buildingTexture, 0, layer);
        }
        gl.useProgram(program);
        gl.uniform2f(gl.getUniformLocation(program, 'uZ'), textureSize, heightDepth);
        gl.drawArrays(gl.TRIANGLES, 0, 3);
        if (!isNoiseLayer) {
          gl.bindFramebuffer(gl.FRAMEBUFFER, layerFramebuffer);
          gl.framebufferTextureLayer(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, buildingTexture, 0, layer);
          gl.useProgram(normalProgram);
          gl.uniform2f(gl.getUniformLocation(normalProgram, 'uZ'), textureSize, heightDepth);
          gl.uniform4f(gl.getUniformLocation(normalProgram, 'uK'), tileMeters, occlusionStrength, slopeScale, 0);
          gl.bindTexture(gl.TEXTURE_2D, heightTexture);
          gl.uniform1i(gl.getUniformLocation(normalProgram, 'tH'), 0);
          gl.drawArrays(gl.TRIANGLES, 0, 3);
        }
        bakedCount++;
        makeMipmaps();
        if ((!readyTexture || !queue.length) && readyTexture != buildingTexture) {
          if (readyTexture) {
            gl.deleteTexture(readyTexture);
          }
          readyTexture = buildingTexture;
          setAnisotropy(anisotropy);
          onReady(readyTexture!);
        }
        if (!queue.length) {
          gl.deleteTexture(heightTexture);
          heightTexture = buildingTexture = null;
        }
        return true;
      }
      console.error(
        'материал ' + layer,
        gl.getProgramInfoLog(program),
        ...gl.getAttachedShaders(program)!.map((shader) => gl.getShaderInfoLog(shader)),
      );
      return true;
    },
    get left() {
      return queue.length;
    },
    get texture() {
      return readyTexture;
    },
  };
}

/** отметки готовности GPU, с опросом через воркер */
/** Метка в очереди видеокарты: по ней видно, что всё до неё уже выполнено. */
export interface GpuFence {
  y: WebGLSync;
  id: number;
}

export type GpuFences = ReturnType<typeof createGpuFences>;

export function createGpuFences(gl: WebGL2RenderingContext) {
  let lastId = 0;
  let doneId = 0;
  let worker: Worker | null = null;
  const dropWorker = () => {
    worker = null;
    doneId = 0;
  };
  if (self.OffscreenCanvas) {
    try {
      const scriptUrl = URL.createObjectURL(
        new Blob(
          [
            "let g=null;try{g=new OffscreenCanvas(1,1).getContext('webgl2')}catch{}onmessage=e=>{let r=-1;if(g&&!g.isContextLost()){g.getError();r=e.data}postMessage(r)}",
          ],
          {
            type: 'text/javascript',
          },
        ),
      );
      worker = new Worker(scriptUrl);
      worker.onmessage = (message) => {
        if (message.data < 0) {
          worker?.terminate();
          dropWorker();
        } else {
          doneId = message.data;
        }
      };
      worker.onerror = dropWorker;
    } catch {
      worker = null;
    }
  }
  return {
    mark(): GpuFence {
      const mark = {
        y: gl.fenceSync(gl.SYNC_GPU_COMMANDS_COMPLETE, 0)!,
        id: ++lastId,
      };
      gl.flush();
      worker?.postMessage(lastId);
      return mark;
    },
    done(mark: GpuFence) {
      if (!(worker && doneId >= mark.id) && gl.getSyncParameter(mark.y, gl.SYNC_STATUS) != gl.SIGNALED) {
        return false;
      }
      gl.deleteSync(mark.y);
      return true;
    },
  };
}
