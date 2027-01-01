import { race } from '../race/mode.ts';
import { vectorLength } from '../../shared/math/vector-length.ts';
import { queryElement } from '../boot/page-context.ts';
import { currentSky } from '../weather/day-state.ts';
import { enterCity } from '../boot/enter-city.ts';
import { frameStats, qualityLevel } from '../boot/quality-level.ts';
import { cancelJump, jumpWhenReady, placePlayer, placementState, player, setPlayerMode, stepAwayFromWalls } from './placement.ts';
import { isInsideBuilding } from './collision.ts';
import { showToast, updateHud } from '../ui/hud.ts';
import { citySound } from './surroundings.ts';
import { gradeSettings, renderFrameState, waterProbe } from '../render/render-frame.ts';
import { neutralExposure, postPipeline } from '../render/post-processing.ts';
import { isMapOpen, toggleCityMap } from '../ui/city-map.ts';
import type { createMetro } from '../traffic/metro-ride.ts';
import type { PlayerMode } from './placement.ts';

export type MetroStation = [name: string, x: number, y: number];

export const metroModeState = {
  metroStations: [] as MetroStation[],
  /** название станции, у входа которой стоит игрок */
  metroNearby: null as string | null,
  metro: undefined! as ReturnType<typeof createMetro>,
};

export const fadeThrough = (action: () => void) => {
  const fadeClasses = queryElement('#fade').classList;
  const jumpNumber2 = ++placementState.jumpNumber;
  fadeClasses.add('on');
  placementState.pressedKeys = {};
  setTimeout(() => {
    try {
      if (jumpNumber2 == placementState.jumpNumber) {
        action();
      }
    } finally {
      setTimeout(() => fadeClasses.remove('on'), 350);
    }
  }, 600);
};

let pendingDescent: object | null = null;

/** спускает игрока на станцию */
export function enterMetro(stationName: string): void {
  if (race.enabled) return;
  enterCity();

  if (isMapOpen) {
    toggleCityMap(false);
  }
  if (!metroModeState.metro.has(stationName)) {
    const station = metroModeState.metroStations.find((candidate) => candidate[0] == stationName);
    return station && rideToStation(station);
  }
  cancelJump();
  if (!metroModeState.metro.ready) {
    const startX = player.x;
    const startY = player.y;
    const startMode = placementState.playerMode;
    const descentToken = (pendingDescent = {});
    showToast('Спускаемся в метро. Эскалатор уже едет', 12000);
    metroModeState.metro.prep().then(() => {
      if (
        descentToken === pendingDescent &&
        placementState.playerMode == startMode &&
        !placementState.pendingJump &&
        vectorLength(player.x - startX, player.y - startY) < 60
      ) {
        enterMetro(stationName);
      }
    });
    return;
  }
  fadeThrough(() => {
    if (frameStats) {
      frameStats.note('metro');
    }
    if (placementState.playerMode != 'walk' && placementState.playerMode != 'sub') {
      setPlayerMode('walk');
    }
    metroModeState.metro.lift = 0;
    metroModeState.metro.enter(stationName);
    placementState.playerMode = 'sub';
    metroModeState.metroNearby = null;
    updateHud();
    showToast((metroModeState.metro.out ? 'Наземная станция «' : 'Спускаемся на станцию «') + stationName + '»');
  });
}

/** выводит игрока на улицу у станции */
export function leaveMetro(nextMode?: PlayerMode) {
  if (race.enabled) return;
  if (placementState.playerMode == 'sub') {
    fadeThrough(() => {
      if (placementState.playerMode != 'sub') {
        return;
      }
      const station = metroModeState.metroStations.find((candidate) => candidate[0] == metroModeState.metro.name);
      placementState.playerMode = 'walk';
      placePlayer(station![1], station![2], 0);
      player.yaw = [...Array(16)]
        .map((unusedValue, directionIndex) => directionIndex * 0.3927)
        .sort((yawA, yawB) => openDistance(yawB) - openDistance(yawA))[0];
      player.pitch = 0.04;
      stepAwayFromWalls();
      metroModeState.metroNearby = null;
      updateHud();
      showToast('«' + station![0] + '»');
      if (nextMode && nextMode != 'walk') {
        setPlayerMode(nextMode);
      }
    });
  }
}

export function rideToStation(station: MetroStation) {
  if (race.enabled) return;
  citySound.metro();
  jumpWhenReady(station[1], station[2], () => {
    placementState.playerMode = 'walk';
    placePlayer(station[1], station[2], (player.yaw * 180) / Math.PI);
    const yaws = [...Array(16)].map((unusedValue, directionIndex) => directionIndex * 0.3927);
    player.yaw = yaws.sort((yawA, yawB) => openDistance(yawB) - openDistance(yawA))[0];
    stepAwayFromWalls();
    metroModeState.metroNearby = null;
    updateHud();
    showToast('Станция «' + station[0] + '»');
  });
}

const openDistance = (yaw: number) => {
  let distance = 3;
  for (; distance < 60 && !isInsideBuilding(player.x + Math.sin(yaw) * distance, player.y + Math.cos(yaw) * distance); distance += 4) {}
  return distance;
};

const metroHighlightTint = [1.03, 1, 0.96];

const metroShadowTint = [0.95, 1, 1.05];

export function renderMetro() {
  waterProbe.drop();
  const frame = metroModeState.metro.draw(
    postPipeline.sceneTarget,
    postPipeline.reflectionTarget,
    postPipeline.w,
    postPipeline.h,
    qualityLevel,
    postPipeline,
  );
  const grade = gradeSettings;
  renderFrameState.framesSinceReset++;
  grade.exp = metroModeState.metro.out ? Math.min(1.2, currentSky.exp * 1.6) : 0.98;
  grade.highlightTint = metroHighlightTint;
  grade.shadowTint = metroShadowTint;
  grade.sat = 1.18;
  grade.ev = neutralExposure;
  grade.night = 0;
  grade.shOn = grade.sunOn = false;
  grade.bloomThreshold = 1.5;
  grade.bloomStrength = 0.12;
  grade.sub = true;
  postPipeline.run(frame, grade);
}
