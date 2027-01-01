import assert from 'node:assert/strict';
import { afterEach, beforeEach, test } from 'node:test';
import type { GovernorHost } from '../../src/engine/page/boot/frame-governor/governor-state.ts';

const FRAME = 1000 / 60;
const realNow = performance.now;
const realNavigator = Object.getOwnPropertyDescriptor(globalThis, 'navigator');
let clock = 0;

beforeEach(() => {
  clock = 1000;
  performance.now = () => clock;
  Object.defineProperty(globalThis, 'navigator', { value: {}, configurable: true });
  globalThis.document = { hidden: false } as Document;
  globalThis.location = { search: '' } as Location;
  globalThis.localStorage = { getItem: () => null, setItem() {}, removeItem() {} } as unknown as Storage;
});

afterEach(() => {
  performance.now = realNow;
  Object.defineProperty(globalThis, 'navigator', realNavigator!);
  for (const name of ['document', 'location', 'localStorage']) delete (globalThis as Record<string, unknown>)[name];
});

/** что регулятор успел поменять на странице */
interface PageState {
  level: number;
  scale: number;
  economyLevel: number;
  isHalfRate: boolean;
  decisions: unknown[][];
}

type FrameCost = (page: PageState) => number;

interface PagePlan extends Partial<Pick<GovernorHost, 'isMobile' | 'slow'>> {
  hasGpuTimer?: boolean;
  frameMs: FrameCost;
  gpuMs?: FrameCost;
  cpuMs?: FrameCost;
  level?: number;
}

/** Страница с видеокартой, у которой время кадра зависит от уровня и чёткости; журнал пишет решения регулятора. */
const createPage = async ({ isMobile = false, hasGpuTimer = true, frameMs, gpuMs = frameMs, cpuMs = () => 3, level = 0, ...hostParts }: PagePlan) => {
  const { createFrameGovernor } = await import('../../src/engine/page/boot/frame-governor.ts');
  const page: PageState = { level, scale: 1, economyLevel: 0, isHalfRate: false, decisions: [] };
  let frames = 0;
  const decide = (...decision: unknown[]) => page.decisions.push([frames, ...decision]);
  const governor = createFrameGovernor({
    timer: hasGpuTimer ? createGpuClock(() => gpuMs(page)) : null,
    isMobile,
    on: true,
    apple: false,
    onCadence() {},
    qualityLevel: () => page.level,
    dpr: () => 1,
    resOf: () => 1,
    ready: () => true,
    busy: () => false,
    build: () => false,
    queue: () => false,
    prep: (nextLevel: number) => decide('prepare', nextLevel),
    size: (scale: number) => decide('scale', (page.scale = scale)),
    economyLevel: (eco: number) => decide('eco', (page.economyLevel = eco)),
    half: (isHalfRate: boolean) => decide('half', (page.isHalfRate = isHalfRate)),
    level(nextLevel: number, reason: unknown, scale: number) {
      Object.assign(page, { level: nextLevel, scale });
      decide('level', nextLevel, scale);
    },
    ...hostParts,
  } as unknown as GovernorHost);
  const run = (count: number) => {
    for (const last = frames + count; frames < last; frames++) {
      const ms = frameMs(page);
      governor.begin();
      clock += cpuMs(page);
      governor.end();
      governor.work(cpuMs(page));
      clock += ms - cpuMs(page);
      governor.step(ms, true);
    }
  };
  return { page, governor, run };
};

const createGpuClock = (gpuMs: () => number) => ({
  begin: () => ({ isTime: true, from: 0, to: 0, answer: null }),
  end() {},
  read: () => gpuMs(),
});

test('InitialResolutionScale_PhoneByGpuWeakness_StartsBlurrier', async () => {
  // Arrange
  const { initialResolutionScale } = await import('../../src/engine/page/boot/frame-governor.ts');

  // Act
  const scales = [
    initialResolutionScale(true, 0, 0),
    initialResolutionScale(true, 0, 1),
    initialResolutionScale(true, 0, 2),
    initialResolutionScale(true, 1, 2),
    initialResolutionScale(false, 0, 2),
  ];

  // Assert
  assert.deepEqual(scales, [0.72, 0.6, 0.5, 1, 1]);
});

test('Probe_FastGpuBeforeEntry_PreparesBestLevelAndTurnsItOn', async () => {
  // Arrange
  const { page, governor, run } = await createPage({ frameMs: () => FRAME, gpuMs: () => 3 });

  // Act
  while (governor.probe()) {
    governor.begin();
    clock += 2;
    governor.end();
    clock += 30;
  }
  run(120);

  // Assert
  assert.deepEqual(page.decisions, [
    [0, 'prepare', 3],
    [39, 'level', 3, 1],
  ]);
});

test('Step_SmoothDesktopWithoutGpuTimer_ClimbsLevelByLevel', async () => {
  // Arrange
  const { page, run } = await createPage({ hasGpuTimer: false, frameMs: () => FRAME });

  // Act
  run(4000);

  // Assert
  assert.deepEqual(page.decisions, [
    [159, 'level', 1, 1],
    [546, 'level', 2, 1],
    [1102, 'level', 3, 1],
  ]);
});

test('Step_DesktopGpuOverloaded_LowersResolutionThenLevel', async () => {
  // Arrange
  const gpuMs = ({ level, scale, economyLevel: eco }: PageState) => 26 * [1, 2.1][level] * (0.2 + 0.8 * scale ** 2) * (1 - 0.15 * eco);
  const { page, run } = await createPage({ level: 1, gpuMs, frameMs: (state) => Math.max(FRAME, gpuMs(state)) });

  // Act
  run(3000);

  // Assert
  assert.deepEqual(page.decisions, [
    [16, 'scale', 0.75],
    [93, 'level', 0, 1],
    [197, 'scale', 0.85],
  ]);
});

test('Step_DesktopScreenHolds30_KeepsSharpnessAndWaits', async () => {
  // Arrange
  const { page, governor, run } = await createPage({ gpuMs: () => 12, frameMs: () => FRAME * 2 });

  // Act
  run(600);

  // Assert
  assert.deepEqual(page.decisions, [
    [29, 'eco', 0],
    [29, 'scale', 1],
  ]);
  assert.deepEqual([governor.state.isCapped30, governor.state.cadenceFps], [1, 30]);
});

test('Step_SmoothPhone_SharpensStepByStep', async () => {
  // Arrange
  const { page, governor, run } = await createPage({ isMobile: true, frameMs: () => FRAME, gpuMs: () => 5 });

  // Act
  run(3000);

  // Assert
  assert.equal(governor.resolutionStep, 1);
  assert.deepEqual(page.decisions, [
    [159, 'scale', 0.79],
    [355, 'scale', 0.86],
    [550, 'scale', 0.93],
    [746, 'scale', 1],
  ]);
});

test('Step_PhoneTooSlow_BlursSavesAndHalvesFrameRate', async () => {
  // Arrange
  const { page, run } = await createPage({
    isMobile: true,
    cpuMs: () => 20,
    gpuMs: () => 10,
    frameMs: ({ economyLevel: eco }) => 27 - eco,
  });

  // Act
  run(3000);

  // Assert
  assert.deepEqual(page.decisions, [
    [67, 'eco', 1],
    [723, 'half', true],
  ]);
});

test('Step_PhoneRecoversAfterSlowStep_ReturnsToLastSmoothStep', async () => {
  // Arrange
  const gpuMs = ({ scale }: PageState) => 26 * scale ** 2;
  const { page, run } = await createPage({ isMobile: true, gpuMs, frameMs: (state) => Math.max(FRAME, gpuMs(state)) });

  // Act
  run(4000);

  // Assert
  assert.deepEqual(page.decisions, [
    [69, 'scale', 0.6],
    [751, 'scale', 0.66],
  ]);
});

test('Step_PhoneScreenHolds30_KeepsSharpnessAt30', async () => {
  // Arrange
  const { page, governor, run } = await createPage({ isMobile: true, gpuMs: () => 12, frameMs: () => FRAME * 2 });

  // Act
  run(1500);

  // Assert
  assert.deepEqual([governor.state.isCapped30, governor.state.cadenceFps, governor.state.isHalfRate], [1, 30, 0]);
  assert.deepEqual(page.decisions, [
    [152, 'scale', 0.93],
    [332, 'scale', 1],
  ]);
});

test('Reset_WeakPhone_HalvesFrameRateAtLowSharpness', async () => {
  // Arrange
  const { page, governor } = await createPage({ isMobile: true, frameMs: () => FRAME, slow: () => true });

  // Act
  governor.reset();

  // Assert
  assert.equal(governor.resolutionStep, 7);
  assert.deepEqual(page.decisions, [[0, 'half', true]]);
});
