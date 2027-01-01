import { pushLimited } from './frame-samples.ts';
import type { Question } from '../../gpu/questions.ts';

/** Чем рендер меряет видеокарту; null в read: ответа ещё нет. */
export interface RendererTimer {
  begin(): Question;
  end(): void;
  read(question: Question): number | null;
}

/** время видеокарты на кадр; ответ приходит через несколько кадров */
export type GpuTimer = ReturnType<typeof createGpuTimer>;

export function createGpuTimer(timer: RendererTimer, gpuSamples: number[]) {
  const pending: Question[] = [];
  let active: Question | null = null;

  const read = () => {
    for (let ms; pending.length && (ms = timer.read(pending[0])) !== null;) {
      pending.shift();
      if (ms > 0.02 && ms < 500) {
        pushLimited(gpuSamples, ms, 24);
      }
    }
  };

  return {
    read,
    get pendingCount() {
      return pending.length;
    },
    begin() {
      if (!active && pending.length <= 5) {
        active = timer.begin();
      }
    },
    end() {
      if (active) {
        timer.end();
        pending.push(active);
        active = null;
      }
      read();
    },
  };
}
