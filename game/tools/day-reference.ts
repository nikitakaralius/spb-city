/** Снимает отпечатки времени суток, ветра и наводнения: node --import ./client/scripts/wgsl-hook.ts game/tools/day-reference.ts */
import { writeFileSync } from 'node:fs';
import { createDice, createDigest } from './lib/digest.ts';
import { dump } from './lib/frames.ts';
import { standIn } from './lib/stand-ins.ts';

let clock = 3;
Object.defineProperty(globalThis, 'performance', { value: { now: () => clock * 1000 }, configurable: true });
// второй выстрел пушки проверяется отдельно
Object.assign(globalThis, { setTimeout: () => 0 });

const events: number[] = [];
const event = (kind: number) => () => void events.push(kind);
const nothing = () => {};
const queryElement = () => ({ classList: { toggle: nothing } });
const shared = await import('../../client/src/engine/page/render/shared-uniforms.ts');
shared.startSharedUniforms();
const gs = { gi: 0.7, shadow: 1, clouds: 0 };
const player = { x: 0, y: 0, yaw: 0 };
const placementState = { playerMode: 'walk' };
const riddenTram = {};
const streetTrafficState = { trams: [riddenTram] as unknown[] };
let isOverWater = false;

standIn('weather/day-state.ts', {
  '../ui/graphics-settings.ts': { gs },
  '../boot/page-context.ts': { queryElement, resumeState: null, urlParams: new URLSearchParams('t=white') },
  '../render/renderer.ts': { renderer: {} },
  '../render/materials.ts': { createMaterial: nothing, materialBaker: { left: 0 } },
  '../render/shader-queue.ts': { pendingTickets: [] },
  '../boot/quality-level.ts': { requestedQuality: 2 },
  '../render/shadow-maps.ts': { shadowMapsState: {}, upgradeSimpleShadows: nothing, useSimpleShadows: nothing },
  '../render/mesh-registry.ts': { scene: null },
  '../tiles/tile-streaming.ts': { isWeakAndLow: () => false },
  '../player/placement.ts': { player },
  '../water/flood.ts': { floodState: {} },
  '../ui/hud.ts': { updateHud: nothing },
  '../player/surroundings.ts': { citySound: {} },
  '../render/post-processing.ts': { screenCamera: null, screenMesh: null, screenScene: null },
  '../places/river-festival.ts': { fireworkFlash: 0 },
});
standIn('water/flood.ts', {
  '../boot/page-context.ts': { queryElement },
  '../traffic/street-traffic.ts': { streetTrafficState },
  '../player/placement.ts': {
    player, placementState,
    placePlayer: () => { events.push(3); placementState.playerMode = 'walk'; },
    setPlayerMode: (mode: string) => { events.push(2); placementState.playerMode = mode; },
  },
  '../player/collision.ts': { isInsideBuilding: () => false, pushOutOfWalls: (x: number, y: number) => [x, y] },
  '../city/ground-height.ts': { groundHeightState: {}, isWaterAt: () => isOverWater, roadDeckHeightAt: () => -9 },
  '../ui/hud.ts': { showToast: nothing, updateHud: event(4) },
  '../player/surroundings.ts': { citySound: { cannon: event(5) } },
  '../player/tram-mode.ts': { leaveTram: event(1), riddenTram },
});

const KINDS = ['clear', 'cloud', 'rain', 'storm', 'snow', 'aurora'] as const;
const TIMES = ['dawn', 'day', 'dusk', 'autumn', 'white', 'night', 'winter', 'frost'] as const;
const MODES = ['walk', 'car', 'tram', 'boat', 'fly'];
const SKY = ['azimuthDegrees', 'elevationDegrees', 'sun', 'zenith', 'horizon', 'antiSunHorizon', 'glow', 'top', 'bottom', 'night', 'lit', 'exp', 'key', 'cloud', 'win', 'wet', 'highlightTint', 'shadowTint', 'saturation', 'autumn'];
const SHOWN = ['uGi', 'uShm', 'uNight', 'uLit', 'uCloud', 'uWinter', 'uAut', 'uWet'];
const COLORS = ['uSun', 'uSunC', 'uZen', 'uHor', 'uHr2', 'uGlow', 'uAmbT', 'uAmbB'];

const day = await import('../../client/src/engine/page/weather/day-state.ts');
const flood = await import('../../client/src/engine/page/water/flood.ts');
day.startDayState();
day.startWeather();
day.setTimeOfDay('white');

const dice = createDice(5);
const digest = createDigest();
for (let round = 0; round < 6000; round++) {
  const dt = dice.between(0.002, 0.3);
  clock += dt;
  const action = dice.below(400);
  if (action < 8) day.setTimeOfDay(TIMES[action]);
  else if (action < 14) day.setWeather(KINDS[action - 8]);
  else if (action < 17) day.setWeather(KINDS[dice.below(6)], 1);
  else if (action < 20) day.setRain(action === 17);
  else if (action < 24) flood.toggleFlood(action < 22);
  else if (action < 26) day.snapSky();
  else if (action < 28) gs.clouds = action - 26;
  else if (action < 36) placementState.playerMode = MODES[dice.below(5)];
  isOverWater = round % 300 < 100;
  flood.stepFlood(dt);
  day.stepSky(dt);
  const values = shared.sharedUniforms as any;
  const row = [
    TIMES.indexOf(day.dayStateState.timeOfDayKey), KINDS.indexOf(day.weather.now), +day.dayStateState.isRaining, flood.floodState.waterLevel,
    MODES.indexOf(placementState.playerMode), ...SKY.flatMap((field) => (day.currentSky as any)[field]),
    ...COLORS.flatMap((name) => values[name].value.toArray()), ...SHOWN.map((name) => values[name].value), ...events,
  ];
  events.length = 0;
  streetTrafficState.trams = [riddenTram];
  dump(`round ${round}`, row);
  digest.numbers(row);
}

const { sampleWind, setWindStrength } = await import('../../client/src/engine/page/weather/wind.ts');
const wind = createDigest();
const windDice = createDice(1);
for (let round = 0; round < 3000; round++) {
  setWindStrength(windDice.unit(), round % 3 === 0 ? 1 : 0, round % 5 === 0 ? 1 : 0);
  const { x, y, gust, speed } = sampleWind(windDice.between(-9000, 9000), windDice.between(-9000, 9000), windDice.between(0, 4000));
  wind.numbers([x, y, gust, speed]);
}

const prints = { wind: wind.hex, day: digest.hex };
writeFileSync(new URL('../crates/world/tests/weather.json', import.meta.url), `${JSON.stringify({ prints }, null, 2)}\n`);
console.log(prints);
