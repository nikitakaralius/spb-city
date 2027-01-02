// Решения старого регулятора и расписания на выдуманных прогонах: node game/tools/pacing-reference.ts
import { writeFileSync } from 'node:fs';
import type { GovernorHost } from '../../client/src/engine/page/boot/frame-governor/governor-state.ts';

let clock = 1000;
performance.now = () => clock;
Object.defineProperty(globalThis, 'navigator', { value: {}, configurable: true });
Object.assign(globalThis, {
  document: { hidden: false },
  location: { search: '' },
  localStorage: { getItem: () => null, setItem() {}, removeItem() {} },
});
const { createFrameGovernor } = await import('../../client/src/engine/page/boot/frame-governor.ts');
const { createUpdateScheduler } = await import('../../client/src/engine/page/boot/frame-scheduler.ts');

// одна и та же последовательность есть в tests/pacing.rs
const createDice = (seed: number) => () => (seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0) / 4294967296;

const playGovernor = (seed: number) => {
  clock = 1000;
  const dice = createDice(seed);
  const isMobile = dice() < 0.6;
  const hasTimer = dice() < 0.7;
  const page = { level: isMobile || dice() < 0.5 ? 0 : 1 + Math.floor(dice() * 3), scale: 1, economy: 0, isHalf: false };
  const isWeak = dice() < 0.2;
  const isApple = dice() < 0.3;
  const gpuPower = 2 + dice() * 30;
  const cpuPower = 2 + dice() * 14;
  const decisions: unknown[] = [];
  let frame = 0;
  let segment = { refresh: 1000 / 60, load: 1, isBuilding: false, isQueued: false, isLoading: false, isReady: true, isBusy: false, isCalm: true, is90: false };
  const note = (...decision: unknown[]) => decisions.push([frame, decision[0], decision.slice(1)]);
  const gpuTime = () =>
    gpuPower * segment.load * [1, 2.1, 2.3, 3][page.level] * (0.2 + 0.8 * page.scale * page.scale) * (1 - 0.15 * page.economy);
  const governor = createFrameGovernor({
    timer: hasTimer ? { begin: () => ({}), end() {}, read: gpuTime } : null,
    isMobile,
    on: true,
    apple: isApple,
    onCadence() {},
    qualityLevel: () => page.level,
    dpr: () => 2,
    resOf: (level: number) => [1, 1.5, 2, 2][level],
    slow: () => isWeak && !page.level,
    ready: () => segment.isReady,
    busy: () => segment.isBusy,
    build: () => segment.isBuilding,
    queue: () => segment.isQueued,
    load: () => segment.isLoading,
    calm: () => segment.isCalm,
    hz90: () => segment.is90,
    prep: (level: number) => note('prepare', level),
    size: (scale: number) => note('scale', (page.scale = scale)),
    economyLevel: (economy: number) => note('economy', (page.economy = economy)),
    half: (isHalf: boolean) => note('half', +(page.isHalf = isHalf)),
    level(level: number, _: unknown, scale: number) {
      Object.assign(page, { level, scale, economy: 0 });
      note('level', level, scale);
      governor.reset();
    },
  } as unknown as GovernorHost);
  for (let part = 0; part < 14; part++) {
    const count = 60 + Math.floor(dice() * 1400);
    segment = {
      refresh: 1000 / [60, 60, 120, 90, 30][Math.floor(dice() * 5)],
      load: 0.3 + dice() * 1.7,
      isBuilding: dice() < 0.15,
      isQueued: dice() < 0.15,
      isLoading: dice() < 0.2,
      isReady: dice() < 0.9,
      isBusy: dice() < 0.1,
      isCalm: dice() < 0.8,
      is90: dice() < 0.1,
    };
    const isActive = dice() < 0.9;
    const act = dice();
    if (act < 0.05) governor.reset();
    else if (act < 0.1) governor.set(dice() < 0.7);
    for (const last = frame + count; frame < last; frame++) {
      const cpu = cpuPower * segment.load * [1, 1.45, 1.7, 1.9][page.level] * (0.8 + dice() * 0.4);
      governor.begin();
      clock += cpu;
      governor.end();
      governor.work(cpu);
      const work = Math.max(cpu, gpuTime(), page.isHalf ? 28 : 1);
      let time = Math.ceil(work / segment.refresh - 0.02) * segment.refresh;
      if (dice() < 0.01) time += dice() * 260;
      clock += Math.max(0, time - cpu);
      governor.step(time, isActive);
    }
    const { isHalfRate, isCapped30, cadenceFps, resolutionStep, economyLevel, gpu, cpu } = governor.state;
    note('state', +isHalfRate, +isCapped30, cadenceFps, resolutionStep, economyLevel, gpu, cpu);
  }
  return { seed, decisions };
};

const playScheduler = (seed: number) => {
  clock = 1000;
  const dice = createDice(seed);
  let isAdaptive = true;
  let isHeavy = false;
  let isThrottled = false;
  const scheduler = createUpdateScheduler(
    () => isAdaptive,
    () => isHeavy,
    () => isThrottled,
  );
  const names = ['people', 'cars', 'scenes', 'looseProps', 'animals', 'effects'] as const;
  const answers: number[] = [];
  let refresh = 16.7;
  let power = 4;
  for (let frame = 0; frame < 900; frame++) {
    if (frame % 90 == 0) {
      isAdaptive = dice() < 0.9;
      isHeavy = dice() < 0.2;
      isThrottled = dice() < 0.1;
      refresh = [8.3, 16.7, 33.4, 21][Math.floor(dice() * 4)];
      power = dice() * 34;
      if (dice() < 0.3) scheduler.fresh();
    }
    const dt = Math.min(0.05, (refresh * (0.9 + dice() * 0.2)) / 1000);
    scheduler.step(dt);
    let sum = scheduler.frameDivisor;
    names.forEach((name, index) => {
      sum += scheduler.go(name, dt, name == 'cars' && dice() < 0.05) * (index + 2) * 10;
    });
    if (dice() < 0.1 && scheduler.job('tile' as never)) sum += 1000;
    sum += scheduler.getPendingTime('cars') * 3;
    answers.push(sum);
    const work = power * (0.7 + dice() * 0.6);
    clock += Math.max(work, refresh);
    scheduler.work(work);
  }
  return { seed, answers };
};

const seeds = Array.from({ length: 60 }, (_, index) => 1 + index * 7919);
const list = (runs: unknown[]) => `[\n${runs.map((run) => JSON.stringify(run)).join(',\n')}\n]`;
writeFileSync(
  new URL('../crates/app/tests/pacing.json', import.meta.url),
  `{"governor": ${list(seeds.map(playGovernor))},\n"scheduler": ${list(seeds.slice(0, 6).map(playScheduler))}}\n`,
);
