import { isUserChanged } from '../../ui/graphics-settings.ts';
import { discardSamples, median } from './frame-samples.ts';
import { MOBILE_SLOW_STEP, MOBILE_START_STEP } from './quality-steps.ts';
import type { Governor, GovernorHost } from './governor-state.ts';

/** чёткость выбирает регулятор, а не игрок */
export const isResolutionAuto = () => !isUserChanged('res');

export const isWeakDevice = (host: GovernorHost) => !!host.slow?.();

/** ступень чёткости, с которой начинает устройство */
export const startStep = ({ host, isMobile }: Governor) =>
  isMobile && !host.qualityLevel() && !isUserChanged('res')
    ? host.slow?.()
      ? MOBILE_SLOW_STEP
      : MOBILE_START_STEP
    : 0;

export const applyResolution = ({ host, resolutionSteps, quality }: Governor) => host.size(resolutionSteps[host.qualityLevel()][quality.step] ?? 1);

/** показывать каждый второй кадр */
export const setHalfRate = ({ host, quality }: Governor, isOn: number) => {
  quality.isHalfRate = isOn;
  quality.halfRateSince = performance.now();
  host.half(!!isOn);
};

/** меняет уровень качества и даёт картинке время устояться */
export const switchLevel = (governor: Governor, level: number, stepIndex: number) => {
  const { host, resolutionSteps, samples, quality } = governor;
  if (level > host.qualityLevel()) {
    samples.baselineMs = median(samples.recent) || 17;
  }
  host.level(level, undefined, resolutionSteps[level][stepIndex]);
  quality.step = stepIndex;
  quality.economyLevel = 0;
  quality.isStuck = false;
  quality.runningSince = performance.now();
  discardSamples(governor, level > 1 ? 2600 : 1800);
};

/** меняет чёткость на телефоне */
export const setStep = (governor: Governor, stepIndex: number, pauseMs: number) => {
  const { quality, phone } = governor;
  phone.busySamples.length = phone.busySlowCount = 0;
  if (stepIndex != quality.step) {
    quality.step = stepIndex;
    applyResolution(governor);
  }
  quality.changedAt = performance.now();
  discardSamples(governor, pauseMs);
};

export const setEco = (governor: Governor, level: number) => {
  const { host, quality } = governor;
  quality.economyLevel = level;
  host.economyLevel(level);
  discardSamples(governor, 700);
};

/** чёткость сейчас можно менять незаметно для игрока */
export const mayResize = ({ host, isMobile }: Governor) => !isMobile || !host.calm || host.calm();
