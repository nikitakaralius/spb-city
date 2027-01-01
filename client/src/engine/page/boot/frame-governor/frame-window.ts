import { gpuMedian, median, pushLimited, sumOf } from './frame-samples.ts';
import { applyResolution } from './quality-control.ts';
import type { FrameSamples, Governor } from './governor-state.ts';

/** игра на паузе или закрыта меню: незаконченные пробы и замеры не считаются */
const forgetInactiveFrames = (governor: Governor) => {
  const { samples, quality, phone } = governor;
  if (phone.trial) {
    if (!phone.trial.economyLevel) {
      quality.step = phone.trial.step!;
      applyResolution(governor);
    }
    phone.trial = null;
  }
  samples.window.length = samples.gpu.length = 0;
  samples.windowMs = samples.goodWindows = samples.badWindows = samples.hitchMs = samples.hitchCount = 0;
  samples.stallAt = performance.now();
};

/** запоминает рывки на телефоне */
/** итоги одного окна замеров, миллисекунды */
export interface FrameWindow {
  frameMedian: number;
  gpuMs: number;
  cpuMs: number;
  mean: number;
  slowShare: number;
}

export const trackHitches = (governor: Governor, frameMs: number, isActive: boolean) => {
  const { samples } = governor;
  if (isActive) {
    if (frameMs > 120) {
      samples.stallAt = performance.now();
      samples.goodWindows = 0;
    }
  } else {
    forgetInactiveFrames(governor);
  }
  if (frameMs > 100) {
    samples.hitchMs += frameMs;
    samples.hitchCount++;
  } else {
    samples.hitchMs = samples.hitchCount = 0;
  }
};

/** добавляет кадр в окно; true, когда окна хватает для решения */
export const collectFrame = (samples: FrameSamples, frameMs: number) => {
  pushLimited(samples.window, frameMs, 60);
  samples.windowMs += frameMs;
  if (performance.now() < samples.ignoreUntil && frameMs < 120) {
    samples.windowMs = 0;
    samples.window.length = 0;
    return false;
  }
  if ((samples.window.length < 40 && (samples.window.length < 10 || samples.windowMs < 900)) || samples.windowMs < 600) {
    return false;
  }
  return true;
};

/** кадры для среднего: редкие рывки его не портят */
const framesForMean = (window: number[], isMobile: boolean) => {
  const under100 = window.filter((ms: number) => ms < 100);
  const under45 = window.filter((ms: number) => ms < 45);
  const isPhoneMostlySmooth =
    isMobile && window.length - under45.length < 5 && under45.length > 20 && under45.filter((ms: number) => ms > 24).length < 3;
  if (isPhoneMostlySmooth) {
    return under45;
  }
  return under100.length > window.length * 0.8 ? under100 : window;
};

/** итог окна кадров */
export const summarizeWindow = (governor: Governor): FrameWindow => {
  const { isMobile, samples, quality } = governor;
  const { window } = samples;
  const frames = framesForMean(window, isMobile);
  return {
    frameMedian: median(window),
    gpuMs: gpuMedian(samples),
    cpuMs: median(samples.cpu),
    mean: sumOf(frames) / frames.length,
    slowShare: window.filter((ms: number) => ms > (quality.isHalfRate ? 44 : 24)).length / window.length,
  };
};

export const closeWindow = (samples: FrameSamples, frameMedian: number) => {
  samples.lastMedianMs = frameMedian;
  samples.lastWindow = samples.window.slice();
  samples.window.length = 0;
  samples.windowMs = 0;
};
