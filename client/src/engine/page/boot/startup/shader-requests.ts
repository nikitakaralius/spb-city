import crowdFragment from '../../people/crowd/create-crowd/shaders/crowd.frag.wgsl';
import crowdVertex from '../../people/crowd/create-crowd/shaders/crowd.vert.wgsl';
import treeFragment from '../../props/shaders/tree.frag.wgsl';
import treeImpostorFragment from '../../props/shaders/tree-impostor.frag.wgsl';
import treeImpostorVertex from '../../props/shaders/tree-impostor.vert.wgsl';
import treeVertex from '../../props/shaders/tree.vert.wgsl';
import { LITE_DEFINE, WET_GROUND_DEFINE, liteFragments } from '../../render/materials.ts';
import { requestShader, shaderQueueState, shaderRevealQueue } from '../../render/shader-queue.ts';
import farCityVertex from '../../shaders/far-city.vert.wgsl';
import farGroundFragment from '../../shaders/far-ground.frag.wgsl';
import fireworkFragment from '../../shaders/firework.frag.wgsl';
import fireworkVertex from '../../shaders/firework.vert.wgsl';
import litePeopleFragment from '../../shaders/lite/lite-people.frag.wgsl';
import basicDecalFragment from '../../shaders/lite/basic-decal.frag.wgsl';
import liteGenericFragment from '../../shaders/lite/lite-generic.frag.wgsl';
import liteInstancedFragment from '../../shaders/lite/lite-instanced.frag.wgsl';
import liteVehicleFragment from '../../shaders/lite/lite-vehicle.frag.wgsl';
import liteWaterFragment from '../../shaders/lite/lite-water.frag.wgsl';
import genericFragment from '../../shaders/surface/generic.frag.wgsl';
import genericVertex from '../../shaders/surface/generic.vert.wgsl';
import instancedFragment from '../../shaders/surface/instanced.frag.wgsl';
import instancedVertex from '../../shaders/surface/instanced.vert.wgsl';
import wallFragment from '../../shaders/wall.frag.wgsl';
import wallVertex from '../../shaders/wall.vert.wgsl';
import { carFragment } from '../../traffic/car-rendering.ts';
import carVertex from '../../traffic/shaders/car.vert.wgsl';
import { waterFragment, waterVertex } from '../../water/shaders.ts';
import type { ShaderGroup } from '../../render/shader-queue.ts';

export const DEPTH_DEFINE = '#define DEPTH\n';
export const LANDMARK_DEFINE = '#define LM\n';
export const CORNICE_DEFINE = '#define CORN\n';
export const BAKE_DEFINE = '#define BAKE\n';
const DECAL_DEFINE = '#define DECAL\n';

/** заявка на набор шейдеров; группа показывается на экране только целиком */
type ShaderSpec = [vertexShader: string, fragmentShader: string, defines: string, priority: number, withDepth?: number];

function requestShaderBatch(shaderSpecs: ShaderSpec[], isGroup?: number) {
  const shaderGroup: ShaderGroup | 0 | undefined = isGroup && {
    pendingCount: 0,
    revealStartedAt: 0,
    tickets: [],
  };
  for (const [vertexShader, fragmentShader, defines, priority] of shaderSpecs) {
    const ticket = requestShader(vertexShader, fragmentShader, defines);
    ticket.want(priority);
    if (shaderGroup && !ticket.r && !ticket.g) {
      ticket.g = shaderGroup;
      shaderGroup.pendingCount++;
      shaderGroup.tickets.push(ticket);
    }
  }
  if (shaderGroup && shaderGroup.pendingCount) {
    shaderRevealQueue.push(shaderGroup);
    shaderQueueState.requestedShaderCount += shaderGroup.pendingCount;
  }
}

/** полные шейдеры на компьютере после первых, собранных заранее */
export function requestDesktopShaders() {
  shaderQueueState.shaderRequestStart = performance.now();
  requestShaderBatch([
    [genericVertex, genericFragment, '', 3.6],
    [farCityVertex, farGroundFragment, '', 3.5],
  ]);
  requestShaderBatch(
    [
      [treeVertex, treeFragment, '', 3.4],
      [treeVertex, treeFragment, BAKE_DEFINE, 3.35],
      [treeImpostorVertex, treeImpostorFragment, '', 3.3],
    ],
    1,
  );
  requestShaderBatch(
    [
      [genericVertex, genericFragment, LANDMARK_DEFINE + DEPTH_DEFINE, 3.2],
      [wallVertex, wallFragment, LITE_DEFINE + DEPTH_DEFINE, 3.2],
      [genericVertex, genericFragment, DEPTH_DEFINE, 3.2],
      [genericVertex, genericFragment, WET_GROUND_DEFINE + DEPTH_DEFINE, 3.2],
      [wallVertex, wallFragment, CORNICE_DEFINE + DEPTH_DEFINE, 3.15],
      [treeVertex, treeFragment, DEPTH_DEFINE, 3.15],
      [treeImpostorVertex, treeImpostorFragment, DEPTH_DEFINE, 3.15],
      [instancedVertex, instancedFragment, DEPTH_DEFINE, 3.15],
    ],
    1,
  );
  requestShaderBatch([
    [crowdVertex, crowdFragment, '', 3],
    [crowdVertex, crowdFragment, DEPTH_DEFINE, 3],
    [instancedVertex, instancedFragment, '', 2.99],
    [waterVertex, waterFragment, '', 2.98],
    [wallVertex, wallFragment, CORNICE_DEFINE, 2.9],
    [carVertex, carFragment, LITE_DEFINE, 2.8],
    [carVertex, carFragment, LITE_DEFINE + DEPTH_DEFINE, 2.7],
    [fireworkVertex, fireworkFragment, '', 0.7],
  ]);
}

/** упрощённые шейдеры: с ними город виден, пока собираются полные */
export function requestLiteShaders() {
  for (const [vertexShader, fragmentShader, defines] of [
    [genericVertex, liteGenericFragment, ''],
    [genericVertex, basicDecalFragment, DECAL_DEFINE],
    [carVertex, liteVehicleFragment, ''],
    [crowdVertex, litePeopleFragment, ''],
    [treeVertex, (liteFragments as Map<string, string>).get(treeFragment)!, ''],
    [waterVertex, liteWaterFragment, ''],
    [instancedVertex, liteInstancedFragment, ''],
  ] as [string, string, string][]) {
    requestShader(vertexShader, fragmentShader, defines).want(4);
  }
  requestShader(farCityVertex, farGroundFragment, '').want(3.5);
}

/** полные шейдеры на телефоне, когда город уже готов */
export function requestFullShaders() {
  requestLiteShaders();
  for (const [vertexShader, fragmentShader, defines, priority] of [
    [genericVertex, genericFragment, '', 3.6],
    [farCityVertex, farGroundFragment, '', 3.5],
    [treeVertex, treeFragment, '', 3.4],
    [treeVertex, treeFragment, BAKE_DEFINE, 3.3],
    [treeImpostorVertex, treeImpostorFragment, '', 3.2],
    [crowdVertex, crowdFragment, '', 3.1],
    [waterVertex, waterFragment, '', 2.98],
    [genericVertex, genericFragment, LANDMARK_DEFINE + DEPTH_DEFINE, 2.96],
    [wallVertex, wallFragment, LITE_DEFINE + DEPTH_DEFINE, 2.95],
    [genericVertex, genericFragment, DEPTH_DEFINE, 2.94],
    [genericVertex, genericFragment, WET_GROUND_DEFINE + DEPTH_DEFINE, 2.93],
  ] as ShaderSpec[]) {
    requestShader(vertexShader, fragmentShader, defines).want(priority);
  }
  for (const [vertexShader, fragmentShader, defines, priority, withDepth] of [
    [treeVertex, treeFragment, '', 2.9, 1],
    [instancedVertex, instancedFragment, '', 2.8, 1],
    [wallVertex, wallFragment, CORNICE_DEFINE, 2.7, 1],
    [carVertex, carFragment, LITE_DEFINE, 2.6, 1],
    [treeVertex, treeFragment, BAKE_DEFINE, 2.6],
    [treeImpostorVertex, treeImpostorFragment, '', 2.5, 1],
  ] as ShaderSpec[]) {
    requestShader(vertexShader, fragmentShader, defines).want(priority);
    if (withDepth) {
      requestShader(vertexShader, fragmentShader, defines + DEPTH_DEFINE).want(priority);
    }
  }
}
