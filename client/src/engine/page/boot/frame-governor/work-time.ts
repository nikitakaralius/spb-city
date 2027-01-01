import { gpuMedian, median } from './frame-samples.ts';
import type { Governor } from './governor-state.ts';

/** сколько на самом деле занимает кадр без ожидания экрана, 0 если неизвестно */
export const workMs = ({ hasGpuTimer, samples }: Governor) =>
  hasGpuTimer && samples.gpu.length > 5 ? Math.max(gpuMedian(samples), median(samples.cpu)) : 0;
