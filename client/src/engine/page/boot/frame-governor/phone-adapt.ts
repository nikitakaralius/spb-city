import { discardSamples, pushLimited, sumOf } from './frame-samples.ts';
import { isResolutionAuto, isWeakDevice, mayResize, setEco, setHalfRate, setStep } from './quality-control.ts';
import { mobileResolutionSteps, MOBILE_START_STEP, pixelLoad } from './quality-steps.ts';
import type { FrameWindow } from './frame-window.ts';
import type { Governor, PhoneTrial } from './governor-state.ts';

const LAST_STEP = mobileResolutionSteps.length - 1;

/** телефон показывает каждый второй кадр */
const adaptHalfRate = (governor: Governor, frameMs: number, gpuMs: number, cpuMs: number) => {
  const { host, samples, quality, phone } = governor;
  if (frameMs > 41) {
    samples.goodWindows = 0;
    if (++samples.badWindows > 2) {
      if (isWeakDevice(host)) {
        if (isResolutionAuto() && quality.step < LAST_STEP) {
          phone.halfRateFloor = quality.step + 1;
          setStep(governor, quality.step + 1, 700);
        }
      } else if (quality.economyLevel < 2) {
        setEco(governor, quality.economyLevel + 1);
      }
    }
    return;
  }
  samples.badWindows = 0;
  samples.goodWindows++;
  const isFastEnough = !host.slow?.() && cpuMs < 10 && (!gpuMs || gpuMs < 20);
  if (isFastEnough && performance.now() - quality.halfRateSince > (quality.halfRateExits < 3 ? 25000 : 60000)) {
    quality.halfRateExits++;
    setHalfRate(governor, 0);
    setStep(governor, isResolutionAuto() ? Math.max(quality.step, phone.stepBeforeHalf) : quality.step, 900);
    return;
  }
  if (isResolutionAuto() && quality.step > Math.max(MOBILE_START_STEP, phone.halfRateFloor) && samples.goodWindows > 8) {
    setStep(governor, quality.step - 1, 600);
  }
};

/** проверяет, помогло ли последнее упрощение, и откатывает бесполезное; true, если откатил */
const judgeTrial = (governor: Governor, trial: PhoneTrial, frameMs: number) => {
  const { quality, phone } = governor;
  if (frameMs > 18.4 && frameMs > trial.frameMs * (trial.economyLevel ? 0.97 : 0.9)) {
    if (trial.economyLevel) {
      phone.ecoTrials = 2;
      setEco(governor, trial.economyLevel - 1);
      return true;
    }
    phone.trialFailedAt = performance.now();
    phone.trialsWon++;
    if (frameMs > 40) {
      phone.returnStep = trial.step!;
      phone.returnCount = 0;
    } else {
      setStep(governor, trial.step!, 700);
    }
    return true;
  }
  if (!trial.economyLevel && ++phone.failedTrials > 2) {
    phone.stepFloor = quality.step;
  }
  return false;
};

/** на более резкой ступени опять медленно: возвращается на гладкую и запоминает, что резче нельзя */
const relapse = (governor: Governor, isLoading: boolean) => {
  const { quality, phone } = governor;
  if (isLoading) {
    phone.relapsesByStep[quality.step] = (phone.relapsesByStep[quality.step] || 0) + 1;
    if (phone.relapsesByStep[quality.step] > 1) {
      phone.stepFloor = Math.max(phone.stepFloor, quality.step + 1);
    }
  } else {
    phone.relapses++;
    phone.stepFloor = phone.relapses > 1 ? phone.slowStep! : Math.min(phone.slowStep!, quality.step + 1);
  }
  setStep(governor, Math.min(phone.slowStep!, isLoading ? quality.step + 2 : phone.slowStep!), 700);
};

/** медленно второе окно подряд: по очереди пробует чёткость, экономию и половинную частоту */
const adaptToSlowFrames = (governor: Governor, frameMs: number, gpuMs: number, cpuMs: number) => {
  const { samples, quality, phone } = governor;
  const time = performance.now();
  const isLoading = time - phone.loadingAt < 1500;
  samples.goodWindows = 0;
  phone.averageSlow += (frameMs - phone.averageSlow) / ++samples.badWindows;
  if (samples.badWindows < (isLoading ? 4 : 2)) {
    return;
  }
  frameMs = phone.averageSlow;
  if (isResolutionAuto() && phone.slowStep !== null && quality.step < phone.slowStep) {
    relapse(governor, isLoading);
    return;
  }
  if (
    isResolutionAuto() &&
    quality.step < LAST_STEP &&
    phone.trialsWon < 2 &&
    time - phone.trialFailedAt > 60000 &&
    (gpuMs ? gpuMs > frameMs * 0.6 : cpuMs < frameMs * 0.55)
  ) {
    phone.slowStep = null;
    phone.trial = {
      step: quality.step,
      frameMs,
      totalMs: 0,
      windows: 0,
    };
    return setStep(governor, Math.min(LAST_STEP, quality.step + 2), 700);
  }
  if (!quality.economyLevel && phone.ecoTrials < 2) {
    phone.ecoTrials++;
    phone.trial = {
      economyLevel: 1,
      frameMs,
      totalMs: 0,
      windows: 0,
    };
    return setEco(governor, 1);
  }
  if (frameMs > 23.8 && time - phone.halfCheckedAt > 15000) {
    if (++phone.heavyWindows >= (isLoading ? 10 : 5)) {
      phone.heavyWindows = 0;
      phone.stepBeforeHalf = quality.step;
      setHalfRate(governor, 1);
      discardSamples(governor, 900);
    }
  } else {
    phone.heavyWindows = 0;
  }
};

/** несколько гладких окон подряд: возвращает эффекты и добавляет чёткость */
const sharpenWhenSmooth = (governor: Governor, frameMs: number, gpuMs: number) => {
  const { samples, quality, phone } = governor;
  const time = performance.now();
  samples.goodWindows++;
  if (time - quality.changedAt > 30000 && (phone.slowStep === null || quality.step < phone.slowStep)) {
    phone.slowStep = quality.step;
  }
  if (quality.economyLevel) {
    if (samples.goodWindows > 10) {
      setEco(governor, quality.economyLevel - 1);
    }
    return;
  }
  if (
    isResolutionAuto() &&
    quality.step > phone.stepFloor &&
    samples.goodWindows > (phone.relapses || phone.failedTrials ? 14 : 3) &&
    (!gpuMs || (gpuMs * pixelLoad(governor, 0, quality.step - 1)) / pixelLoad(governor, 0, quality.step) < 12)
  ) {
    if (phone.slowStep === null || quality.step > phone.slowStep) {
      phone.slowStep = quality.step;
    }
    setStep(governor, quality.step - 1, 600);
  }
};

/** решение по окну кадров на телефоне с минимальным уровнем */
export const adaptPhone = (governor: Governor, { mean, gpuMs, cpuMs, slowShare }: FrameWindow) => {
  const { samples, quality, phone } = governor;
  if (quality.isHalfRate) {
    adaptHalfRate(governor, mean, gpuMs, cpuMs);
    return;
  }
  let frameMs = mean;
  const { trial } = phone;
  if (trial) {
    trial.totalMs += frameMs;
    if (++trial.windows < (phone.trialsWon ? 4 : 2)) {
      return;
    }
    frameMs = trial.totalMs / trial.windows;
    phone.trial = null;
    if (judgeTrial(governor, trial, frameMs)) {
      return;
    }
  }
  if (phone.returnStep !== null && frameMs < 23.8 && ++phone.returnCount > 2) {
    const back = phone.returnStep;
    phone.returnStep = null;
    return setStep(governor, back, 700);
  }
  if (frameMs > 18.9) {
    adaptToSlowFrames(governor, frameMs, gpuMs, cpuMs);
    return;
  }
  samples.badWindows = phone.heavyWindows = phone.averageSlow = 0;
  if (frameMs >= 18.4 || slowShare > 0.15) {
    samples.goodWindows = 0;
    return;
  }
  if (performance.now() - samples.stallAt >= 4000) {
    sharpenWhenSmooth(governor, frameMs, gpuMs);
  }
};

/** добавляет или убирает чёткость, пока телефон подгружает город */
export const adaptPhoneWhileLoading = (governor: Governor, frameMs: number) => {
  const { host, samples, quality, phone } = governor;
  if (phone.trial || quality.isHalfRate || quality.economyLevel || !isResolutionAuto() || host.qualityLevel()) {
    return;
  }
  pushLimited(phone.busySamples, frameMs, 200);
  const sum = sumOf(phone.busySamples);
  if (sum < 1000) {
    return;
  }
  const count = phone.busySamples.length;
  const average = sum / count;
  const slowShare = phone.busySamples.filter((ms: number) => ms > 24).length / count;
  phone.busySamples.length = 0;
  if (phone.slowStep !== null && quality.step < phone.slowStep && average > 20) {
    if (++phone.slowStreak > 1) {
      phone.slowStreak = 0;
      phone.relapsedAt = performance.now();
      phone.relapsesByStep[quality.step] = (phone.relapsesByStep[quality.step] || 0) + 1;
      if (phone.relapsesByStep[quality.step] > 1) {
        phone.stepFloor = Math.max(phone.stepFloor, quality.step + 1);
      }
      setStep(governor, Math.min(phone.slowStep, quality.step + 2), 700);
    }
    return;
  }
  phone.slowStreak = 0;
  if (average > 18.4 || slowShare > 0.12 || performance.now() - samples.stallAt < 4000) {
    phone.busySlowCount = 0;
    return;
  }
  if (!(
    ++phone.busySlowCount < (phone.relapses ? 10 : 4) ||
    quality.step <= phone.stepFloor ||
    performance.now() - phone.relapsedAt < 15000 ||
    !mayResize(governor)
  )) {
    if (phone.slowStep === null || quality.step > phone.slowStep) {
      phone.slowStep = quality.step;
    }
    setStep(governor, quality.step - 1, 600);
  }
};
