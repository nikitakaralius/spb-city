import { Color, DataArrayTexture, DoubleSide, GLSL3, RawShaderMaterial } from 'three';
import { litePeopleFragment, makeLiteFoliageFragment } from '../shaders/lite.ts';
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
import genericFragment from '../shaders/surface/generic.frag.glsl';
import instancedFragment from '../shaders/surface/instanced.frag.glsl';
import { createMaterialBaker } from '../gpu/material-baker.ts';
import { gs } from '../ui/graphics-settings.ts';
import { removeClipDiscard } from './reflection.ts';
import personFragment from '../people/shaders/person.frag.glsl';
import crowdFragment from '../people/crowd/create-crowd/shaders/crowd.frag.glsl';
import { carFragment } from '../traffic/car-rendering.ts';
import treeFragment from '../props/shaders/tree.frag.glsl';
import { sharedUniforms } from './shared-uniforms.ts';
import { isAppleDesktop, isMobile, isSoftwareRendering, renderer } from './renderer.ts';
import { compileScheduler, requestShader, shaderTickets } from './shader-queue.ts';
import { isVeilUp } from '../boot/enter-city.ts';
import { frameStats, requestedQuality } from '../boot/quality-level.ts';
import { shadowMapsState, simpleShadowDefine, useSimpleShadows } from './shadow-maps.ts';
import { isWeakAndLow } from '../tiles/tile-streaming.ts';
import type { BatchState } from './draw-batching/batch-state.ts';
import type { ShaderMaterialParameters } from 'three';
import type { MaterialBaker } from '../gpu/material-baker.ts';
import type { UniformMap } from './three-internals.ts';
import type { ShaderArgs, ShaderTicket } from './shader-queue.ts';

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
  const key = shaderIdOf(vertex) + '|' + shaderIdOf(fragment) + '|' + (useSimpleShadows() ? 1 : 0) + '|' + defines;
  let sources = shaderTextCache.get(key);
  if (!sources) {
    shaderTextCache.set(
      key,
      (sources = [
        defines + commonUniformsGlsl + vertex,
        (useSimpleShadows() ? simpleShadowDefine : '') +
          defines +
          commonUniformsGlsl +
          commonLibGlsl +
          (isAppleDesktop ? removeClipDiscard(fragment) : fragment),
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

/** печёт один слой за вызов */
export const stepMaterialBake = () => {
  const level = gs.mat + (gs.mat > 1 && requestedQuality > 2 ? 0.5 : 0);
  if (bakedMaterialLevel !== level) {
    bakedMaterialLevel = level;
    startMaterialBake();
  }
  const layersLeft = materialBaker.left;
  if (layersLeft && materialBaker.step()) {
    if (compileScheduler && !isVeilUp && materialBaker.left < layersLeft) {
      compileScheduler.pause();
    }
    if (frameStats) {
      frameStats.note('mat');
    }
    renderer.getClearColor(savedClearColor);
    const clearAlpha = renderer.getClearAlpha();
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

export let liteFragments: Map<string, string> | false;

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
  materialBaker = createMaterialBaker(renderer, (bakedTexture) => {
    sharedUniforms.uMt.value = bakedTexture;
  });
  liteFragments =
    isMobile &&
    new Map([
      [genericFragment, liteGenericFragment],
      [instancedFragment, liteInstancedFragment],
      [crowdFragment, litePeopleFragment],
      [carFragment, liteVehicleFragment],
      [treeFragment, makeLiteFoliageFragment(treeFragment)],
      [personFragment, liteAtlasFragment],
      [waterFragment, liteWaterFragment],
    ]);
}

export const keepLiteDefine = (defines: string) => (/#define (LM|DECAL|CORN|AIR)\n/.exec(defines) || [''])[0];

export const liteFragmentFor = (fragment: string, defines: string) =>
  !liteFragments || /DEPTH|WETR|BAKE/.test(defines) || /CORN|LM|AIR/.test(defines)
    ? 0
    : defines.includes('AIR')
      ? fragment === personFragment
        ? liteAtlasTranslucentFragment
        : 0
      : defines.includes('DECAL')
        ? fragment === genericFragment
          ? basicDecalFragment
          : 0
        : fragment === wallFragment
          ? defines.includes('CORN')
            ? liteCorniceFragment
            : 0
          : liteFragments.get(fragment);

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
