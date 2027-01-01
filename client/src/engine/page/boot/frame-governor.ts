import { feedCadence } from './frame-governor/desktop-30.ts';
import { adaptDesktopWhileLoading } from './frame-governor/desktop-loading.ts';
import { clearWindow, discardSamples, gpuMedian, median, pushLimited } from './frame-governor/frame-samples.ts';
import { closeWindow, collectFrame, summarizeWindow, trackHitches } from './frame-governor/frame-window.ts';
import { createGovernorState, forgetDesktopDecisions, forgetPhoneDecisions, LONG_AGO } from './frame-governor/governor-state.ts';
import { createGpuTimer } from './frame-governor/gpu-timer.ts';
import { adaptLevel, retryWhenStuck } from './frame-governor/level-adapt.ts';
import { adaptPhone30 } from './frame-governor/phone-30.ts';
import { adaptPhone, adaptPhoneWhileLoading } from './frame-governor/phone-adapt.ts';
import { applyPlannedStart, planStartWithoutTimer, probeStartLevel } from './frame-governor/planned-start.ts';
import { isResolutionAuto, isWeakDevice, setHalfRate, setStep, startStep } from './frame-governor/quality-control.ts';
import { MOBILE_SLOW_STEP } from './frame-governor/quality-steps.ts';
import type { Governor, GovernorHost } from './frame-governor/governor-state.ts';

export { initialResolutionScale } from './frame-governor/quality-steps.ts';

const isFixedQuality = !!new URLSearchParams(location.search).get('fix');

const watchBattery = (quality: Governor['quality']) => {
  navigator
    .getBattery?.()
    .then((battery) => {
      const updateBattery = () => (quality.isOnBattery = !battery.charging);
      updateBattery();
      battery.addEventListener('chargingchange', updateBattery);
    })
    .catch(() => {});
};

/** на экране 90 Гц кадр через один длится 22 мс: если работы на нём мало, это не перегрузка */
const ignoreSkippedRefresh = ({ host, samples }: Governor, frameMs: number) => {
  if (frameMs > 19 && frameMs < 25.5 && host.hz90?.()) {
    const gpuMs = gpuMedian(samples);
    if (gpuMs && Math.max(gpuMs, median(samples.cpu)) < 15) {
      return 16.7;
    }
  }
  return frameMs;
};

/** город подгружается, в первые секунды после входа или смены уровня */
const isCityLoading = ({ host, quality }: Governor) => {
  const runningMs = performance.now() - quality.runningSince;
  return (host.queue() && runningMs < 20000) || (host.build() && runningMs < 14000);
};

/** видеокарта измеряется отдельно, поэтому загрузка не мешает судить о кадре */
const canJudgeWhileLoading = ({ host, hasGpuTimer, quality }: Governor) =>
  hasGpuTimer && !host.qualityLevel() && quality.isAuto && host.ready() && !host.build() && performance.now() - quality.runningSince > 1500;

/** особые случаи телефона до обычных правил; true, если кадр уже разобран */
const handlePhoneFrame = (governor: Governor, frameMs: number, isLoading: boolean) => {
  const { host, samples, quality, phone } = governor;
  if (host.build() || host.queue() || (host.load && host.load())) {
    phone.loadingAt = performance.now();
  }
  const isHandled30 = adaptPhone30(governor, frameMs, isLoading);
  if (isLoading) {
    if (!isHandled30) {
      adaptPhoneWhileLoading(governor, frameMs);
    }
    clearWindow(samples);
    samples.gpu.length = samples.hitchMs = samples.hitchCount = 0;
    samples.ignoreUntil = performance.now() + 1200;
    return true;
  }
  if (samples.hitchMs > 800 && samples.hitchCount > 2 && !host.qualityLevel() && quality.step < MOBILE_SLOW_STEP && isResolutionAuto()) {
    samples.hitchMs = samples.hitchCount = phone.returnCount = 0;
    phone.slowStep = phone.trial = null;
    phone.returnStep = quality.step;
    setStep(governor, MOBILE_SLOW_STEP, 500);
    return true;
  }
  if (!host.qualityLevel() && quality.step >= MOBILE_SLOW_STEP && host.queue()) {
    clearWindow(samples);
    samples.gpu.length = 0;
    samples.ignoreUntil = performance.now() + 1200;
    return true;
  }
  if (isHandled30) {
    clearWindow(samples);
  }
  return isHandled30;
};

/** решение по накопленному окну кадров */
const adaptToWindow = (governor: Governor, isLoading: boolean) => {
  const { host, isMobile, samples } = governor;
  const frameWindow = summarizeWindow(governor);
  retryWhenStuck(governor, frameWindow);
  closeWindow(samples, frameWindow.frameMedian);
  if (isMobile && !host.qualityLevel()) {
    adaptPhone(governor, frameWindow);
  } else {
    adaptLevel(governor, frameWindow, isLoading);
  }
};

const stepGovernor = (governor: Governor, measuredMs: number, isActive: boolean) => {
  const { isMobile, cadence, samples, quality, desktop, phone } = governor;
  const frameMs = ignoreSkippedRefresh(governor, measuredMs);
  if (isMobile && !document.hidden) {
    trackHitches(governor, frameMs, isActive);
  }
  if (!isActive || document.hidden || frameMs > 1200 || isFixedQuality) {
    samples.smoothSince = 0;
    cadence.stop();
    return;
  }
  if (feedCadence(governor, frameMs)) {
    return;
  }
  samples.smoothSince ||= performance.now();
  phone.halfCheckedAt ||= performance.now();
  pushLimited(samples.recent, frameMs, 24);
  quality.runningSince ||= performance.now();
  if (applyPlannedStart(governor)) {
    return;
  }
  const isLoading = isCityLoading(governor);
  if (isMobile && handlePhoneFrame(governor, frameMs, isLoading)) {
    return;
  }
  if (isLoading && !canJudgeWhileLoading(governor)) {
    adaptDesktopWhileLoading(governor, frameMs);
    return;
  }
  if (desktop.wasBusy) {
    desktop.wasBusy = false;
    samples.busy.length = samples.gpu.length = 0;
  }
  if (collectFrame(samples, frameMs)) {
    adaptToWindow(governor, isLoading);
  }
};

const resetGovernor = (governor: Governor) => {
  const { host, cadence, quality, desktop } = governor;
  forgetPhoneDecisions(governor);
  quality.isCapped30 = desktop.hasRestoredAt30 = 0;
  cadence.reset();
  desktop.revertedAt = LONG_AGO;
  desktop.stuckRetries = 0;
  desktop.trial = desktop.previousSetup = null;
  desktop.recoveries = quality.economyLevel = 0;
  quality.step = startStep(governor);
  if (quality.isHalfRate) {
    setHalfRate(governor, 0);
  }
  quality.halfRateExits = 0;
  if (isWeakDevice(host)) {
    setHalfRate(governor, 1);
  }
  quality.runningSince = performance.now();
  quality.isStuck = false;
  discardSamples(governor, 1200);
};

/** по времени кадра меняет уровень, чёткость и экономию */
export type FrameGovernor = ReturnType<typeof createFrameGovernor>;

export function createFrameGovernor(host: GovernorHost) {
  const governor = createGovernorState(host);
  const { cadence, isMobile, probe, quality, samples } = governor;
  const gpuTimer = host.timer && createGpuTimer(host.timer, samples.gpu);
  planStartWithoutTimer(governor);
  watchBattery(quality);
  return {
    get skip() {
      return cadence.on;
    },
    get state() {
      return {
        isHalfRate: quality.isHalfRate,
        isCapped30: quality.isCapped30,
        cadenceFps: cadence.who,
        on: quality.isAuto,
        cap: quality.levelLimit,
        resolutionStep: quality.step,
        economyLevel: quality.economyLevel,
        stuck: quality.isStuck,
        isOnBattery: quality.isOnBattery,
        gpu: gpuMedian(samples),
        cpu: median(samples.cpu),
        lastMedianMs: samples.lastMedianMs,
        probeState: probe.state,
        recentMedianMs: median(samples.recent),
      };
    },
    get on() {
      return quality.isAuto;
    },
    get resolutionStep() {
      return quality.step;
    },
    set(isOn: boolean) {
      quality.isAuto = isOn;
      forgetDesktopDecisions(governor);
    },
    reset: () => resetGovernor(governor),
    begin(isForced?: boolean) {
      probe.beginAt = performance.now();
      if (gpuTimer && (!isFixedQuality || isForced)) {
        gpuTimer.begin();
      }
    },
    end() {
      pushLimited(samples.submit, performance.now() - probe.beginAt, 24);
      if (gpuTimer) {
        gpuTimer.end();
      }
    },
    probe() {
      if (!quality.isAuto || probe.state > 1 || !gpuTimer || isMobile || isFixedQuality || quality.isOnBattery) {
        return false;
      }
      return probeStartLevel(governor, gpuTimer);
    },
    work(ms: number) {
      pushLimited(samples.cpu, ms, 30);
    },
    step: (frameMs: number, isActive: boolean) => stepGovernor(governor, frameMs, isActive),
  };
}
