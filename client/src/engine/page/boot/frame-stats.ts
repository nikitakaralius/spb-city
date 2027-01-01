/** статистика долгих кадров и их вероятной причины */
interface FrameStatsParts {
  send: (report: string) => void;
  busy: () => boolean;
}

export type FrameStats = ReturnType<typeof createFrameStats>;

export function createFrameStats({ send, busy: isStreaming }: FrameStatsParts) {
  const spent: Record<string, number> = {
    s: 0,
    d: 0,
    p: 0,
  };
  const frameTimes = new Float32Array(3000);
  const now = () => performance.now();
  let activeTime = 0;
  let lastFrameAt = 0;
  let frameCount = 0;
  let slowFrames = 0;
  let verySlowFrames = 0;
  let freezes = 0;
  let worstFrame = 0;
  let worstCause = 'g';
  let wasStreaming = false;
  let isDone = false;
  let isMeasuring = false;
  let worstNotes = '';
  const notes: [number, string][] = [];
  const recentNotes = (frameDuration: number) => {
    const since = now() - frameDuration - 1500;
    return [...new Set(notes.filter((note) => note[0] > since).map((entry) => entry[1]))]
      .slice(-2)
      .map((label) => '.' + label)
      .join('');
  };
  const findCause = (frameDuration: number) => {
    let cause = '';
    let threshold = frameDuration * 0.4;
    for (const part in spent) {
      if (spent[part] > threshold) {
        threshold = spent[part];
        cause = part;
      }
    }
    return cause || (wasStreaming ? 's' : 'g');
  };
  document.addEventListener('visibilitychange', () => (lastFrameAt = 0));
  return {
    get on() {
      return isMeasuring;
    },
    get say() {
      return [slowFrames, verySlowFrames, freezes, Math.round(worstFrame), worstCause + worstNotes].join('-');
    },
    addTime(part: string, milliseconds: number) {
      spent[part] += milliseconds;
    },
    note(label: string) {
      notes.push([now(), label]);
      if (notes.length > 6) {
        notes.shift();
      }
    },
    tick(timestamp: number, isPlaying: unknown) {
      if (isDone) {
        return;
      }
      const delta = timestamp - lastFrameAt;
      const previousAt = lastFrameAt;
      lastFrameAt = timestamp;
      if (!(!isPlaying || !previousAt || document.hidden)) {
        activeTime += delta;
        if (!isMeasuring) {
          if (activeTime > 15000) {
            isMeasuring = true;
          }
          resetSpent();
          return;
        }
        wasStreaming ||= isStreaming();
        frameTimes[frameCount++ % 3000] = delta;
        if (delta > 34) {
          slowFrames++;
          if (delta > 51) {
            verySlowFrames++;
          }
          if (delta > 101) {
            freezes++;
          }
          if (delta > worstFrame) {
            worstFrame = delta;
            worstCause = findCause(delta);
            worstNotes = recentNotes(delta);
          }
        }
        resetSpent();
        if (activeTime > 60000) {
          isDone = true;
          isMeasuring = false;
          const sorted = frameTimes.subarray(0, Math.min(frameCount, 3000)).sort();
          send(this.say + '-' + Math.round(1000 / sorted[sorted.length >> 1]));
        }
      }
    },
    end(frameEnd: number, isCounted: unknown) {
      if (isCounted && isMeasuring) {
        spent.p = Math.max(spent.p, frameEnd - spent.d - spent.s);
      }
    },
  };
  function resetSpent() {
    spent.s = spent.d = spent.p = 0;
    wasStreaming = isStreaming();
  }
}
