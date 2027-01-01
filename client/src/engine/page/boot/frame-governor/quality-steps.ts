import type { Governor } from './governor-state.ts';

/** во сколько раз уровень качества дороже минимального для видеокарты и процессора */
const gpuCostByLevel = [1, 2.1, 2.3, 3];

const cpuCostByLevel = [1, 1.45, 1.7, 1.9];

/** доли чёткости для каждого уровня качества */
const resolutionSteps = [
  [1, 0.85, 0.7, 0.58],
  [1, 0.87, 0.75],
  [1, 0.87, 0.75],
  [1, 0.87],
];

/** ступени чёткости телефона, от самой резкой */
export const mobileResolutionSteps = [1.143, 1, 0.93, 0.86, 0.79, 0.72, 0.66, 0.6, 0.55, 0.5];

export const MOBILE_START_STEP = 5;

export const MOBILE_SLOW_STEP = 7;

export const resolutionStepsFor = (isMobile: boolean) => (isMobile ? [mobileResolutionSteps, ...resolutionSteps.slice(1)] : resolutionSteps);

/** чёткость до первых замеров */
export const initialResolutionScale = (isMobile: boolean, hasUserResolution: number, slowness: number) =>
  isMobile && !hasUserResolution
    ? mobileResolutionSteps[slowness > 1 ? mobileResolutionSteps.length - 1 : slowness ? MOBILE_SLOW_STEP : MOBILE_START_STEP]
    : 1;

/** выше какого уровня подниматься нельзя */
export const effectiveLimit = ({ isMobile, quality }: Governor) =>
  Math.min(quality.levelLimit, isMobile ? 0 : quality.isOnBattery ? 1 : 3);

export const gpuBudget = ({ isMobile, quality }: Governor) => (isMobile ? 6 : quality.isOnBattery ? 8 : 12.5);

export const cpuBudget = ({ quality }: Governor) => (quality.isOnBattery ? 8 : 12);

/** относительное число пикселей на уровне level при чёткости stepIndex */
export const pixelLoad = ({ host, resolutionSteps }: Governor, level: number, stepIndex: number) =>
  (Math.min(host.dpr(), host.resOf(level)) * resolutionSteps[level][stepIndex]) ** 2;

const estimateGpu = (governor: Governor, ms: number, level: number, stepIndex: number) => {
  const { host, quality } = governor;
  return (
    ((ms * gpuCostByLevel[level]) / gpuCostByLevel[host.qualityLevel()]) *
    (0.2 + ((0.8 * pixelLoad(governor, level, stepIndex)) / pixelLoad(governor, host.qualityLevel(), quality.step)) * 1)
  );
};

/** сколько процессор будет считать кадр на другом уровне */
export const estimateCpu = ({ host }: Governor, ms: number, level: number) => (ms * cpuCostByLevel[level]) / cpuCostByLevel[host.qualityLevel()];

/** самый высокий уровень и чёткость, которые потянут и видеокарта, и процессор */
export const pickUpgrade = (governor: Governor, gpuMs: number, cpuMs: number) => {
  const { host } = governor;
  for (let level = effectiveLimit(governor); level > host.qualityLevel(); level--) {
    if (estimateCpu(governor, cpuMs, level) < cpuBudget(governor)) {
      for (let stepIndex = 0; stepIndex < (level > 1 ? 2 : 1); stepIndex++) {
        if (estimateGpu(governor, gpuMs, level, stepIndex) < gpuBudget(governor)) {
          return [level, stepIndex];
        }
      }
    }
  }
  return null;
};
