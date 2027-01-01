import { discardSamples, isMostly30, pushLimited, sumOf } from './frame-samples.ts';
import { isResolutionAuto, mayResize, setStep } from './quality-control.ts';
import { mobileResolutionSteps, MOBILE_START_STEP, pixelLoad } from './quality-steps.ts';
import { workMs } from './work-time.ts';
import type { Governor } from './governor-state.ts';

/** самая резкая ступень, на которой кадр уложится в targetMs */
const stepForWork = (governor: Governor, totalMs: number, targetMs: number) => {
  const { quality } = governor;
  let stepIndex = 1;
  for (
    ;
    stepIndex < quality.step &&
    totalMs * (0.2 + (0.8 * pixelLoad(governor, 0, stepIndex)) / pixelLoad(governor, 0, quality.step)) > targetMs;
  ) {
    stepIndex++;
  }
  return stepIndex;
};

const forgetSlowSteps = (phone: Governor['phone']) => {
  phone.relapses = phone.failedTrials = 0;
  phone.slowStep = null;
  phone.stepFloor = 1;
};

/** экран снова быстрее 30: возвращается к обычным правилам */
const leaveCap30 = (governor: Governor) => {
  const { cadence, quality, phone, phone30 } = governor;
  quality.isCapped30 = phone30.recoverWindows = phone30.slowWindows = 0;
  cadence.reset();
  phone.trial = phone.returnStep = null;
  phone.trialsWon = 0;
  forgetSlowSteps(phone);
  const totalMs = workMs(governor);
  let { step } = quality;
  if (totalMs > 13) {
    for (
      ;
      step < MOBILE_START_STEP && totalMs * (0.2 + (0.8 * pixelLoad(governor, 0, step)) / pixelLoad(governor, 0, quality.step)) > 13;
    ) {
      step++;
    }
  }
  setStep(governor, step, 300);
};

/** подбирает чёткость под 30 кадров в секунду */
const fitStepTo30 = (governor: Governor, average: number, is30: boolean, isBusy: boolean) => {
  const { quality, phone30 } = governor;
  const totalMs = workMs(governor);
  if (!isBusy && (average > 38 || totalMs > 26)) {
    if (++phone30.overloadedWindows > 3 && quality.step < mobileResolutionSteps.length - 1) {
      phone30.overloadedWindows = 0;
      setStep(governor, quality.step + 1, 500);
    }
    return;
  }
  phone30.overloadedWindows = 0;
  const hasSettled = performance.now() - quality.changedAt > (quality.step < MOBILE_START_STEP ? 6000 : 1500);
  if (is30 && totalMs && quality.step > 1 && hasSettled) {
    const targetStep = stepForWork(governor, totalMs, 20);
    if (targetStep < quality.step && mayResize(governor)) {
      setStep(governor, targetStep, 500);
    }
  }
};

/** экран уже на 30 кадрах; false, если дальше нужны обычные правила */
const keepCap30 = (governor: Governor, average: number, is30: boolean, isBusy: boolean) => {
  const { cadence, samples, quality, phone, phone30 } = governor;
  if (average < 25) {
    if (++phone30.recoverWindows > 1) {
      leaveCap30(governor);
    }
    return !!quality.isCapped30;
  }
  if (phone30.cadencePhase == 2) {
    phone30.cadencePhase = 3;
    if (cadence.who == 60) {
      quality.isCapped30 = phone30.slowWindows = 0;
      forgetSlowSteps(phone);
      discardSamples(governor, 300);
      return false;
    }
    cadence.who = 30;
  }
  if (!phone30.cadencePhase && !isBusy && samples.smoothSince && performance.now() - samples.smoothSince > 40000) {
    phone30.cadencePhase = 2;
    cadence.start(6);
    return true;
  }
  phone30.recoverWindows = 0;
  fitStepTo30(governor, average, is30, isBusy);
  return true;
};

/** ровно 30 кадров: проверяет пробными кадрами, что это предел экрана, а не нехватка сил */
const detectCap30 = (governor: Governor) => {
  const { host, cadence, quality, phone, phone30 } = governor;
  if (!phone30.slowWindows++) {
    phone30.stepBefore = quality.step;
    phone30.ecoBefore = quality.economyLevel;
  }
  if (cadence.who == 60) {
    return false;
  }
  if (phone30.slowWindows < 2) {
    return true;
  }
  if (cadence.who != 30) {
    cadence.start();
    return true;
  }
  if (!(phone30.stepBefore < quality.step && !mayResize(governor))) {
    phone30.cadencePhase = 0;
    quality.isCapped30 = 1;
    phone30.recoverWindows = phone30.overloadedWindows = 0;
    phone.trial = phone.returnStep = null;
    if (quality.economyLevel > phone30.ecoBefore) {
      quality.economyLevel = phone30.ecoBefore;
      host.economyLevel(quality.economyLevel);
    }
    setStep(governor, Math.min(quality.step, phone30.stepBefore), 500);
  }
  return true;
};

/** телефон с экраном на 30 кадров в секунду; true, если остальные правила сейчас не нужны */
export const adaptPhone30 = (governor: Governor, frameMs: number, isBusy: boolean) => {
  const { host, cadence, quality, phone30 } = governor;
  if (quality.isHalfRate || host.qualityLevel() || !isResolutionAuto()) {
    phone30.slowWindows = quality.isCapped30 = 0;
    phone30.window.length = 0;
    return false;
  }
  if (frameMs < 120) {
    pushLimited(phone30.window, frameMs, 200);
  }
  const sum = sumOf(phone30.window);
  if (sum < 1000) {
    return !!quality.isCapped30 || (phone30.slowWindows > 0 && cadence.who != 60);
  }
  const average = sum / phone30.window.length;
  const is30 = isMostly30(phone30.window, 0.85);
  phone30.window.length = 0;
  if (quality.isCapped30) {
    return keepCap30(governor, average, is30, isBusy);
  }
  if (is30) {
    return detectCap30(governor);
  }
  phone30.slowWindows = 0;
  cadence.reset();
  return false;
};
