import { race } from '../race/mode.ts';
import { hooks } from '../../../game.ts';
import { leaveQuietly } from './leaving.ts';
import { reportStage } from './telemetry.ts';
import { quality } from './quality.ts';
import { initialResolutionScale } from './frame-governor.ts';
import { createGpuSync } from './gpu-profile.ts';
import { rememberSlowGpu } from './gl-context.ts';
import { VIEWPOINTS } from '../city/viewpoints.ts';
import { queryElement, resumeState } from './page-context.ts';
import { dayStateState } from '../weather/day-state.ts';
import { gl, isMobile, mustCompileInSequence, renderHeight, renderWidth, renderer, resizeRender } from '../render/webgl-renderer.ts';
import { compileScheduler, shaderQueueState } from '../render/shader-queue.ts';
import { frameCounters, gpuWeakness, qualityLevelState, updateScheduler } from './quality-level.ts';
import { detailTiles, tiles } from '../tiles/tile-streaming.ts';
import { setLeanMode, visibilityState } from '../tiles/visibility.ts';
import { jumpWhenReady, placePlayer, placementState, player } from '../player/placement.ts';
import { isWaterAt } from '../city/ground-height.ts';
import { isCarried } from '../player/air-modes.ts';
import { enterBoat } from '../player/boat-mode.ts';
import { updateHud } from '../ui/hud.ts';
import { citySound } from '../player/surroundings.ts';
import { renderFrame, renderFrameState } from '../render/render-frame.ts';
import { landmarkStreamer } from '../landmarks/landmark-lod.ts';
import type { TileJob } from '../tiles/tile-streaming.ts';
import type { SavedPlace } from '../ui/controls/saved-walk.ts';

interface EnterCityState {
  secondsAfterVeil: number;
  isWorldReady: boolean;
  savedPlace: SavedPlace | null;
  armBackButton: (() => void) | null;
  startHideButtons: (() => void) | null;
  startTileJobs: TileJob[];
  hasLandmarkMarks: number;
}

export const enterCityState: EnterCityState = {
  secondsAfterVeil: 0,
  isWorldReady: false,
  savedPlace: null,
  armBackButton: null,
  startHideButtons: null,
  startTileJobs: [],
  hasLandmarkMarks: 0,
};

export let snapshotCanvasOptions: CanvasRenderingContext2DSettings;

export function hideCanvasUntilReady() {
  snapshotCanvasOptions = {
    willReadFrequently: mustCompileInSequence,
  };
  mustCompileInSequence && (queryElement('#c').style.display = 'none');
}

export const hiddenFrameSamples: number[][] & { w?: () => number } = [];

/** меряет кадр под заставкой, медленной видеокарте снижает нагрузку */
export const sampleHiddenFrame = () => {
  const syncGpu = (hiddenFrameSamples.w ||= createGpuSync(renderer));
  syncGpu();
  const startedAt = syncGpu();
  renderFrame(0);
  const cpuDuration = performance.now() - startedAt;
  hiddenFrameSamples.push([syncGpu() - startedAt, cpuDuration]);
  if (hiddenFrameSamples.length < 6) {
    return;
  }
  const [frameDuration, cpuPart] = hiddenFrameSamples.sort((a, b) => a[0] - b[0])[1];
  const isSlow = frameDuration > 60 && frameDuration - cpuPart > 40;
  reportStage('hid-' + Math.round(frameDuration) + '-' + Math.round(cpuPart));
  if (isSlow) {
    gl.lowG = gl.slowG = true;
    setLeanMode(true);
    qualityLevelState.frameGovernor!.reset();
    qualityLevelState.resolutionScale = initialResolutionScale(isMobile, 0, gpuWeakness());
    visibilityState[3] = -1;
    resizeRender();
    rememberSlowGpu(1);
  } else if (gl.lowG && frameDuration < 18) {
    rememberSlowGpu(0);
  }
};

export let isVeilUp = true;

export const liftVeil = () => {
  if (!isVeilUp) {
    return;
  }
  isVeilUp = false;
  quality.go = true;
  if (gl.lowG) {
    qualityLevelState.frameGovernor?.reset();
  }
  enterCityState.secondsAfterVeil = 3;
  updateScheduler.fresh();
  renderFrameState.framesSinceReset = 0;
  renderFrameState.shouldSnapFov = 1;
  const hero = queryElement('#hero');
  requestAnimationFrame(() =>
    requestAnimationFrame(() => {
      hero.classList.add('off');
      if (compileScheduler) {
        compileScheduler.gone();
      }
      setTimeout(() => {
        hero.remove();
        shaderQueueState.nextSequentialCompileAt = performance.now() + 400;
      }, 1100);
    }),
  );
};

let snapshotFrames = 0;

let snapshotFadeMs = 900;

export const coverBriefly = () => (frameCounters.fps && frameCounters.fps < 24 ? coverWithSnapshot(110, 1) : coverWithSnapshot(220, 2));

export function coverWithSnapshot(fadeMs = 900, frames = 3) {
  if (isVeilUp) {
    return;
  }
  snapshotFadeMs = fadeMs;
  const snapshot = queryElement<HTMLCanvasElement>('#snap');
  if (placementState.playerMode != 'sub') {
    renderFrame(0);
    snapshot.width = renderWidth;
    snapshot.height = renderHeight;
    snapshot.getContext('2d', snapshotCanvasOptions)!.drawImage(queryElement<HTMLCanvasElement>('#c'), 0, 0);
    snapshot.style.transition = 'none';
    snapshot.style.opacity = 1 as unknown as string;
    snapshotFrames = frames;
    renderFrameState.framesSinceReset = 0;
  }
}

export const stepSnapshot = () => {
  if (snapshotFrames > 0 && --snapshotFrames == 0) {
    const snapshot = queryElement<HTMLCanvasElement>('#snap');
    snapshot.style.transition = `opacity ${snapshotFadeMs}ms`;
    snapshot.style.opacity = 0 as unknown as string;
  }
};

export let isContextLost = false;

/** сохраняет место и режим на случай перезагрузки страницы */
export const saveResumeState = () => {
  if (race.enabled) return;
  if (!(!hooks.allows('return') || !placementState.hasEntered || placementState.pendingJump || placementState.playerMode == 'intro')) {
    try {
      sessionStorage.setItem(
        'spbre',
        JSON.stringify({
          x: player.x,
          y: player.y,
          a: (player.yaw * 180) / Math.PI,
          h: placementState.playerMode == 'fly' ? player.eyeHeight : 0,
          m: isCarried(placementState.playerMode) ? 'walk' : placementState.playerMode,
          t: dayStateState.timeOfDayKey,
          at: Date.now(),
          n: resumeState ? resumeState.n : 0,
          t0: resumeState ? resumeState.t0 : 0,
        }),
      );
    } catch {}
  }
};

export function watchPageLifecycle() {
  queryElement('#c').addEventListener('webglcontextlost', () => {
    isContextLost = true;
    saveResumeState();
    if (citySound) {
      citySound.sleep();
    }
    const lostPanel = queryElement('#lost');
    const reloadPage = () => leaveQuietly(() => location.reload());
    lostPanel.querySelector('button')!.onclick = () => {
      try {
        const savedState = JSON.parse(sessionStorage.getItem('spbre')!);
        savedState.n = 0;
        sessionStorage.setItem('spbre', JSON.stringify(savedState));
      } catch {}
      reloadPage();
    };
    if (resumeState && Date.now() - resumeState.t0 < 180000 && resumeState.n > 1) {
      return lostPanel.classList.add('on');
    }
    if (document.hidden) {
      document.addEventListener('visibilitychange', () => document.hidden || reloadPage());
    } else {
      setTimeout(reloadPage, 300);
    }
    setTimeout(() => lostPanel.classList.add('on'), 2500);
  });
  addEventListener('pagehide', () => {
    if (!isContextLost) {
      try {
        sessionStorage.removeItem('spbre');
      } catch {}
    }
  });
  document.addEventListener('visibilitychange', () => {
    if (!(!citySound || !placementState.hasEntered)) {
      if (document.hidden) {
        citySound.sleep();
      } else {
        citySound.wake();
      }
    }
  });
  for (const eventName of ['pointerup', 'touchend', 'keydown']) {
    addEventListener(eventName, () => placementState.hasEntered && citySound && citySound.start(), true);
  }
}

export const restoreAfterReload = () => {
  const savedState = resumeState!;
  enterCity();
  placementState.playerMode = 'walk';
  placePlayer(savedState.x, savedState.y, savedState.a, savedState.h || undefined);
  if (savedState.m == 'boat' && isWaterAt(savedState.x, savedState.y)) {
    enterBoat([savedState.x, savedState.y, (savedState.a * Math.PI) / 180]);
  }
  updateHud();
};

/** закрывает заставку, включает звук и ставит игрока */
export function enterCity(shouldGoToStart?: boolean) {
  citySound.start();
  if (!placementState.hasEntered) {
    placementState.hasEntered = true;
    if (enterCityState.startHideButtons) {
      enterCityState.startHideButtons();
    }
    if (compileScheduler) {
      compileScheduler.tap();
    }
    enterCityState.armBackButton?.();
    queryElement('#start').classList.add('off');
    document.body.classList.add('play');
    if (shouldGoToStart) {
      const startViewpoint = VIEWPOINTS[0];
      jumpWhenReady(startViewpoint[1], startViewpoint[2], () => {
        placementState.playerMode = 'walk';
        placePlayer(startViewpoint[1], startViewpoint[2], startViewpoint[3]);
        updateHud();
      });
      if (isMobile && placementState.pendingJump) {
        placementState.pendingJump.isQuick = 1 as unknown as boolean;
      }
    }
    updateHud();
  }
}

export const showLoadingProgress = (progress: number, message?: string) => {
  queryElement('#bar').style.width = progress * 100 + '%';
  if (message && queryElement('#st').textContent != message) {
    queryElement('#st').textContent = message;
  }
};

/** считает готовые плитки, шейдеры и памятники для полосы загрузки */
export const updateLoadingProgress = () => {
  const neededCount = enterCityState.startTileJobs.length;
  const arrivedCount = enterCityState.startTileJobs.filter(([tileIndex, tileKind]) =>
    (tileKind ? detailTiles : tiles).has(tileIndex),
  ).length;
  const programs = renderer.info.programs!.slice(0, mustCompileInSequence ? 0 : 11);
  const readyProgramCount = programs.filter((program) => (program as unknown as { isReady(): boolean }).isReady()).length;
  const landmarkPart = landmarkStreamer || enterCityState.hasLandmarkMarks ? 1 : 0;
  showLoadingProgress(
    0.55 + (0.43 * (arrivedCount + readyProgramCount + landmarkPart * 2)) / (neededCount + programs.length + 2),
    arrivedCount < neededCount || !neededCount
      ? `\u0421\u0442\u0440\u043E\u044E \u043A\u0432\u0430\u0440\u0442\u0430\u043B\u044B: ${arrivedCount} \u0438\u0437 ${neededCount || '…'}`
      : landmarkPart
        ? `\u0421\u0442\u0440\u043E\u044E \u043A\u0432\u0430\u0440\u0442\u0430\u043B\u044B: \u043A\u0440\u0430\u0441\u043A\u0438, ${readyProgramCount} \u0438\u0437 ${programs.length}`
        : 'Строю кварталы: дворцы',
  );
};
