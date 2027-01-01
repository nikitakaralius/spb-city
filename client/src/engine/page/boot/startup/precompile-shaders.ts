import { BufferGeometry, Mesh, Scene } from 'three';
import treeFragment from '../../props/shaders/tree.frag.wgsl';
import treeImpostorFragment from '../../props/shaders/tree-impostor.frag.wgsl';
import treeImpostorVertex from '../../props/shaders/tree-impostor.vert.wgsl';
import treeVertex from '../../props/shaders/tree.vert.wgsl';
import { LITE_DEFINE, WET_GROUND_DEFINE, createMaterial } from '../../render/materials.ts';
import { shaderWarmupShaderQueue } from '../../render/shader-queue.ts';
import { isMobile, renderer } from '../../render/renderer.ts';
import farCityVertex from '../../shaders/far-city.vert.wgsl';
import farGroundFragment from '../../shaders/far-ground.frag.wgsl';
import fireworkFragment from '../../shaders/firework.frag.wgsl';
import fireworkVertex from '../../shaders/firework.vert.wgsl';
import genericFragment from '../../shaders/surface/generic.frag.wgsl';
import genericVertex from '../../shaders/surface/generic.vert.wgsl';
import instancedFragment from '../../shaders/surface/instanced.frag.wgsl';
import instancedVertex from '../../shaders/surface/instanced.vert.wgsl';
import skyVertex from '../../shaders/sky.vert.wgsl';
import skyFragment from '../../shaders/sky.frag.wgsl';
import wallFragment from '../../shaders/wall.frag.wgsl';
import wallVertex from '../../shaders/wall.vert.wgsl';
import { carFragment } from '../../traffic/car-rendering.ts';
import carVertex from '../../traffic/shaders/car.vert.wgsl';
import { waterFragment, waterVertex } from '../../water/shaders.ts';
import { gpuString } from '../quality-level.ts';
import { BAKE_DEFINE, CORNICE_DEFINE, DEPTH_DEFINE, LANDMARK_DEFINE } from './shader-requests.ts';
import type { EngineMaterial } from '../../render/materials.ts';

type PrecompileSpec = [vertexShader: string, fragmentShader: string, defineVariants: string[], withDepth?: number];

function addPrecompileMeshes(
  precompileScene: Scene,
  geometry: BufferGeometry,
  [vertexShader, fragmentShader, defineVariants, withDepth]: PrecompileSpec,
) {
  for (const defines of defineVariants) {
    for (const passDefine of withDepth ? ['', DEPTH_DEFINE] : ['']) {
      precompileScene.add(new Mesh(geometry, createMaterial(vertexShader, fragmentShader, {}, { defines: defines + passDefine })));
    }
  }
}

/** шейдеры, без которых нет первого кадра */
const firstShaders = (): PrecompileSpec[] => [
  [genericVertex, genericFragment, [LANDMARK_DEFINE, WET_GROUND_DEFINE]],
  [wallVertex, wallFragment, [LITE_DEFINE]],
  [skyVertex, skyFragment, ['']],
];

/** Direct3D собирает шейдеры долго, поэтому там заранее идёт почти весь набор */
const direct3DShaders = (): PrecompileSpec[] => [
  [genericVertex, genericFragment, ['', WET_GROUND_DEFINE, LANDMARK_DEFINE], 1],
  [wallVertex, wallFragment, [LITE_DEFINE], 1],
  [skyVertex, skyFragment, ['']],
  [waterVertex, waterFragment, ['']],
  [farCityVertex, farGroundFragment, ['']],
  [wallVertex, wallFragment, [CORNICE_DEFINE], 1],
  [treeVertex, treeFragment, [''], 1],
  [treeVertex, treeFragment, [BAKE_DEFINE]],
  [treeImpostorVertex, treeImpostorFragment, [''], 1],
  [instancedVertex, instancedFragment, [''], 1],
  [carVertex, carFragment, [LITE_DEFINE], 1],
  [fireworkVertex, fireworkFragment, ['']],
];

/** первые шейдеры уходят на сборку до распаковки города */
export function precompileShaders() {
  const precompileScene = new Scene();
  const emptyGeometry = new BufferGeometry();
  const isDirect3D = /Direct3D/.test(gpuString);
  for (const shaderSpec of isMobile || !isDirect3D ? firstShaders() : direct3DShaders()) {
    addPrecompileMeshes(precompileScene, emptyGeometry, shaderSpec);
  }
  const precompilePromise = renderer.compileAsync(precompileScene);
  if (shaderWarmupShaderQueue) {
    for (const mesh of precompileScene.children) {
      shaderWarmupShaderQueue.own((mesh as Mesh).material as EngineMaterial);
    }
  }
  return { precompilePromise, isDirect3D };
}
