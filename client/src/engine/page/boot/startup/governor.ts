import { placementState } from '../../player/placement.ts';
import { materialBaker } from '../../render/materials.ts';
import { uploadQueue } from '../../render/mesh-registry.ts';
import {
  compileQuietUntil,
  compilingCount,
  hintedCompilingCount,
  isWanted,
  isWantedOrHinted,
  pendingTickets,
  shaderQueueState,
  urgentCompilingCount,
} from '../../render/shader-queue.ts';
import { isMobile, renderer, resizeRender } from '../../render/renderer.ts';
import { tileAssemblyState } from '../../tiles/tile-assembly.ts';
import { isWeakAndLow, missingTileCount } from '../../tiles/tile-streaming.ts';
import { visibilityState } from '../../tiles/visibility.ts';
import { joystick } from '../../ui/controls.ts';
import { graphicsSettingDefs } from '../../ui/graphics-settings.ts';
import { coverBriefly } from '../enter-city.ts';
import { createFrameGovernor, initialResolutionScale } from '../frame-governor.ts';
import { applyQuality, gpuModel, gpuWeakness, isAutoQuality, qualityLevel, qualityLevelState, requestedQuality } from '../quality-level.ts';
import { quality } from '../quality.ts';
import { reportStage } from '../telemetry.ts';
import type { FramePacing } from './frame-pacing.ts';

/** регулятор кадра: подбирает разрешение и уровень качества под скорость видеокарты */
export function setUpFrameGovernor(pacing: FramePacing) {
  quality.onWeak.push(() => {
    if (!qualityLevel) {
      qualityLevelState.economyLevel = quality.weak ? 2 : 0;
      qualityLevelState.frameGovernor?.reset();
      qualityLevelState.resolutionScale = initialResolutionScale(isMobile, 0, gpuWeakness());
      visibilityState[3] = -1;
      resizeRender();
    }
  });
  qualityLevelState.frameGovernor = createFrameGovernor({
    timer: renderer.timer,
    isMobile,
    onCadence: (frameCadence) => reportStage('cad', frameCadence),
    load: () => missingTileCount > 0 || uploadQueue.length > 0,
    hz90: () => pacing.frameCount90Hz > 20 && pacing.frameCount90Hz > pacing.frameCountFaster * 4,
    calm: () => {
      const now = performance.now();
      const isCompileQuiet = !compilingCount && now > compileQuietUntil - 800;
      shaderQueueState.shaderPumpQuietUntil = now + (isCompileQuiet ? 1200 : 2500);
      return isCompileQuiet;
    },
    apple: !isMobile && /^Apple/.test(gpuModel),
    on: isAutoQuality,
    qualityLevel: () => requestedQuality,
    dpr: () => devicePixelRatio || 1,
    resOf: (level: number) => graphicsSettingDefs.find((settingDef) => settingDef[0] == 'res')![3][level],
    size: (scale: number) => {
      qualityLevelState.resolutionScale = scale;
      resizeRender();
    },
    economyLevel: (level) => {
      qualityLevelState.economyLevel = isWeakAndLow() ? 2 : level;
      resizeRender();
    },
    slow: isWeakAndLow,
    half: (isHalfRate: boolean) => {
      qualityLevelState.isHalfRateOn = isHalfRate;
    },
    prep: (shouldPrepareWalls) => {
      if (shouldPrepareWalls && tileAssemblyState.pendingWallUpgrade) {
        tileAssemblyState.pendingWallUpgrade();
      }
    },
    ready: () => !urgentCompilingCount && !pendingTickets.some(isWanted) && !placementState.pendingJump,
    busy: () =>
      !!(placementState.pendingJump || urgentCompilingCount || pendingTickets.some(isWanted) || placementState.playerMode == 'sub'),
    build: () => missingTileCount > 0,
    queue: () =>
      (isMobile && !qualityLevel && (compilingCount > 0 || materialBaker.left > 0 || pendingTickets.some(isWanted))) ||
      urgentCompilingCount + hintedCompilingCount > 0 ||
      pendingTickets.some(isWantedOrHinted),
    level: (level: number, isQuiet: boolean | undefined, scale: number) => {
      if (!isQuiet && !joystick.pulledSince && !Object.values(placementState.pressedKeys).some(Boolean)) {
        coverBriefly();
      }
      applyQuality(level, scale);
    },
  });
  if (quality.weak && !qualityLevel) {
    qualityLevelState.economyLevel = 2;
    qualityLevelState.resolutionScale = initialResolutionScale(isMobile, 0, gpuWeakness() || 1);
    qualityLevelState.frameGovernor!.reset();
    resizeRender();
  }
}
