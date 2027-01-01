import { Color, DataArrayTexture, DoubleSide, GLSL3, RawShaderMaterial } from 'three';
import roadDecalGlsl from '../shaders/road-decal.glsl';
import { litePeopleFragment, makeLiteDecalFragment, makeLiteFoliageFragment } from '../shaders/lite.ts';
import basicDecalFragment from '../shaders/lite/basic-decal.frag.glsl';
import liteAtlasFragment from '../shaders/lite/lite-atlas.frag.glsl';
import liteAtlasTranslucentFragment from '../shaders/lite/lite-atlas-translucent.frag.glsl';
import liteCorniceFragment from '../shaders/lite/lite-cornice.frag.glsl';
import liteGenericFragment from '../shaders/lite/lite-generic.frag.glsl';
import liteInstancedFragment from '../shaders/lite/lite-instanced.frag.glsl';
import liteVehicleFragment from '../shaders/lite/lite-vehicle.frag.glsl';
import liteWaterFragment from '../shaders/lite/lite-water.frag.glsl';
import { waterFragment } from '../water/shaders.ts';
import commonLibGlsl from '../shaders/common/common-lib.glsl';
import commonUniformsGlsl from '../shaders/common/common-uniforms.glsl';
import wallFragment from '../shaders/wall.frag.glsl';
import wallVertex from '../shaders/wall.vert.glsl';
import genericFragment from '../shaders/surface/generic.frag.glsl';
import genericVertex from '../shaders/surface/generic.vert.glsl';
import instancedFragment from '../shaders/surface/instanced.frag.glsl';
import { createGpuMaterialBaker } from '../../../gpu/material-baker.ts';
import { gpuEngine } from '../../../gpu/engine.ts';
import { createMaterialBaker } from './material-bake.ts';
import { gs } from '../ui/graphics-settings.ts';
import { rewriteShaderIntegerInputs } from './d3d-attributes.ts';
import { farDetailVertex, farFacadeVertex } from '../shaders/far-lite.ts';
import { renameMainChunk } from './inline-grade.ts';
import inlineGradeChunk from './shaders/inline-grade.glsl';
import { removeClipDiscard } from './reflection.ts';
import personFragment from '../people/shaders/person.frag.glsl';
import crowdFragment from '../people/crowd/create-crowd/shaders/crowd.frag.glsl';
import crowdVertex from '../people/crowd/create-crowd/shaders/crowd.vert.glsl';
import { carFragment } from '../traffic/car-rendering.ts';
import treeFragment from '../props/shaders/tree.frag.glsl';
import { sharedUniforms } from './shared-uniforms.ts';
import { gl, inlineGrade, isAppleDesktop, isMobile, isSoftwareRendering, mustCompileInSequence, renderer } from './webgl-renderer.ts';
import { compileScheduler, gpuFences, lastPlayerMoveAt, requestShader, shaderTickets } from './shader-queue.ts';
import { isVeilUp } from '../boot/enter-city.ts';
import { frameStats, qualityLevel, requestedQuality } from '../boot/quality-level.ts';
import { shadowMapsState, simpleShadowDefine, useSimpleShadows } from './shadow-maps.ts';
import { isWeakAndLow } from '../tiles/tile-streaming.ts';
import type { BatchState } from './draw-batching/batch-state.ts';
import type { BufferGeometry, ShaderMaterialParameters } from 'three';
import type { MaterialBaker } from './material-bake.ts';
import type { MaterialProps, TextureProps, UniformMap } from './three-internals.ts';
import type { ShaderArgs, ShaderTicket } from './shader-queue.ts';

const integerInputVertexShaders = new Set([genericVertex, wallVertex, farDetailVertex, farFacadeVertex, crowdVertex]);

/** Материал движка: заявка на его шейдер лежит прямо на нём. */
export interface EngineMaterial extends RawShaderMaterial {
  userData: {
    ok: ShaderTicket;
    /** вершинный и фрагментный шейдер номерами и #define */
    shaderKey: string;
    cacheKey?: string;
    /** сколько сеток держат этот материал */
    referenceCount?: number;
    /** этот же материал списком: three рисует группы геометрии только так */
    materialList?: EngineMaterial[];
  };
  ok_: ShaderTicket;
  /** шейдер, из которого собран материал с простыми тенями */
  s1: ShaderArgs | null;
  fp_?: MaterialProps | null;
  /** 1: фары, их рисуют только собранным шейдером */
  fxc?: number;
}

/** Материал, который соберут при первом показе. */
export type LazyMaterial = EngineMaterial | ((() => EngineMaterial) & { isMaterial?: undefined });

export type CreateMaterial = typeof createMaterial;

/** Настройки материала three и наши: #define перед шейдером, тень, порядок, отражение в воде. */
export interface MaterialOptions extends Omit<ShaderMaterialParameters, 'defines'> {
  defines?: string;
  noShadow?: boolean;
  renderOrder?: number;
  refl?: boolean;
}

const shaderTextCache = new Map<string, string[]>();

/** собирает полный текст вершинного и фрагментного шейдера */
const composeShaderText = (vertex: string, fragment: string, defines: string) => {
  const key = shaderIdOf(vertex) + '|' + shaderIdOf(fragment) + '|' + (useSimpleShadows() ? 1 : 0) + (inlineGrade ? 1 : 0) + '|' + defines;
  let sources = shaderTextCache.get(key);
  if (!sources) {
    shaderTextCache.set(
      key,
      (sources = [
        (inlineGrade
          ? `#define PHV
`
          : '') +
          defines +
          commonUniformsGlsl +
          (integerInputVertexShaders.has(vertex) ? rewriteShaderIntegerInputs(vertex) : vertex),
        (inlineGrade
          ? `#define PHL
`
          : '') +
          (useSimpleShadows() ? simpleShadowDefine : '') +
          defines +
          commonUniformsGlsl +
          commonLibGlsl +
          (inlineGrade && !defines.includes('DEPTH')
            ? renameMainChunk + removeClipDiscard(fragment) + inlineGradeChunk
            : inlineGrade || isAppleDesktop
              ? removeClipDiscard(fragment)
              : fragment),
      ]),
    );
  }
  return sources;
};

const defineOverrides = new Map<string, string>();

/** материал из пары шейдеров с общими униформами */
export const createMaterial = (vertex: string, fragment: string, uniforms: UniformMap = {}, options: MaterialOptions = {}) => {
  const { defines: requestedDefines = '', noShadow, renderOrder, refl: inReflection, ...materialOptions } = options;
  const defines = defineOverrides.get(shaderIdOf(vertex) + '|' + shaderIdOf(fragment) + '|' + requestedDefines) || requestedDefines;
  const sources = composeShaderText(vertex, fragment, defines);
  const material = new RawShaderMaterial({
    glslVersion: GLSL3,
    vertexShader: sources[0],
    fragmentShader: sources[1],
    uniforms: {
      ...sharedUniforms,
      ...uniforms,
    },
    side: DoubleSide,
    forceSinglePass: true,
    ...materialOptions,
  }) as EngineMaterial;
  if (inlineGrade) {
    inlineGrade.registerMaterial(material, material.uniforms);
  }
  material.ok_ = material.userData.ok = requestShader(vertex, fragment, defines);
  material.userData.shaderKey = shaderIdOf(vertex) + '|' + shaderIdOf(fragment) + '|' + requestedDefines;
  material.s1 = useSimpleShadows() ? ((shadowMapsState.hasSimpleShadowMaterials = 1), [vertex, fragment, defines]) : null;
  return material;
};

/** меняет define у материалов, когда новый шейдер готов */
export const swapShaderDefines = (vertex: string, fragment: string, fromDefines: string, toDefines: string, hintPriority: number) => {
  const materialKey = shaderIdOf(vertex) + '|' + shaderIdOf(fragment) + '|' + fromDefines;
  const ticket = requestShader(vertex, fragment, toDefines);
  const applySwap = () => {
    defineOverrides.set(materialKey, toDefines);
    const preparedMaterial = createMaterial(
      vertex,
      fragment,
      {},
      {
        defines: toDefines,
      },
    );
    for (const material of sharedMaterials.values()) {
      if (material.userData.shaderKey === materialKey) {
        material.vertexShader = preparedMaterial.vertexShader;
        material.fragmentShader = preparedMaterial.fragmentShader;
        material.s1 = preparedMaterial.s1;
        material.needsUpdate = true;
      }
    }
  };
  ticket.hintPriority = hintPriority;
  if (ticket.r) {
    applySwap();
  } else {
    ticket.onReady = applySwap;
  }
};

let bakedMaterialLevel: number;

export let materialBaker: MaterialBaker;

const savedClearColor = new Color();

const startMaterialBake = () => {
  sharedUniforms.uMq.value = gs.mat;
  materialBaker.start(
    isSoftwareRendering || matchMedia('(pointer:coarse)').matches ? 256 : gs.mat > 1 && requestedQuality > 2 ? 1024 : gs.mat ? 512 : 256,
    [4, 8, 16][gs.mat],
  );
};

export let bakeQuietUntil = 0;

/** печёт один слой за вызов */
export const stepMaterialBake = () => {
  const level = gs.mat + (gs.mat > 1 && requestedQuality > 2 ? 0.5 : 0);
  if (bakedMaterialLevel !== level) {
    bakedMaterialLevel = level;
    startMaterialBake();
  }
  const layersLeft = materialBaker.left;
  if (layersLeft && materialBaker.step()) {
    if (mustCompileInSequence && !isVeilUp && materialBaker.left < layersLeft) {
      bakeQuietUntil = performance.now() + (performance.now() - lastPlayerMoveAt < 1500 ? 6000 : 900);
    }
    if (compileScheduler && !isVeilUp && materialBaker.left < layersLeft) {
      compileScheduler.pause();
    }
    if (frameStats) {
      frameStats.note('mat');
    }
    renderer.getClearColor(savedClearColor);
    const clearAlpha = renderer.getClearAlpha();
    renderer.resetState();
    renderer.setClearColor(savedClearColor, clearAlpha);
  }
};

export const sharedMaterials = new Map<string, EngineMaterial>();

const shaderIds = new Map<string, number>();

export const shaderIdOf = (shaderSource: string) => {
  let id = shaderIds.get(shaderSource);
  if (!id) {
    shaderIds.set(shaderSource, (id = shaderIds.size + 1));
  }
  return id;
};

const uniformIds = new WeakMap<object, number>();

let lastUniformId = 0;

const uniformIdOf = (uniform: object) => {
  let id = uniformIds.get(uniform);
  if (!id) {
    uniformIds.set(uniform, (id = ++lastUniformId));
  }
  return id;
};

/** берёт общий материал, считая пользователей */
export const acquireMaterial = (vertex: string, fragment: string, uniforms: UniformMap, options: MaterialOptions) => {
  const ownUniforms: UniformMap = {};
  let key =
    shaderIdOf(vertex) +
    '|' +
    shaderIdOf(fragment) +
    '|' +
    options.defines +
    '|' +
    (options.transparent ? 1 : 0) +
    (options.depthWrite === false ? 1 : 0) +
    (options.depthFunc ?? '');
  for (const uniformName in uniforms) {
    if (uniformName != 'uO') {
      ownUniforms[uniformName] = uniforms[uniformName];
      key += '|' + uniformName + uniformIdOf(uniforms[uniformName]);
    }
  }
  let material = sharedMaterials.get(key);
  if (!material) {
    sharedMaterials.set(key, (material = createMaterial(vertex, fragment, ownUniforms, options)));
    material.userData.cacheKey = key;
    material.userData.referenceCount = 0;
  }
  material.userData.referenceCount!++;
  return material;
};

export const releaseMaterial = (material: EngineMaterial | null | undefined) => {
  if (material && --material.userData.referenceCount! < 1) {
    sharedMaterials.delete(material.userData.cacheKey!);
    material.dispose();
  }
};

export const LITE_DEFINE = `#define LITE
`;

export const WET_GROUND_DEFINE =
  LITE_DEFINE +
  `#define WETR
`;

let hasLiteShaders: boolean;

export let liteFragments: Map<string, string> | false;

export let liteDecalShader: string;

export function startMaterials() {
  {
    const placeholder = new DataArrayTexture(
      new Uint8Array(68).map((unused, i) => ((i % 4 == 2 && i >> 2 != 13) || i == 67 ? 255 : 128)),
      1,
      1,
      17,
    );
    placeholder.needsUpdate = true;
    sharedUniforms.uMt.value = placeholder;
  }
  materialBaker = gpuEngine()
    ? createGpuMaterialBaker(renderer, (bakedTexture) => {
        sharedUniforms.uMt.value = bakedTexture;
      })
    : createMaterialBaker(gl, {
    gpuFences,
    isReducedSet: () => isMobile && !qualityLevel,
    done: (bakedTexture) => {
      const textureArray = new DataArrayTexture(null, 1, 1, 17);
      (renderer.properties.get(textureArray) as TextureProps).__webglTexture = bakedTexture;
      sharedUniforms.uMt.value = textureArray;
    },
  });
  hasLiteShaders = mustCompileInSequence || isMobile;
  liteFragments =
    hasLiteShaders &&
    new Map([
      [genericFragment, liteGenericFragment],
      [instancedFragment, liteInstancedFragment],
      [crowdFragment, litePeopleFragment],
      [carFragment, liteVehicleFragment],
      [treeFragment, makeLiteFoliageFragment(treeFragment)],
      [personFragment, liteAtlasFragment],
      [waterFragment, liteWaterFragment],
    ]);
  liteDecalShader = mustCompileInSequence ? makeLiteDecalFragment(genericFragment, roadDecalGlsl) : basicDecalFragment;
}

export const keepLiteDefine = (defines: string) => (/#define (LM|DECAL|CORN|AIR)\n/.exec(defines) || [''])[0];

export const liteFragmentFor = (fragment: string, defines: string) =>
  !liteFragments || /DEPTH|WETR|BAKE/.test(defines) || (!mustCompileInSequence && /CORN|LM|AIR/.test(defines))
    ? 0
    : defines.includes('AIR')
      ? fragment === personFragment
        ? liteAtlasTranslucentFragment
        : 0
      : defines.includes('DECAL')
        ? fragment === genericFragment
          ? liteDecalShader
          : 0
        : fragment === wallFragment
          ? defines.includes('CORN')
            ? liteCorniceFragment
            : 0
          : liteFragments.get(fragment);

const fullOnlySurfaceIds = new Set([20, 21, 22, 27, 36, 38, 40, 41, 42, 43]);

export const needsFullShader = (geometry: BufferGeometry) => {
  const positions = geometry.attributes.aP && geometry.attributes.aP.array;
  if (positions) {
    for (let i = 3; i < positions.length; i += 4) {
      if (fullOnlySurfaceIds.has(((positions[i] + 0.5) | 0) & 63)) {
        return true;
      }
    }
  }
  return !positions;
};

let carShaderReady = false;

export const isCarShaderReady = () =>
  (carShaderReady ||= [...shaderTickets.values()].some(
    (ticket) => ticket.r && (ticket.a[1] === carFragment || ticket.a[1] === liteVehicleFragment) && !ticket.a[2].includes('DEPTH'),
  ));

export const activeMaterialOf = (drawState: BatchState): EngineMaterial => {
  if (!drawState.weakMaterial || !isWeakAndLow()) {
    return drawState.mainMaterial;
  }
  if (!drawState.weakMaterial.isMaterial) {
    drawState.weakMaterial = (drawState.weakMaterial as () => EngineMaterial)();
  }
  return drawState.weakMaterial as EngineMaterial;
};
