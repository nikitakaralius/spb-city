import { BufferGeometry, Mesh, Scene } from 'three';
import litePeopleFragment from '../shaders/lite/lite-people.frag.wgsl';
import liteAtlasFragment from '../shaders/lite/lite-atlas.frag.wgsl';
import liteCloudDomeFragment from '../shaders/lite/lite-cloud-dome.frag.wgsl';
import liteGenericFragment from '../shaders/lite/lite-generic.frag.wgsl';
import liteInstancedFragment from '../shaders/lite/lite-instanced.frag.wgsl';
import liteVehicleFragment from '../shaders/lite/lite-vehicle.frag.wgsl';
import liteWaterFragment from '../shaders/lite/lite-water.frag.wgsl';
import { waterFragment, waterVertex } from '../water/shaders.ts';
import wallFragment from '../shaders/wall.frag.wgsl';
import wallVertex from '../shaders/wall.vert.wgsl';
import genericFragment from '../shaders/surface/generic.frag.wgsl';
import genericVertex from '../shaders/surface/generic.vert.wgsl';
import instancedFragment from '../shaders/surface/instanced.frag.wgsl';
import skyFragment from '../shaders/sky.frag.wgsl';
import farGroundFragment from '../shaders/far-ground.frag.wgsl';
import { createCompileScheduler, makeShaderClassifier } from './shader-compile.ts';
import farDetailFragment from '../shaders/far-lite/far-detail.frag.wgsl';
import farFacadeFragment from '../shaders/far-lite/far-facade.frag.wgsl';
import personFragment from '../people/shaders/person.frag.wgsl';
import crowdFragment from '../people/crowd/create-crowd/shaders/crowd.frag.wgsl';
import { carFragment } from '../traffic/car-rendering.ts';
import carLightsFragment from '../traffic/shaders/car-lights.frag.wgsl';
import { createShaderWarmup } from './shader-warmup.ts';
import treeFragment from '../props/shaders/tree.frag.wgsl';
import treeImpostorFragment from '../props/shaders/tree-impostor.frag.wgsl';
import lightDotFragment from './night-lights/create-night-lights/shaders/light-dot.frag.wgsl';
import { isMobile, renderer } from './renderer.ts';
import { createMaterial, liteFragmentFor, liteFragments, shaderIdOf } from './materials.ts';
import { coverBriefly, enterCityState, isVeilUp } from '../boot/enter-city.ts';
import { frameStats, qualityLevel } from '../boot/quality-level.ts';
import { shadowMaps, useSimpleShadows } from './shadow-maps.ts';
import { meshes, scene } from './mesh-registry.ts';
import { detailTiles, tileStreamingState, tiles } from '../tiles/tile-streaming.ts';
import { visibilityStateVisibility } from '../tiles/visibility.ts';
import { player } from '../player/placement.ts';
import { camera } from './render-frame.ts';
import { postPipeline } from './post-processing.ts';
import type { CompileScheduler, ShaderClassifier } from './shader-compile.ts';
import type { EngineMaterial } from './materials.ts';
import type { EngineMesh } from './draw-batching.ts';
import type { ShaderWarmup } from './shader-warmup.ts';

export const shaderQueueState = {
  isBootCompile: true,
  shaderPumpQuietUntil: 0,
  shaderRequestStart: 0,
  requestedShaderCount: 0,
};

export const shaderTickets = new Map<string, ShaderTicket>();

/** Вершинный шейдер, фрагментный шейдер и строки #define перед ними. */
export type ShaderArgs = [vertex: string, fragment: string, defines: string];

/** Шейдеры, которые показывают разом, когда соберётся последний. */
export interface ShaderGroup {
  pendingCount: number;
  revealStartedAt: number;
  tickets: ShaderTicket[];
}

/** Заявка на сборку одного шейдера; одна на все материалы с этим шейдером. */
export class ShaderTicket {
  declare a: ShaderArgs;
  /** собирается быстро, ждать спокойного кадра не нужно */
  declare isCheap: boolean;
  /** 1: собран */
  declare r: number;
  /** насколько срочно нужен */
  declare w: number;
  declare hintPriority: number;
  declare lastSeenAt: number;
  declare g: ShaderGroup | null;
  declare usesSimpleShadows?: boolean;
  declare compileStartedAt?: number;
  declare material?: EngineMaterial;
  declare onReady?: () => void;
  declare isCompiled?: boolean;
  declare programNumber?: number;

  constructor(shaderArgs: ShaderArgs, isCheap: boolean) {
    this.a = shaderArgs;
    this.isCheap = isCheap;
    this.r = this.w = this.hintPriority = 0;
    this.lastSeenAt = -1000000000;
    this.g = null;
  }
  want(priority: number) {
    if (priority > this.w) {
      this.w = priority;
    }
  }
  see(priority: number) {
    this.want(priority);
    this.lastSeenAt = performance.now();
  }
  get isReady() {
    return this.r || (this.see(2), 0);
  }
  set isReady(isReady: number) {
    this.r = isReady;
  }
}

/** очередь сборки по виду шейдера, меньше раньше */
export const shaderRank = (ticket: ShaderTicket) => {
  const fragment = ticket.a[1];
  const defines = ticket.a[2];
  return defines.includes('DEPTH')
    ? fragment === wallFragment
      ? 5
      : fragment === genericFragment
        ? 5.1
        : fragment === carFragment
          ? 5.2
          : 5.4
    : defines.includes('DECAL')
      ? 1
      : defines.includes('CORN')
        ? 6.5
        : fragment === genericFragment || fragment === liteGenericFragment || fragment === wallFragment || fragment === skyFragment
          ? 0
          : fragment === farGroundFragment || fragment === farFacadeFragment || fragment === farDetailFragment
            ? 0.1
            : fragment === waterFragment || fragment === liteWaterFragment
              ? 0.2
              : fragment === liteCloudDomeFragment
                ? 2.6
                : fragment === carFragment || fragment === liteVehicleFragment
                  ? 2
                  : fragment === crowdFragment || fragment === litePeopleFragment
                    ? 3
                    : fragment === personFragment || fragment === liteAtlasFragment
                      ? 3.5
                      : fragment === treeFragment ||
                          fragment === treeImpostorFragment ||
                          (liteFragments && fragment === liteFragments.get(treeFragment))
                        ? 4
                        : fragment === carLightsFragment
                          ? 5.3
                          : fragment === liteInstancedFragment
                            ? 4.5
                            : fragment === instancedFragment || fragment === lightDotFragment
                              ? 6
                              : ticket.w >= 4
                                ? 2.5
                                : ticket.w > 3
                                  ? 4.2
                                  : 7;
};

let classifyShader: ShaderClassifier;

export let compileScheduler: CompileScheduler | null;

let schedulerPlayerX = 0;

let schedulerPlayerY = 0;

let schedulerPlayerYaw = 0;

export const pendingTickets: ShaderTicket[] = [];

export let compilingCount = 0;

export let compileQuietUntil = 0;

export let urgentCompilingCount = 0;

export let hintedCompilingCount = 0;

const cpuCoreCount = navigator.hardwareConcurrency || 4;

const maxUrgentCompiles = cpuCoreCount > 7 ? 4 : cpuCoreCount > 4 ? 3 : 2;

const maxHintedCompiles = cpuCoreCount > 7 ? 2 : 1;

export const requestShader = (vertex: string, fragment: string, defines: string) => {
  const key = shaderIdOf(vertex) + '|' + shaderIdOf(fragment) + '|' + defines + (useSimpleShadows() ? '|1' : '');
  let ticket = shaderTickets.get(key);
  if (!ticket) {
    shaderTickets.set(
      key,
      (ticket = new ShaderTicket(
        [vertex, fragment, defines],
        /DEPTH|DECAL|CORN/.test(defines) || (vertex != genericVertex && vertex != wallVertex && vertex != waterVertex),
      )),
    );
    ticket.usesSimpleShadows = useSimpleShadows();
    if (shaderQueueState.isBootCompile) {
      ticket.isReady = 1;
    } else {
      pendingTickets.push(ticket);
    }
  }
  return ticket;
};

/** начинает параллельную сборку заявки */
const startCompile = (ticketIndex: number, urgency: number) => {
  const ticket = pendingTickets.splice(ticketIndex, 1)[0];
  const compileScene = new Scene();
  compilingCount++;
  if (frameStats) {
    frameStats.note(classifyShader(ticket.a)[0]);
  }
  ticket.compileStartedAt = performance.now();
  if (urgency == 1) {
    urgentCompilingCount++;
  }
  if (urgency == 2) {
    hintedCompilingCount++;
  }
  compileScene.add(
    new Mesh(
      new BufferGeometry(),
      (ticket.material = createMaterial(
        ticket.a[0],
        ticket.a[1],
        {},
        {
          defines: ticket.a[2],
        },
      )),
    ),
  );
  const startedAt = performance.now();
  const compilation = renderer.compileAsync(compileScene);
  if (compileScheduler) {
    compileScheduler.link(performance.now() - startedAt);
  }
  if (frameStats) {
    frameStats.addTime('s', performance.now() - startedAt);
  }
  compilation.then(() => {
    if (frameStats) {
      frameStats.note(classifyShader(ticket.a)[0]);
    }
    if (ticket.g) {
      shaderWarmupShaderQueue!.own(ticket.material!);
      ticket.g.pendingCount--;
    } else {
      ticket.isReady = 1;
    }
    compilingCount--;
    if (urgency == 1) {
      urgentCompilingCount--;
    }
    if (urgency == 2) {
      hintedCompilingCount--;
    }
    if (compileScheduler) {
      compileScheduler.done();
    }
    compileQuietUntil = performance.now() + 1500;
    if (!ticket.g) {
      if (ticket.onReady) {
        ticket.onReady();
      }
    }
  });
};

/** выбирает следующую заявку и начинает сборку */
export const pumpShaderQueue = (minPriority = 0, ignoreTileQueue?: boolean | number) => {
  if (
    compileScheduler &&
    !enterCityState.isWorldReady &&
    isVeilUp &&
    (ignoreTileQueue || !tileStreamingState.queuedPayloadCount.getCount!()) &&
    !compilingCount
  ) {
    const ticketIndex = compileScheduler.pick(pendingTickets, true, 2);
    if (ticketIndex >= 0) {
      return startCompile(ticketIndex, 1);
    }
  }
  if (compileScheduler && enterCityState.isWorldReady) {
    if (isVeilUp && !compileScheduler.on() ? urgentCompilingCount >= maxUrgentCompiles : compilingCount) {
      return;
    }
    const ticketIndex = compileScheduler.pick(pendingTickets, isVeilUp || compileScheduler.veil());
    if (!(ticketIndex < 0)) {
      startCompile(ticketIndex, pendingTickets[ticketIndex].w < pendingTickets[ticketIndex].hintPriority ? 2 : 1);
    }
    return;
  }
  let bestIndex = -1;
  let bestPriority = -1;
  for (let i = 0; i < pendingTickets.length; i++) {
    const priority = Math.max(pendingTickets[i].w, pendingTickets[i].hintPriority);
    if (priority > bestPriority) {
      bestPriority = priority;
      bestIndex = i;
    }
  }
  if (!(bestIndex < 0 || bestPriority < minPriority)) {
    if (bestPriority) {
      if (pendingTickets[bestIndex].w < pendingTickets[bestIndex].hintPriority) {
        if (hintedCompilingCount < maxHintedCompiles && (urgentCompilingCount < 2 || cpuCoreCount > 7)) {
          startCompile(bestIndex, 2);
        }
      } else if (urgentCompilingCount < maxUrgentCompiles) {
        startCompile(bestIndex, 1);
      }
    } else {
      if (isMobile && !qualityLevel) {
        return;
      }
      if (!compilingCount && performance.now() > compileQuietUntil) {
        startCompile(bestIndex, 0);
      }
    }
  }
};

export const isWantedOrHinted = (ticket: ShaderTicket) =>
  (ticket.w > 0 || ticket.hintPriority > 0) && (!compileScheduler || compileScheduler.has(ticket));

export const isWanted = (ticket: ShaderTicket) => ticket.w > 0 && (!compileScheduler || compileScheduler.has(ticket));

export const urgentShadersLeft = () =>
  urgentCompilingCount +
  (compileScheduler && compileScheduler.on()
    ? compileScheduler.left(pendingTickets)
    : pendingTickets.filter((ticket) => ticket.w > 1 && !(compileScheduler && compileScheduler.late(ticket))).length);

export function startShaderQueue() {
  classifyShader = makeShaderClassifier([
    [genericFragment, 'ground', 1490],
    [wallFragment, 'wall', 2370],
    [waterFragment, 'water', 820],
    [carFragment, 'car', 730],
    [treeFragment, 'tree', 590],
    [personFragment, 'scene', 560],
    [crowdFragment, 'people', 370],
    [instancedFragment, 'things', 370],
    [skyFragment, 'sky', 280],
    [treeImpostorFragment, 'tree', 110],
    [farFacadeFragment, 'farwall', 270],
    [farDetailFragment, 'farground', 110],
    [farGroundFragment, 'far', 190],
    [carLightsFragment, 'fx', 190],
  ]);
  compileScheduler =
    isMobile
      ? createCompileScheduler({
          getCostWeight: (shaderArgs) => classifyShader(shaderArgs)[1],
          low: () => !qualityLevel,
          still: () =>
            Math.abs(player.x - schedulerPlayerX) + Math.abs(player.y - schedulerPlayerY) + Math.abs(player.yaw - schedulerPlayerYaw) * 9 <
              0.02 || ((schedulerPlayerX = player.x), (schedulerPlayerY = player.y), (schedulerPlayerYaw = player.yaw), false),
          getPriorityClass: shaderRank,
          has: (shaderArgs) => !!liteFragmentFor(shaderArgs[1], shaderArgs[2]),
          skip: (shaderArgs) =>
            shaderArgs[1] === carFragment ||
            /CORN|DEPTH/.test(shaderArgs[2]) ||
            (shaderArgs[2].includes('DECAL') && shaderArgs[1] === genericFragment),
        })
      : null;
}

export const shaderRevealQueue: ShaderGroup[] = [];

export const stepShaderReveal = () => {
  const shaderGroup = shaderRevealQueue[0];
  if (
    !(!shaderGroup || shaderGroup.pendingCount) &&
    ((shaderGroup.revealStartedAt ||= performance.now()),
    !(!shaderWarmupShaderQueue!.step(allMeshLists()) && performance.now() - shaderGroup.revealStartedAt < 1500))
  ) {
    shaderRevealQueue.shift();
    if (enterCityState.isWorldReady && !isVeilUp) {
      coverBriefly();
    }
    for (const ticket of shaderGroup.tickets) {
      ticket.g = null;
      ticket.isReady = 1;
      if (ticket.onReady) {
        ticket.onReady();
      }
    }
    visibilityStateVisibility.sceneVersion++;
  }
};

let shaderWaitStart = 0;

export const shouldWaitForShaders = (now: number) => {
  if (!shaderRevealQueue.length) {
    return false;
  }
  shaderWaitStart ||= now;
  let waitingCount = 0;
  for (const shaderGroup of shaderRevealQueue) {
    waitingCount += shaderGroup.pendingCount;
  }
  const elapsed = now - shaderQueueState.shaderRequestStart;
  return (
    now - shaderWaitStart < 1000 &&
    (elapsed < 250 || (waitingCount * elapsed) / (shaderQueueState.requestedShaderCount - waitingCount + 1) < 1000)
  );
};

export let shaderWarmupShaderQueue: ShaderWarmup | null;

export function startShaderWarmup() {
  shaderWarmupShaderQueue =
    isMobile
      ? null
      : createShaderWarmup({
          renderer,
          scene,
          camera,
          getSceneTarget: () => postPipeline.sceneTarget!,
          shadowMaps,
        });
}

export const allMeshLists = function* (): Generator<EngineMesh[], void> {
  yield meshes;
  for (const tile of tiles.values()) {
    yield tile.meshes;
  }
  for (const tile of detailTiles.values()) {
    yield tile.meshes;
  }
};
