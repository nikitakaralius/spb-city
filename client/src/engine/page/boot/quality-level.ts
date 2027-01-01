import { race } from '../race/mode.ts';
import { reportStage } from './telemetry.ts';
import { quality } from './quality.ts';
import { applyLevelDefaults, deviceModeFlags, graphicsSettingDefs, gs, resetQualitySettings } from '../ui/graphics-settings.ts';
import { initialResolutionScale } from './frame-governor.ts';
import { applyFilmLook } from '../camera/film-look.ts';
import { createFrameStats } from './frame-stats.ts';
import { createUpdateScheduler } from './frame-scheduler.ts';
import { urlParams } from './page-context.ts';
import { sharedUniforms } from '../render/shared-uniforms.ts';
import { isMobile, renderer, resizeRender } from '../render/renderer.ts';
import { compileQuietUntil, compilingCount } from '../render/shader-queue.ts';
import { enterCityState } from './enter-city.ts';
import { createShadowMap, shadowMapSize, shadowMaps, updateShadowTexel } from '../render/shadow-maps.ts';
import { isWallShaderFull, tileAssemblyState, wallDefines, wallDefinesForQuality } from '../tiles/tile-assembly.ts';
import { isWeakAndLow } from '../tiles/tile-streaming.ts';
import { movingCars } from '../traffic/street-traffic.ts';
import { placementState, player } from '../player/placement.ts';
import { walkers } from '../people/walkers/kit.ts';
import { renderFrameState } from '../render/render-frame.ts';
import type { FrameGovernor } from './frame-governor.ts';
import type { FrameStats } from './frame-stats.ts';
import type { UpdateScheduler } from './frame-scheduler.ts';
import type { GraphicsPanel } from '../ui/graphics-panel.ts';

interface QualityLevelState {
  frameGovernor: FrameGovernor | undefined;
  graphicsPanel: GraphicsPanel | undefined;
  isHalfRateOn: boolean;
  resolutionScale: number;
  economyLevel: number;
  isWatchingStats: boolean;
}

/** счётчики для строки состояния */
export interface FrameCounters {
  fps: number;
  frameMs: number;
  gpu: number;
  w: number;
  h: number;
  triangles: number;
  calls: number;
  name: string;
  frameCount: number;
  elapsedMs: number;
  cpu?: number;
  /** сводка состояния кадра битами */
  frameFlags?: number;
  previousTriangles?: number;
  previousCalls?: number;
}

export const qualityLevelState: QualityLevelState = {
  frameGovernor: undefined,
  graphicsPanel: undefined,
  isHalfRateOn: false,
  resolutionScale: 1,
  economyLevel: undefined!,
  isWatchingStats: false,
};

export let frameStats: FrameStats | null;

export let updateScheduler: UpdateScheduler;

export let isAutoQuality = false;

export let qualityLevel: number;

export let requestedQuality: number;

export const gpuWeakness = () => (quality.weak ? 1 : 0);

export function startQuality() {
  updateScheduler = createUpdateScheduler(
    () => !requestedQuality && enterCityState.isWorldReady,
    () =>
      player.eyeHeight > 30 &&
      placementState.playerMode != 'roof' &&
      placementState.playerMode != 'top' &&
      placementState.playerMode != 'intro',
    () => isWeakAndLow() || quality.mid,
  );
  frameStats = self.__bt
    ? createFrameStats({
        send: (report) => reportStage('jank', report),
        busy: () => compilingCount > 0 || performance.now() < compileQuietUntil - 1300,
      })
    : null;
  isMobile && (graphicsSettingDefs.find((settingDef) => settingDef[0] == 'res')![3][0] = 1.75);
  qualityLevel = (() => {
    const savedLevel =
      urlParams.get('q') ??
      (() => {
        try {
          return localStorage.getItem('spbgr');
        } catch {
          return null;
        }
      })();
    if (quality.lv && !urlParams.get('q')) {
      isAutoQuality = true;
      return 0;
    }
    if (/^[0-3]$/.test(savedLevel!)) {
      return +savedLevel!;
    }
    isAutoQuality = true;
    return 0;
  })();
  requestedQuality = qualityLevel;
  qualityLevelState.economyLevel = quality.weak && !qualityLevel ? 2 : 0;
  qualityLevel = Math.min(qualityLevel, 2);
  applyLevelDefaults(requestedQuality);
  qualityLevelState.resolutionScale = initialResolutionScale(isMobile, requestedQuality, gpuWeakness());
}

/** применяет уровень качества ко всем системам */
export function applyQuality(level: number, scale = initialResolutionScale(isMobile, level, gpuWeakness())) {
  requestedQuality = level;
  qualityLevel = Math.min(level, 2);
  applyLevelDefaults(level);
  if (tileAssemblyState.pendingWallUpgrade) {
    if (level) {
      tileAssemblyState.pendingWallUpgrade();
    }
  } else if (!(isMobile && !level) && (!isWallShaderFull || wallDefines != wallDefinesForQuality())) {
    tileAssemblyState.onWallUpgradeDrawn?.();
  }
  qualityLevelState.resolutionScale = scale;
  qualityLevelState.economyLevel = isWeakAndLow() ? 2 : 0;
  qualityLevelState.frameGovernor?.reset();
  shadowMaps.forEach((shadowMap, cascadeIndex: number) => {
    const size = shadowMapSize(cascadeIndex);
    if (size != shadowMap.mapSize) {
      shadowMap.r.depthTexture!.dispose();
      shadowMap.r.dispose();
      shadowMap.r = createShadowMap((shadowMap.mapSize = size), cascadeIndex).r;
      sharedUniforms[('uS' + cascadeIndex) as 'uS0'].value = shadowMap.r.depthTexture;
    }
  });
  updateShadowTexel();
  for (const shadowMap of shadowMaps) {
    shadowMap.center = null;
  }
  renderFrameState.framesSinceReset = 0;
  resizeRender();
  qualityLevelState.graphicsPanel?.sync();
}

export function chooseQuality(choice: string) {
  const isAuto = choice == 'a';
  try {
    if (isAuto) {
      localStorage.removeItem('spbgr');
    } else {
      localStorage.setItem('spbgr', choice);
    }
  } catch {}
  if (!isAuto) {
    resetQualitySettings(choice as unknown as number);
    applyQuality(choice as unknown as number);
  }
  qualityLevelState.frameGovernor?.set(isAuto);
}

export let gpuString: string;

export let gpuModel: string;

export let isIntegratedGpu: boolean;

export const isLightDesktop = () => !isMobile && qualityLevel < 2 && (isIntegratedGpu || qualityLevelState.economyLevel > 0);

export let frameCounters: FrameCounters;

export function detectGpu() {
  gpuString = renderer.gpuName;
  gpuModel = gpuString
    .replace(/^ANGLE \((.*)\)$/, '$1')
    .replace(/^[^,]*, (ANGLE Metal Renderer: )?/, '')
    .replace(/ \(0x.*| Direct3D.*|, .*| OpenGL.*/g, '');
  isIntegratedGpu =
    !isMobile &&
    (/^Apple (M[12]$|GPU)/.test(gpuModel) ||
      /Intel.*(HD|Iris|Graphics)|Radeon(\(TM\))? (Graphics|Vega \d+ G)/.test(gpuModel) ||
      /[?&]weak=1/.test(location.search));
  deviceModeFlags.lite = () => isIntegratedGpu && !isMobile && qualityLevel < 2;
  deviceModeFlags.mid = () => qualityLevel == 1 && !isMobile && !isIntegratedGpu && !qualityLevelState.economyLevel;
  frameCounters = {
    fps: 0,
    frameMs: 0,
    gpu: 0,
    w: 0,
    h: 0,
    triangles: 0,
    calls: 0,
    name: gpuModel,
    frameCount: 0,
    elapsedMs: 0,
  };
}

/** применяет изменённую настройку графики */
/** помнит прошлую густоту толпы, чтобы проредить её во столько же раз */
type SettingChange = typeof applySettingChange & { lastCrowd?: number };

export function applySettingChange(settingKey?: string) {
  if ((settingKey == 'film' || !settingKey) && (applyFilmLook(gs.film), settingKey)) {
    return;
  }
  if (settingKey == 'crowd' || !settingKey) {
    const carCount = movingCars.length;
    const walkerCount = walkers.length;
    const crowdRatio = gs.crowd / ((applySettingChange as SettingChange).lastCrowd ?? 1);
    (applySettingChange as SettingChange).lastCrowd = gs.crowd;
    if (crowdRatio < 1) {
      if (!race.enabled) movingCars.length = (carCount * crowdRatio) | 0;
      walkers.length = (walkerCount * crowdRatio) | 0;
    }
  }
  const settingDef = settingKey && graphicsSettingDefs.find((candidate) => candidate[0] == settingKey);
  if (!settingDef || settingKey == 'res' || (typeof settingDef[2][0] == 'string' && settingKey != 'fps')) {
    renderFrameState.framesSinceReset = 0;
    resizeRender();
  }
}
