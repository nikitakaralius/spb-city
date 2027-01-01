import { race } from '../race/mode.ts';
import { vectorLength } from '../../shared/math/vector-length.ts';
import { TILE_SIZE, tileIndexAt } from '../../shared/city/grid.ts';
import { createRoofWalker } from './roof-walk.ts';
import { enterCity } from '../boot/enter-city.ts';
import { readRoofGeometry } from '../tiles/tile-assembly.ts';
import { tiles } from '../tiles/tile-streaming.ts';
import { flyVelocity, jumpWhenReady, placePlayer, placementState, player, setPlayerMode } from './placement.ts';
import { showToast, updateHud } from '../ui/hud.ts';
import { landmarkLabelsState } from '../ui/landmark-labels.ts';
import { isMapOpen, toggleCityMap } from '../ui/city-map.ts';
import { clamp } from '../../shared/math/scalar.ts';
import type { Vec2 } from '../../shared/math/vec3.ts';

export const roofModeState = {
  isNearColonnade: false,
};

export let roofWalker: ReturnType<typeof createRoofWalker>;


/** Ставит на крышу того, кто прилетел: на крюке, на параплане или к сценке. Пешком с улицы туда не попасть. */
export function standOnRoof(spot: number[]) {
  if (race.enabled || placementState.playerMode == 'roof') {
    return;
  }
  enterCity();
  if (isMapOpen) {
    toggleCityMap(false);
  }
  placementState.pressedKeys = {};
  if (placementState.playerMode == 'car' || placementState.playerMode == 'tram') {
    setPlayerMode('walk');
  }
  placementState.playerMode = 'roof';
  flyVelocity.set(0, 0, 0);
  roofWalker.put(spot);
  updateHud();
}

export const isaacCenter = [-538.5, -552.3];

export let drumColumns: number[][];

export let bellTowers: number[][];

export function startRoofWalker() {
  roofWalker = createRoofWalker({
    tiles,
    tileOf: tileIndexAt,
    tileSize: TILE_SIZE,
    player,
    keys: () => placementState.pressedKeys,
    rdOf: readRoofGeometry,
  });
  drumColumns = [...Array(24)].map((unusedValue, columnIndex) => {
    const angle = ((columnIndex * 15 - 36.6) * Math.PI) / 180;
    return [isaacCenter[0] + Math.cos(angle) * 16.9, isaacCenter[1] - Math.sin(angle) * 16.9];
  });
  bellTowers = [
    [25, 17],
    [25, -17],
    [-25, 17],
    [-25, -17],
  ].map(([along, across]) => {
    const turnCos = Math.cos(0.6388);
    const turnSin = Math.sin(0.6388);
    return [isaacCenter[0] + along * turnCos + across * turnSin, isaacCenter[1] + along * turnSin - across * turnCos];
  });
}

/** поднимает игрока на колоннаду */
export function climbColonnade(yaw = 322) {
  if (race.enabled) return;
  enterCity();

  if (isMapOpen) {
    toggleCityMap(false);
  }
  placementState.pressedKeys = {};
  jumpWhenReady(...(isaacCenter as Vec2), () => {
    if (placementState.playerMode == 'car' || placementState.playerMode == 'tram') {
      setPlayerMode('walk');
    }
    placementState.playerMode = 'top';
    yaw *= Math.PI / 180;
    player.x = isaacCenter[0] + Math.sin(yaw) * 18.5;
    player.y = isaacCenter[1] + Math.cos(yaw) * 18.5;
    player.yaw = yaw;
    player.pitch = -0.06;
    player.g = 45;
    player.cameraHeight = player.eyeHeight = 46.72;
    player.verticalSpeed = 0;
    landmarkLabelsState.areLabelsOn = true;
    updateHud();
    showToast('262 ступени позади. Внизу 43 метра');
  });
}

export function leaveColonnade() {
  if (race.enabled) return;
  placementState.playerMode = 'walk';
  landmarkLabelsState.areLabelsOn = false;
  placePlayer(-452, -612, 303);
}

/** шаг по кольцу колоннады с обходом колонн */
export function moveOnColonnade(dx: number, dy: number) {
  if (race.enabled) return;
  const stepCount = Math.ceil(vectorLength(dx, dy) / 0.2) || 1;
  for (let stepIndex = 0; stepIndex < stepCount; stepIndex++) {
    let x = player.x + dx / stepCount - isaacCenter[0];
    let y = player.y + dy / stepCount - isaacCenter[1];
    for (let pass = 0; pass < 2; pass++) {
      const centerDistance = vectorLength(x, y) || 1;
      const ringScale = clamp(centerDistance, 14, 18.86) / centerDistance;
      x *= ringScale;
      y *= ringScale;
      for (const column of drumColumns) {
        const columnDx = x + isaacCenter[0] - column[0];
        const columnDy = y + isaacCenter[1] - column[1];
        const columnDistance = vectorLength(columnDx, columnDy);
        if (columnDistance < 1.22 && columnDistance > 0.001) {
          x += (columnDx / columnDistance) * (1.22 - columnDistance);
          y += (columnDy / columnDistance) * (1.22 - columnDistance);
        }
      }
    }
    player.x = x + isaacCenter[0];
    player.y = y + isaacCenter[1];
  }
}
