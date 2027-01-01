import { discardSamples } from './frame-samples.ts';
import { LONG_AGO } from './governor-state.ts';
import { applyResolution, switchLevel } from './quality-control.ts';
import { workMs } from './work-time.ts';
import type { Governor } from './governor-state.ts';

/** экран держит 30: экономить незачем, картинка снова самая резкая */
const enterCap30 = (governor: Governor) => {
  const { host, quality, desktop } = governor;
  if (desktop.hasRestoredAt30) {
    desktop.trial = null;
  } else {
    desktop.setupBefore30 = [quality.step, quality.economyLevel];
    desktop.trial = null;
    quality.step = 0;
    quality.economyLevel = 0;
    host.economyLevel(0);
    applyResolution(governor);
  }
  quality.isCapped30 = 1;
  desktop.slowCount = 0;
  discardSamples(governor, 500);
};

/** принимает пробный кадр; true, если кадр ушёл на пробу и больше ни на что не годится */
export const feedCadence = (governor: Governor, frameMs: number) => {
  const { isMobile, cadence } = governor;
  if (!cadence.on) {
    return false;
  }
  if (cadence.feed(frameMs)) {
    if (isMobile) {
      return true;
    }
    if (cadence.who == 30 && workMs(governor) > 26) {
      cadence.who = 60;
    }
    if (cadence.who == 30) {
      enterCap30(governor);
    } else {
      discardSamples(governor, cadence.who ? 300 : 1500);
    }
  }
  return true;
};

/** проверяет, помогло ли последнее упрощение, и откатывает бесполезное; true, если решение принято */
const judgeTrial = (governor: Governor, frameMs: number, isSteady30: boolean) => {
  const { host, quality, desktop } = governor;
  const previousTrial = desktop.trial;
  desktop.trial = null;
  const { isResolution, wasMostly30 } = previousTrial!;
  const isFaster = frameMs <= previousTrial!.frameMs * (isResolution && quality.step - previousTrial!.step! > 1 ? 0.87 : 0.93);
  if (frameMs <= 18.4 || isFaster) {
    return false;
  }
  if (isResolution) {
    quality.step = previousTrial!.step!;
    applyResolution(governor);
    desktop.revertedAt = performance.now();
  } else {
    quality.economyLevel = previousTrial!.economyLevel!;
    host.economyLevel(quality.economyLevel);
    if (isSteady30 && wasMostly30 && workMs(governor) < 26) {
      enterCap30(governor);
      return true;
    }
    quality.isStuck = true;
  }
  discardSamples(governor, 500);
  return true;
};

/** экран уже на 30 кадрах: следит, не ускорился ли он и хватает ли сил */
const keepCap30 = (governor: Governor, frameMs: number, gpuMs: number, cpuMs: number) => {
  const { host, cadence, quality, desktop } = governor;
  if (frameMs < 26) {
    quality.isCapped30 = 0;
    cadence.reset();
    discardSamples(governor, 300);
  } else if (frameMs > 38 && (desktop.slowCount += frameMs > 50 ? 2 : 1) > 3) {
    desktop.slowCount = 0;
    if (desktop.hasRestoredAt30 || (!desktop.setupBefore30[0] && !desktop.setupBefore30[1])) {
      quality.isCapped30 = 0;
      desktop.revertedAt = LONG_AGO;
      quality.isStuck = false;
    } else {
      desktop.hasRestoredAt30 = 1;
      quality.step = desktop.setupBefore30[0];
      quality.economyLevel = desktop.setupBefore30[1];
      host.economyLevel(quality.economyLevel);
      applyResolution(governor);
    }
    discardSamples(governor, 300);
  } else if (frameMs <= 38) {
    desktop.slowCount = 0;
    if (
      quality.isAuto &&
      !desktop.hasRestoredAt30 &&
      gpuMs &&
      gpuMs < 9 &&
      cpuMs < 12 &&
      host.qualityLevel() < quality.levelLimit &&
      !host.queue() &&
      !host.build()
    ) {
      if (++desktop.fastCount > 7) {
        desktop.fastCount = 0;
        switchLevel(governor, host.qualityLevel() + 1, 0);
      }
    } else {
      desktop.fastCount = 0;
    }
  }
};

/** решения для экрана с 30 кадрами в секунду; true, если остальные правила в этом окне не нужны */
export const adaptDesktop30 = (governor: Governor, frameMs: number, gpuMs: number, cpuMs: number, isSteady30: boolean) => {
  const { cadence, quality, desktop } = governor;
  if (quality.isCapped30) {
    keepCap30(governor, frameMs, gpuMs, cpuMs);
    return true;
  }
  if (desktop.trial && judgeTrial(governor, frameMs, isSteady30)) {
    return true;
  }
  if (frameMs > 29 && frameMs < 38 && isSteady30 && cadence.who != 60 && !quality.isHalfRate) {
    if (cadence.who == 30) {
      enterCap30(governor);
    } else {
      cadence.start();
    }
    return true;
  }
  return false;
};
