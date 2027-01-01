import { cityGraphics } from '../driving/graphics.ts';
import * as THREE from 'three';
import { skyPresetColorKeys, skyUniformNames, timeOfDayPresets } from '../render/time-of-day.ts';
import { weatherSkyModifiers } from './sky.ts';
import { createWeather } from './system.ts';
import screenVertex from '../shaders/postprocess/screen.vert.glsl';
import { gs } from '../ui/graphics-settings.ts';
import { queryElement, resumeState, urlParams } from '../boot/page-context.ts';
import { sharedUniforms } from '../render/shared-uniforms.ts';
import { renderer } from '../render/renderer.ts';
import { createMaterial, materialBaker } from '../render/materials.ts';
import { pendingTickets } from '../render/shader-queue.ts';
import { requestedQuality } from '../boot/quality-level.ts';
import { shadowMapsState, upgradeSimpleShadows, useSimpleShadows } from '../render/shadow-maps.ts';
import { scene } from '../render/mesh-registry.ts';
import { isWeakAndLow } from '../tiles/tile-streaming.ts';
import { player } from '../player/placement.ts';
import { floodState } from '../water/flood.ts';
import { updateHud } from '../ui/hud.ts';
import { citySound } from '../player/surroundings.ts';
import { screenCamera, screenMesh, screenScene } from '../render/post-processing.ts';
import { fireworkFlash } from '../places/river-festival.ts';
import { lerp } from '../../shared/math/scalar.ts';
import type { EngineMaterial } from '../render/materials.ts';
import type { Flag } from '../../shared/math/scalar.ts';
import type { Sky, TimeOfDay } from '../render/time-of-day.ts';
import type { Weather } from './system.ts';
import type { WeatherKind } from './sky.ts';

export const dayStateState = {
  timeOfDayKey: undefined! as TimeOfDay,
  targetSky: undefined! as Sky,
  isRaining: false,
  clockTime: 0,
};

export let currentSky: Sky;

export function startDayState() {
  dayStateState.timeOfDayKey = Object.hasOwn(timeOfDayPresets, urlParams.get('t')!)
    ? (urlParams.get('t') as TimeOfDay)
    : resumeState && Object.hasOwn(timeOfDayPresets, resumeState.t)
      ? (resumeState.t as TimeOfDay)
      : cityGraphics ? 'day' : 'dusk';
  currentSky = structuredClone(timeOfDayPresets[dayStateState.timeOfDayKey]);
  dayStateState.targetSky = timeOfDayPresets[dayStateState.timeOfDayKey];
  for (const presetKey in timeOfDayPresets) {
    (timeOfDayPresets[presetKey as TimeOfDay] as Sky).autumn ??= 0;
  }
  currentSky.autumn ??= 0;
}

/** отдаёт текущее небо шейдерам */
const applySky = () => {
  const sky = currentSky;
  const azimuth = (sky.azimuthDegrees * Math.PI) / 180;
  const elevation = (sky.elevationDegrees * Math.PI) / 180;
  sharedUniforms.uSun.value.set(Math.sin(azimuth) * Math.cos(elevation), Math.sin(elevation), -Math.cos(azimuth) * Math.cos(elevation));
  skyUniformNames.forEach((uniformName, colorIndex) => sharedUniforms[uniformName].value.fromArray(sky[skyPresetColorKeys[colorIndex]]));
  const clearCity = cityGraphics && !gs.clouds && (!weather || weather.now === 'clear');
  sharedUniforms.uGi.value = gs.gi;
  sharedUniforms.uShm.value = gs.shadow;
  if (shadowMapsState.hasSimpleShadowMaterials && !useSimpleShadows()) {
    upgradeSimpleShadows();
  }
  sharedUniforms.uNight.value = sky.night;
  sharedUniforms.uLit.value = sky.lit;
  sharedUniforms.uCloud.value = clearCity ? 0 : sky.cloud;
  sharedUniforms.uWinter.value = sky.win;
  sharedUniforms.uAut.value = sky.autumn || 0;
  sharedUniforms.uWet.value = sky.wet;
  if (fireworkFlash > 0) {
    sharedUniforms.uAmbT.value.addScalar(fireworkFlash * 0.5);
    sharedUniforms.uAmbT.value.x += fireworkFlash * 0.25;
  }
};

/** плавно ведёт небо к целевому */
export function stepSky(dt: number) {
  const goal = dayStateState.targetSky;
  const mixPart = 1 - Math.exp(-dt * 2.2);
  for (const field in currentSky) {
    if (field == 'title') {
      continue;
    }
    const currentValue = currentSky[field as 'sun' | 'night'];
    if (typeof currentValue == 'object') {
      const goalValue = goal[field as 'sun'];
      for (let i = 0; i < currentValue.length; i++) {
        currentValue[i] += (goalValue[i] - currentValue[i]) * mixPart;
      }
    } else if (field == 'azimuthDegrees') {
      currentSky.azimuthDegrees = lerp(currentSky.azimuthDegrees, goal.azimuthDegrees, mixPart);
    } else {
      currentSky[field as 'night'] = lerp(currentSky[field as 'night'], goal[field as 'night'], mixPart);
    }
  }
  if (Math.abs(currentSky.win - goal.win) < 0.01) {
    currentSky.win = goal.win;
  }
  applySky();
}

export let weather: Weather;

export function setTimeOfDay(timeKey: TimeOfDay) {
  dayStateState.timeOfDayKey = timeKey;
  const currentWeather = weather.now;
  if (
    timeOfDayPresets[timeKey].win
      ? currentWeather == 'rain' || currentWeather == 'storm'
      : currentWeather == 'snow' || currentWeather == 'aurora'
  ) {
    weather.set('clear');
  }
  if (currentWeather == 'aurora' && timeOfDayPresets[timeKey].night < 0.9) {
    weather.set('clear');
  }
  dayStateState.isRaining = weather.now == 'rain' || weather.now == 'storm';
  queryElement('#brain').classList.toggle('on', dayStateState.isRaining);
  dayStateState.targetSky = weather.goal(timeOfDayPresets[timeKey]);
  updateHud();
}

export function startWeather() {
  weather = createWeather({
    first: (weatherMeshes: EngineMaterial[]) => {
      const queuedTickets = weatherMeshes
        .map((mesh: EngineMaterial) => mesh.userData.ok)
        .filter((ticket) => pendingTickets.includes(ticket));
      for (const ticket of queuedTickets) {
        ticket.want(4);
      }
    },
    three: THREE,
    createMaterial,
    sharedUniforms,
    renderer,
    fullscreenVertex: screenVertex,
    graphicsSettings: gs,
    qualityLevel: () => requestedQuality,
    citySound,
    scene,
    waterLevel: () => floodState.waterLevel,
    player,
    lite: () => isWeakAndLow(),
    getBakesLeft: () => materialBaker.left,
    pass: (material, target, layer = 0) => {
      renderer.setRenderTarget(target, layer);
      if (material) {
        screenMesh.material = material;
        renderer.render(screenScene, screenCamera);
      } else {
        renderer.setClearColor(0, 0);
        renderer.clear();
      }
    },
  });
  weather.redo = () => {
    dayStateState.targetSky = weather.goal(timeOfDayPresets[dayStateState.timeOfDayKey]);
  };
}

/** меняет погоду и при нужде сезон */
export function setWeather(weatherKind: WeatherKind, isInstant?: Flag) {
  if (weatherSkyModifiers[weatherKind]) {
    if ((weatherKind == 'rain' || weatherKind == 'storm') && timeOfDayPresets[dayStateState.timeOfDayKey].win) {
      dayStateState.timeOfDayKey = timeOfDayPresets[dayStateState.timeOfDayKey].night > 0.9 ? 'night' : 'dusk';
    }
    if (weatherKind == 'snow' && !timeOfDayPresets[dayStateState.timeOfDayKey].win) {
      dayStateState.timeOfDayKey = timeOfDayPresets[dayStateState.timeOfDayKey].night > 0.9 ? 'winter' : 'frost';
    }
    if (weatherKind == 'aurora') {
      dayStateState.timeOfDayKey = 'winter';
    }
    weather.set(weatherKind);
    setTimeOfDay(dayStateState.timeOfDayKey);
    if (isInstant) {
      weather.fast = 1;
      stepSky(9);
      weather.hot(9);
      setTimeout(() => (weather.fast = 0), 400);
    }
  }
}

export function setRain(shouldRain?: boolean) {
  shouldRain = shouldRain ?? !dayStateState.isRaining;
  if (shouldRain != dayStateState.isRaining) {
    setWeather(shouldRain ? 'rain' : 'clear');
  }
}

export const snapSky = () => {
  for (const field in dayStateState.targetSky) {
    currentSky[field as 'sun'] = Array.isArray(dayStateState.targetSky[field as 'sun'])
      ? dayStateState.targetSky[field as 'sun'].slice()
      : dayStateState.targetSky[field as 'sun'];
  }
};
