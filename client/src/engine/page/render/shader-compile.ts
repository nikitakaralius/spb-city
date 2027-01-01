import { quality } from '../boot/quality.ts';
import type { ShaderArgs, ShaderTicket } from './shader-queue.ts';

/** решает, какой шейдер и когда компилировать без рывков */
interface CompileSchedulerParts {
  /** слабое ли качество, при котором можно оставить лёгкие шейдеры */
  low: () => boolean;
  /** стоит ли игрок на месте */
  still: () => boolean;
  getPriorityClass: (ticket: ShaderTicket) => number;
  has: (shaderArgs: ShaderArgs) => boolean;
  skip: (shaderArgs: ShaderArgs) => boolean;
  getCostWeight: (shaderArgs: ShaderArgs) => number;
}

export type CompileScheduler = ReturnType<typeof createCompileScheduler>;

export function createCompileScheduler({
  low: isWeakAllowed,
  still: isStill,
  getPriorityClass: priorityClass,
  has: isOptional,
  skip: isSkippable,
  getCostWeight: costWeight,
}: CompileSchedulerParts) {
  const isAndroid = /Android/.test(navigator.userAgent);
  const frameTimes: number[] = [];
  const now = () => performance.now();
  const MIN_REST_MS = isAndroid ? 150 : 300;
  let isSlowCompiler = false;
  let slowCount = 0;
  let verySlowCount = 0;
  let peakFrameMs = 0;
  let settleFrames = 0;
  let restUntil = 0;
  let tappedAt = 0;
  let veilGoneAt = 0;
  let lastPickedClass = 0;
  let isHoldOver = false;
  let cpuMs = 0;
  let lastSlowFrameAt = 0;
  let lastMovedAt = 0;
  let lastCompileMs = 0;
  let linkMs = 0;
  let framesSincePause = 9;
  let pickedWeight = 0;
  const rateSamples: number[][] = [];
  const msPerWeight = () =>
    rateSamples.length < 4
      ? 0
      : rateSamples.reduce((sum, sample) => sum + sample[0], 0) / rateSamples.reduce((sum, sample) => sum + sample[1], 0);
  const isTooCostly = (job: ShaderTicket) =>
    !isAndroid && veilGoneAt > 0 && isWeakAllowed() && isOptional(job.a) && msPerWeight() * costWeight(job.a) > 350;
  const medianFrame = () => {
    const sorted = frameTimes.slice().sort((a, b) => a - b);
    return sorted[sorted.length >> 1] || 16;
  };
  const isGentle = () => isWeakAllowed() && (quality.weak || isSlowCompiler);
  const isRecentlyNeeded = (job: ShaderTicket, now: number) => now - job.lastSeenAt < 700;
  const urgency = (job: ShaderTicket, now: number, isVeiled?: boolean) =>
    isOptional(job.a)
      ? isRecentlyNeeded(job, now)
        ? 2
        : 3
      : priorityClass(job) < 5
        ? isVeiled || isRecentlyNeeded(job, now)
          ? 0
          : 1
        : isRecentlyNeeded(job, now)
          ? 1.5
          : 3;
  const isSkipped = (job: ShaderTicket) => quality.weak && isWeakAllowed() && isSkippable(job.a);
  const isUrgent = (job: ShaderTicket, now: number) => job.w > 0 && !isSkipped(job) && urgency(job, now) < 2;
  const isEssential = (job: ShaderTicket) => !isSkipped(job) && !isOptional(job.a) && priorityClass(job) < 5;
  const hasEssentialWaiting = (jobs: ShaderTicket[]) => jobs.some((job: ShaderTicket) => job.w > 0 && isEssential(job) && priorityClass(job) < 3);
  const startRest = () =>
    (restUntil =
      now() +
      (lastCompileMs > 200 && veilGoneAt && now() - veilGoneAt < 4500 ? 1500 : Math.min(600, Math.max(MIN_REST_MS, lastCompileMs * 2))));
  const finishCompile = () => {
    lastCompileMs = Math.max(linkMs, peakFrameMs - medianFrame());
    peakFrameMs = linkMs = 0;
    if (pickedWeight) {
      if (pickedWeight > 100) {
        rateSamples.push([Math.max(0, lastCompileMs - 40), pickedWeight]);
        if (rateSamples.length > 12) {
          rateSamples.shift();
        }
      }
      pickedWeight = 0;
    }
    if (isAndroid && !quality.weak && lastCompileMs > 350 && (isSlowCompiler || lastCompileMs > 800 || ++slowCount > 1)) {
      isSlowCompiler = true;
      if (lastCompileMs > 800 && ++verySlowCount > 1) {
        quality.setWeak?.('prog' + Math.round(lastCompileMs));
      }
    }
    framesSincePause++;
    startRest();
  };
  return {
    on: isGentle,
    done: () => {
      settleFrames = 2;
    },
    cpu(ms: number) {
      cpuMs = ms;
    },
    link(ms: number) {
      if (settleFrames) {
        settleFrames = 0;
        finishCompile();
      }
      linkMs = ms;
    },
    frame(frameMs: number, isCompiling: boolean) {
      const now2 = now();
      const gpuMs = Math.max(0, frameMs - cpuMs);
      if (!isStill()) {
        lastMovedAt = now2;
      }
      if (isCompiling || settleFrames) {
        peakFrameMs = Math.max(peakFrameMs, gpuMs);
        if (!isCompiling && !--settleFrames) {
          finishCompile();
        }
        return;
      }
      frameTimes.push(gpuMs);
      if (frameTimes.length > 24) {
        frameTimes.shift();
      }
      if (frameMs > 90) {
        lastSlowFrameAt = now2;
      }
    },
    tap() {
      tappedAt ||= now();
    },
    get tapped() {
      return tappedAt > 0;
    },
    need: hasEssentialWaiting,
    hold(jobs: ShaderTicket[], isLoading: boolean) {
      if (now() - tappedAt < 2100 && ((isLoading && lastPickedClass < 3) || hasEssentialWaiting(jobs))) {
        return true;
      }
      isHoldOver = true;
      return false;
    },
    gone() {
      isHoldOver = false;
      veilGoneAt = now() + 700;
    },
    veil: () => now() < veilGoneAt,
    rest: () => settleFrames > 0 || now() < restUntil,
    pick(jobs: ShaderTicket[], isVeiled: boolean, maxClass = 99) {
      const now2 = now();
      if (
        isHoldOver ||
        (isVeiled && tappedAt && !veilGoneAt && now2 - tappedAt > 800 && !hasEssentialWaiting(jobs)) ||
        (!isVeiled && (settleFrames || now2 < restUntil))
      ) {
        return -1;
      }
      let bestIndex = -1;
      let bestScore = 1000000000;
      for (let i = 0; i < jobs.length; i++) {
        const job = jobs[i];
        const waiting = Math.max(job.w, job.hintPriority);
        if (
          !(waiting > 0) ||
          isSkipped(job) ||
          isTooCostly(job) ||
          (maxClass < 99 && (isOptional(job.a) || priorityClass(job) > maxClass))
        ) {
          continue;
        }
        const score = urgency(job, now2, isVeiled) * 1000 + priorityClass(job) * 10 - waiting;
        if (score < bestScore) {
          bestScore = score;
          bestIndex = i;
        }
      }
      if (
        bestIndex >= 0 &&
        bestScore >= 1900 &&
        !isVeiled &&
        ((now2 - lastMovedAt < 600 && now2 - restUntil < 3000) ||
          (isGentle() && (now2 - lastSlowFrameAt < 4000 || now2 - lastMovedAt < 600 || (quality.weak && now2 < restUntil + 2500))))
      ) {
        return -1;
      }
      if (bestIndex >= 0) {
        lastPickedClass = isEssential(jobs[bestIndex]) ? priorityClass(jobs[bestIndex]) : 9;
        pickedWeight = costWeight(jobs[bestIndex].a);
      }
      return bestIndex;
    },
    late: isTooCostly,
    get rate() {
      return [+msPerWeight().toFixed(2), ...rateSamples.map((sample) => (sample[0] | 0) + '/' + sample[1])];
    },
    has: (job: ShaderTicket) => !isTooCostly(job) && (!isGentle() || isEssential(job)),
    left: (jobs: ShaderTicket[]) => jobs.reduce((sum: number, job) => sum + (job.w > 0 && isEssential(job) ? 1 : 0), 0),
    canBakeMaterial(jobs: ShaderTicket[]) {
      const now2 = now();
      return (
        !settleFrames &&
        now2 >= restUntil &&
        (framesSincePause >= 3 ||
          (!jobs.some((job: ShaderTicket) => isUrgent(job, now2)) &&
            (framesSincePause >= 1 || !jobs.some((job: ShaderTicket) => job.w > 0 && !isSkipped(job) && !isTooCostly(job)))))
      );
    },
    holes(jobs: ShaderTicket[]) {
      const now2 = now();
      return jobs.some((job: ShaderTicket) => isUrgent(job, now2));
    },
    pause() {
      framesSincePause = 0;
      restUntil = Math.max(restUntil, now() + Math.min(600, Math.max(MIN_REST_MS, ((peakFrameMs = 0), lastCompileMs))));
    },
    get cost() {
      return lastCompileMs;
    },
    get slow() {
      return isSlowCompiler;
    },
  };
}

/** Имя вида шейдера и сколько он примерно собирается. */
type ShaderKind = [group: string, cost: number];

export type ShaderClassifier = (shaderArgs: ShaderArgs) => ShaderKind;

export function makeShaderClassifier(knownShaders: [shader: string, group: string, cost: number][]) {
  const byShader = new Map(knownShaders.map(([shader, group, cost]) => [shader, [group, cost] as ShaderKind]));
  return (variant: ShaderArgs): ShaderKind => {
    const [, fragment, defines] = variant;
    const known = byShader.get(fragment) || ['misc', 150];
    const [group, cost] = known;
    return defines.includes('DEPTH')
      ? ['sh' + group, 90]
      : defines.includes('DECAL') && cost > 900
        ? ['decal', 1030]
        : defines.includes('CORN') && cost > 900
          ? ['corn', 420]
          : defines.includes('LM') && cost > 900
            ? ['lm', 1700]
            : defines.includes('BAKE')
              ? ['bake', 170]
              : defines.includes('AIR')
                ? [group, 210]
                : known;
  };
}
