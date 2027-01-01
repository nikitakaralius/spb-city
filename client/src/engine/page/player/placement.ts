import { crew } from '../driving/cabin.ts';
import { race, gridJump } from '../race/mode.ts';
import { hooks } from '../../../game.ts';
import { vectorLength } from '../../shared/math/vector-length.ts';
import { tileIndexAt } from '../../shared/city/grid.ts';
import { quality } from '../boot/quality.ts';
import { timeOfDayPresets } from '../render/time-of-day.ts';
import { VIEWPOINTS } from '../city/viewpoints.ts';
import { getSpotViewpoint } from '../places/sightlines.ts';
import { queryElement } from '../boot/page-context.ts';
import { dayStateState, setTimeOfDay } from '../weather/day-state.ts';
import { isMobile } from '../render/webgl-renderer.ts';
import { coverWithSnapshot, enterCity, isVeilUp } from '../boot/enter-city.ts';
import { frameStats, qualityLevel, updateScheduler } from '../boot/quality-level.ts';
import { isWallShaderFull } from '../tiles/tile-assembly.ts';
import { areTilesReady, quickReadyRadii, tileStreamingState, tiles } from '../tiles/tile-streaming.ts';
import { movingCars } from '../traffic/street-traffic.ts';
import { collisionState, isInsideBuilding, isInsideLandmark, prepareWallSegments, pushOutOfWalls } from './collision.ts';
import { groundHeightAt, isWaterAt, roadsNear } from '../city/ground-height.ts';
import { floodState } from '../water/flood.ts';
import { enterBoat, findBoatSpot } from './boat-mode.ts';
import { leaveColonnade, standOnRoof } from './roof-mode.ts';
import { isRiverFrozen, leaveCar, startDriving, vehicleModesState } from './vehicle-modes.ts';
import { walkers } from '../people/walkers/kit.ts';
import { hudState, showToast, updateHud } from '../ui/hud.ts';
import { isAirborne, isCarried } from './air-modes.ts';
import { leaveTram } from './tram-mode.ts';
import { leaveMetro } from './metro-mode.ts';
import { renderFrameState } from '../render/render-frame.ts';
import { isMapOpen, toggleCityMap } from '../ui/city-map.ts';
import { getAddressLocator } from '../ui/place-search.ts';
import { landmarkStreamer } from '../landmarks/landmark-lod.ts';
import { Vector3 } from 'three';
import { clamp } from '../../shared/math/scalar.ts';
import type { Flag } from '../../shared/math/scalar.ts';
import type { Scene } from '../places/scene-engine.ts';
import type { Vec2 } from '../../shared/math/vec3.ts';

export type PlayerMode = 'intro' | 'walk' | 'fly' | 'boat' | 'car' | 'tram' | 'top' | 'roof' | 'sub' | 'plane' | 'glide';

/** перенос в другое место: ждёт, пока оно построится */
export interface PendingJump {
  x: number;
  y: number;
  onReady: () => void;
  /** секунд ожидания */
  waitTime: number;
  nextToastTime: number;
  startedAt?: number;
  isQuick?: boolean;
  /** режим, который попросили, пока ждали */
  modeAfter?: PlayerMode;
}

/** нажатые клавиши по KeyboardEvent.code */
export type PressedKeys = Record<string, Flag>;

export interface PlacementState {
  pendingJump: PendingJump | null;
  jumpNumber: number;
  playerMode: PlayerMode;
  pressedKeys: PressedKeys;
  hasEntered: boolean;
  isHudVisible: boolean;
}

export const placementState: PlacementState = {
  pendingJump: null,
  jumpNumber: 0,
  playerMode: 'intro',
  pressedKeys: {},
  hasEntered: false,
  isHudVisible: true,
};

export const cancelJump = () => {
  placementState.jumpNumber++;
  if (placementState.pendingJump) {
    if (landmarkStreamer) {
      landmarkStreamer.drop();
    }
    placementState.pendingJump = null;
    tileStreamingState.extraStreamCenters = [];
  }
};

export function jumpWhenReady(x: number, y: number, onReady: () => void, key?: symbol) {
  if ((crew.riding && !race.enabled) || (race.enabled && key !== gridJump)) return;
  if (frameStats) {
    frameStats.note('jump');
  }
  placementState.jumpNumber++;
  placementState.pendingJump = {
    x,
    y,
    onReady,
    waitTime: 0,
    nextToastTime: 0,
  };
  tileStreamingState.extraStreamCenters = [[x, y, Math.max(1200, 2200 * quality.r), 720, 0]];
}

/** проверяет готовность места и завершает перенос */
export function stepJump(dt: number) {
  if (!placementState.pendingJump) {
    return;
  }
  const jump = placementState.pendingJump;
  jump.waitTime += dt;
  const elapsed = performance.now() - (jump.startedAt ||= performance.now());
  const areLandmarksReady =
    !landmarkStreamer ||
    landmarkStreamer.aim(jump.x, jump.y, isMobile ? [130, 0] : [170, 420]) ||
    elapsed > (isMobile ? 2000 : 4000) ||
    (!isMobile && elapsed > 1600 && landmarkStreamer.rough(jump.x, jump.y, 170));
  if (
    (!(
      (isWallShaderFull || qualityLevel < 1 || isVeilUp || elapsed > (isMobile ? 1500 : 900)) &&
      areTilesReady(
        jump.x,
        jump.y,
        ...((!isVeilUp && elapsed > (isMobile ? 2000 : 1500)
          ? isMobile
            ? [260, 130]
            : [450, 220]
          : jump.isQuick
            ? quickReadyRadii
            : [1100, qualityLevel < 1 || isVeilUp ? 400 : 600]) as Vec2),
      )
    ) &&
      jump.waitTime < 7) ||
    (updateScheduler.on &&
      jump.waitTime < 8 &&
      ![
        [0, 0],
        [40, 40],
        [-40, 40],
        [40, -40],
        [-40, -40],
      ].every((offset) => prepareWallSegments(tileIndexAt(jump.x + offset[0], jump.y + offset[1]), 1.5))) ||
    !areLandmarksReady
  ) {
    if (jump.waitTime > 0.35 && !(jump.waitTime < jump.nextToastTime)) {
      jump.nextToastTime = jump.waitTime + 1.5;
      showToast('Строю это место');
    }
    return;
  }
  placementState.pendingJump = null;
  tileStreamingState.extraStreamCenters = [];
  if (jump.nextToastTime) {
    queryElement('#toast').classList.remove('on');
  }
  coverWithSnapshot();
  updateScheduler.fresh();
  jump.onReady();
  if (landmarkStreamer) {
    landmarkStreamer.drop();
  }
  if (jump.modeAfter && jump.modeAfter != placementState.playerMode) {
    setPlayerMode(jump.modeAfter);
  }
  renderFrameState.shouldSnapFov = 1;
}

/** игрок: x на восток, y на север, высоты в метрах, углы в радианах */
export interface Player {
  jet?: boolean;
  x: number;
  y: number;
  eyeHeight: number;
  verticalSpeed: number;
  yaw: number;
  pitch: number;
  /** высота камеры: глаза с приседанием и качкой */
  cameraHeight: number;
  bobPhase: number;
  /** высота земли под ногами */
  g: number;
  roll?: number;
  pitchOffset?: number;
  shake?: number;
  velocityX?: number;
  velocityY?: number;
  air?: boolean;
  swim?: number;
  lastStroke?: number;
  onIce?: Flag;
  /** замедление от сбитых предметов, от 0 до 1 */
  drag?: number;
  isJumpQueued?: Flag;
  wasSpaceDown?: Flag;
  isOnParapet?: Flag;
  isWallJumping?: Flag;
  boatYaw?: number;
  boatTurnRate?: number;
  boatStuckTime?: number;
  hitCooldown?: number;
  /** куда катер отворачивает от берега: -1, 0 или 1 */
  side?: number;
  shoreNormal?: number[] | null;
  /** курс и сколько секунд его держать */
  escapeCourse?: number[] | null;
  stuckCheckX?: number | null;
  stuckCheckY?: number;
  lastTramYaw?: number;
}

export const player: Player = {
  x: 0,
  y: 0,
  eyeHeight: 1.8,
  verticalSpeed: 0,
  yaw: 0,
  pitch: 0,
  cameraHeight: 1.8,
  bobPhase: 0,
  g: 0.15,
};

export let flyVelocity: Vector3;

export function resetFlight() {
  flyVelocity = new Vector3();
}

/** поворачивает игрока от близкой стены к простору */
function turnToOpenView() {
  const freeDistance = (angle: number) => {
    let distance = 2;
    for (
      ;
      distance < 40 && !isInsideBuilding(player.x + Math.sin(angle) * distance, player.y + Math.cos(angle) * distance);
      distance += distance < 12 ? 2 : 5
    ) {}
    return distance;
  };
  if (freeDistance(player.yaw) >= 14) {
    return;
  }
  let bestScore = -1;
  let bestYaw = player.yaw;
  for (let i = 0; i < 24; i++) {
    const turn = ((i & 1 ? 1 : -1) * Math.ceil(i / 2) * Math.PI) / 12;
    const score =
      Math.min(
        38,
        freeDistance(player.yaw + turn) + freeDistance(player.yaw + turn + 0.18) * 0.3 + freeDistance(player.yaw + turn - 0.18) * 0.3,
      ) -
      Math.abs(turn) * 3;
    if (score > bestScore) {
      bestScore = score;
      bestYaw = player.yaw + turn;
    }
  }
  player.yaw = bestYaw;
}

/** отводит игрока от домов до двух метров */
export function stepAwayFromWalls() {
  let awayX = 0;
  let awayY = 0;
  for (let i = 0; i < 16; i++) {
    const angle = i * 0.3927;
    for (const radius of [1.2, 2.4]) {
      if (isInsideBuilding(player.x + Math.sin(angle) * radius, player.y + Math.cos(angle) * radius)) {
        awayX -= Math.sin(angle) / radius;
        awayY -= Math.cos(angle) / radius;
      }
    }
  }
  const awayLength = vectorLength(awayX, awayY);
  if (!(awayLength < 0.4)) {
    for (let step = 2.4; step > 0.5; step -= 0.6) {
      const x = player.x + (awayX / awayLength) * step;
      const y = player.y + (awayY / awayLength) * step;
      if (!isInsideBuilding(x, y) && groundHeightAt(x, y, 30) !== null) {
        player.x = x;
        player.y = y;
        break;
      }
    }
  }
}

/** ставит игрока в точку, ищет свободное место рядом */
export function placePlayer(x: number, y: number, yawDegrees: number, flyHeight?: number) {
  if (race.enabled) return;
  const requestedX = x;
  const requestedY = y;
  if (!flyHeight && (isInsideBuilding(x, y) || isInsideLandmark(x, y))) {
    t: for (let radius = 2; radius < 160; radius += 2) {
      for (let i = 0; i < 20; i++) {
        const candidateX = x + Math.cos(i * 0.31416) * radius;
        const candidateY = y + Math.sin(i * 0.31416) * radius;
        if (
          groundHeightAt(candidateX, candidateY, 30) !== null &&
          ![
            [0, 0],
            [1, 0],
            [-1, 0],
            [0, 1],
            [0, -1],
          ].some(([dx, dy]) => isInsideBuilding(candidateX + dx, candidateY + dy) || isInsideLandmark(candidateX + dx, candidateY + dy))
        ) {
          x = candidateX;
          y = candidateY;
          break t;
        }
      }
    }
  }
  player.x = x;
  player.y = y;
  player.yaw = ((yawDegrees || 0) * Math.PI) / 180;
  player.pitch = 0.04;
  player.verticalSpeed = 0;
  if (
    placementState.playerMode == 'boat' ||
    placementState.playerMode == 'intro' ||
    placementState.playerMode == 'car' ||
    placementState.playerMode == 'tram' ||
    placementState.playerMode == 'top' ||
    placementState.playerMode == 'roof' ||
    isCarried(placementState.playerMode)
  ) {
    placementState.playerMode = 'walk';
  }
  if (flyHeight) {
    placementState.playerMode = 'fly';
    player.eyeHeight = flyHeight;
  } else {
    let groundHeight = groundHeightAt(x, y, 30);
    if (groundHeight === null) {
      for (let radius = 4; radius < 400 && groundHeight === null; radius += 4) {
        for (let i = 0; i < 16; i++) {
          const candidateX = x + Math.cos(i * 0.3927) * radius;
          const candidateY = y + Math.sin(i * 0.3927) * radius;
          groundHeight = groundHeightAt(candidateX, candidateY, 30);
          if (groundHeight !== null) {
            player.x = candidateX;
            player.y = candidateY;
            break;
          }
        }
      }
      if (groundHeight === null && !flyHeight && !isRiverFrozen() && placementState.playerMode == 'walk') {
        const boatSpot = findBoatSpot(x, y, player.yaw);
        if (boatSpot) {
          enterBoat(boatSpot);
          return showToast('Берег далеко, дальше на катере');
        }
      }
    }
    player.g = groundHeight ?? 0.15;
    [player.x, player.y] = pushOutOfWalls(player.x, player.y, 0.45);
    turnToOpenView();
    if (placementState.playerMode == 'walk') {
      stepAwayFromWalls();
    }
    {
      const viewpoint = VIEWPOINTS.find((candidate) => candidate[1] == requestedX && candidate[2] == requestedY);
      if (viewpoint && viewpoint[4]) {
        player.pitch = viewpoint[4];
      }
    }
    player.eyeHeight = placementState.playerMode == 'fly' ? Math.max(player.eyeHeight, 40) : player.g + 1.72;
  }
  flyVelocity.set(0, 0, 0);
  movingCars.length = 0;
  walkers.length = 0;
  updateHud();
}

export const requestMode = (mode: PlayerMode) => {
  if (race.enabled) return;
  if (isCarried(placementState.playerMode) || !hooks.allows(mode, placementState.playerMode)) {
    return;
  }
  vehicleModesState.isCarRequested = 0;
  if (frameStats) {
    frameStats.note(mode);
  }
  placementState.jumpNumber++;
  if (placementState.pendingJump) {
    placementState.pendingJump.modeAfter = mode;
  }
  setPlayerMode(mode);
};

/** меняет режим передвижения и расставляет игрока */
export function setPlayerMode(mode: PlayerMode): unknown {
  if(crew.riding && !race.enabled){ if(mode==="car" || mode==="walk")crew.exit(); return; }
  if (race.enabled) return;
  if (placementState.playerMode == 'sub') {
    return leaveMetro(mode);
  }
  if (
    !(
      placementState.playerMode == 'roof' &&
      mode != 'fly' &&
      ((placementState.playerMode = 'walk'), placePlayer(player.x, player.y, (player.yaw * 180) / Math.PI), mode == 'walk')
    ) &&
    !(placementState.playerMode == 'top' && mode != 'fly' && (leaveColonnade(), mode == 'walk'))
  ) {
    if (placementState.playerMode == 'tram' && mode == 'walk') {
      return leaveTram();
    }
    if (floodState.waterLevel > 0.9 && (mode == 'walk' || mode == 'car')) {
      if (placementState.playerMode == 'boat') {
        return showToast('Улицы под водой: можно плыть или лететь');
      }
      mode = 'boat';
    }
    if (mode == 'car') {
      return placementState.playerMode == 'car' ? 0 : startDriving();
    }
    if (placementState.playerMode == 'car' && mode == 'walk') {
      return leaveCar();
    }
    if (mode == 'boat') {
      if (placementState.playerMode == 'boat') {
        return;
      }
      const boatSpot = findBoatSpot();
      return boatSpot
        ? vectorLength(boatSpot[0] - player.x, boatSpot[1] - player.y) < 130 || floodState.waterLevel > 0.9
          ? enterBoat(boatSpot)
          : jumpWhenReady(boatSpot[0], boatSpot[1], () => enterBoat(boatSpot))
        : showToast('Рядом нет воды, где пройдёт катер');
    } else if (placementState.playerMode == 'boat' || (isAirborne(placementState.playerMode) && mode == 'walk')) {
      placementState.playerMode = mode;
      const yawDegrees = (player.yaw * 180) / Math.PI;
      if (mode == 'walk') {
        return placePlayer(player.x, player.y, yawDegrees);
      }
    }
    if (mode == 'fly') {
      player.eyeHeight = Math.max(player.eyeHeight, player.g + 6);
      player.verticalSpeed = 0;
      flyVelocity.set(0, 3, 0);
    }
    placementState.playerMode = mode;
    updateHud();
  }
}

/** переносит к находке на удобную точку обзора */
export function goToPlace(place: Scene) {
  if (race.enabled) return;
  enterCity();
  if (place.win === 1 && !timeOfDayPresets[dayStateState.timeOfDayKey].win) {
    setTimeOfDay('frost');
  } else if (place.win === 0 && timeOfDayPresets[dayStateState.timeOfDayKey].win) {
    setTimeOfDay('day');
  }
  if (place.timeOfDay && !place.when!(dayStateState.timeOfDayKey)) {
    setTimeOfDay(place.timeOfDay);
  }

  if (isMapOpen) {
    toggleCityMap(false);
  }
  let viewpoint = getSpotViewpoint(place);
  jumpWhenReady(viewpoint[0], viewpoint[1], () => {
    hudState.placeScenes.pin(place);
    if (innerWidth < innerHeight * 0.8 && !place.roof && !place.z) {
      const placeX = place.x;
      const placeY = place.y;
      const distance = vectorLength(viewpoint[0] - placeX, viewpoint[1] - placeY);
      const isStandable = (x: number, y: number) => {
        const pushedPoint = pushOutOfWalls(x, y, 0.8);
        return (
          !isInsideBuilding(x, y) &&
          !isInsideLandmark(x, y) &&
          groundHeightAt(x, y, 30) !== null &&
          vectorLength(pushedPoint[0] - x, pushedPoint[1] - y) < 0.02
        );
      };
      const isHiddenByTrees = (stepBack: number) => {
        const x = placeX + (viewpoint[0] - placeX) * stepBack;
        const y = placeY + (viewpoint[1] - placeY) * stepBack;
        const directionX = (placeX - viewpoint[0]) / distance;
        const directionY = (placeY - viewpoint[1]) / distance;
        return [...tiles.values()].some(
          (tile) =>
            tile.trees &&
            Math.abs(tile.originX + 250 - x) < 300 &&
            Math.abs(tile.originY + 250 - y) < 300 &&
            (() => {
              for (let i = 0; i < tile.trees.length; i += 2) {
                const dx = tile.originX + tile.trees[i] - x;
                const dy = tile.originY - tile.trees[i + 1] - y;
                const along = dx * directionX + dy * directionY;
                const across = Math.abs(dx * directionY - dy * directionX);
                if (along > -0.6 && along < distance * (stepBack - 1) + 3 && across < Math.max(0.8, Math.min(along * 0.45, 1.6))) {
                  return true;
                }
              }
            })(),
        );
      };
      if (distance < 16) {
        for (let stepBack = 1.5; stepBack > 1.1; stepBack -= 0.1) {
          let isClear = !isHiddenByTrees(stepBack);
          for (let partialStep = 1; partialStep <= stepBack + 0.12 && isClear; partialStep += 0.06) {
            isClear = isStandable(placeX + (viewpoint[0] - placeX) * partialStep, placeY + (viewpoint[1] - placeY) * partialStep);
          }
          if (isClear) {
            viewpoint = [
              placeX + (viewpoint[0] - placeX) * stepBack,
              placeY + (viewpoint[1] - placeY) * stepBack,
              viewpoint[2],
              viewpoint[3],
            ];
            break;
          }
        }
      }
      if (place.aimOffset) {
        viewpoint = [
          viewpoint[0],
          viewpoint[1],
          viewpoint[2] + Math.atan2(place.aimOffset, vectorLength(viewpoint[0] - placeX, viewpoint[1] - placeY)) * 57.3,
          viewpoint[3],
        ];
      }
    }
    placementState.playerMode = 'walk';
    placePlayer(viewpoint[0], viewpoint[1], viewpoint[2]);
    if (!isInsideBuilding(viewpoint[0], viewpoint[1]) && !isInsideLandmark(viewpoint[0], viewpoint[1])) {
      player.x = viewpoint[0];
      player.y = viewpoint[1];
    }
    player.yaw = (viewpoint[2] * Math.PI) / 180;
    player.pitch = ((viewpoint[3] || 0) * Math.PI) / 180;
    if (place.roof) {
      standOnRoof([viewpoint[0], viewpoint[1], place.z!]);
      player.yaw = (viewpoint[2] * Math.PI) / 180;
      player.pitch = ((viewpoint[3] || 0) * Math.PI) / 180;
    }
    updateHud();
  });
}

/** ближайшее место без стен, воды, дорог и сценок */
export const findClearSpot = (centerX: number, centerY: number, clearRadius: number) => {
  for (let radius = 0; radius < 90; radius += 4) {
    for (let angle = 0; angle < 6.28; angle += radius ? 4 / radius : 7) {
      const x = centerX + Math.cos(angle) * radius;
      const y = centerY + Math.sin(angle) * radius;
      let isClear = true;
      for (let probeIndex = 0; probeIndex < 9 && isClear; probeIndex++) {
        const probeRadius = probeIndex ? clearRadius : 0;
        const probeAngle = probeIndex * 0.7854;
        const probeX = x + Math.cos(probeAngle) * probeRadius;
        const probeY = y + Math.sin(probeAngle) * probeRadius;
        isClear = !isInsideBuilding(probeX, probeY) && !isWaterAt(probeX, probeY) && !isInsideLandmark(probeX, probeY);
      }
      if (isClear) {
        for (const wallSegment of collisionState.landmarkSegments) {
          if (squaredDistanceToSegment(wallSegment, x, y) < clearRadius * clearRadius) {
            isClear = false;
            break;
          }
        }
      }
      if (isClear) {
        for (const road of roadsNear(x, y, 1)) {
          if (road.roadClass > 4 || (road.roadClass == 0 && false)) {
            continue;
          }
          const points = road.points;
          for (let i = 0; i < points.length - 2; i += 2) {
            if (
              squaredDistanceToSegment([points[i], points[i + 1], points[i + 2], points[i + 3]], x, y) <
              (road.w / 2 + clearRadius) ** 2
            ) {
              isClear = false;
              break;
            }
          }
          if (!isClear) {
            break;
          }
        }
      }
      if (isClear) {
        for (const scene of hudState.placeScenes.entries) {
          if (
            !scene.description.moving &&
            vectorLength(scene.description.x - x, scene.description.y - y) < clearRadius + (scene.description.clear || 4)
          ) {
            isClear = false;
            break;
          }
        }
      }
      if (isClear) {
        return [x, y];
      }
    }
  }
  return null;
};

const squaredDistanceToSegment = (segment: ArrayLike<number>, x: number, y: number) => {
  const dx = segment[2] - segment[0];
  const dy = segment[3] - segment[1];
  const t = clamp(((x - segment[0]) * dx + (y - segment[1]) * dy) / (dx * dx + dy * dy + 1e-9), 0, 1);
  return (segment[0] + dx * t - x) ** 2 + (segment[1] + dy * t - y) ** 2;
};

export function goToNearestFind() {
  if (race.enabled) return;
  const unfoundPlaces = hudState.placeScenes.entries
    .map((scene) => scene.description)
    .filter((place) => !place.hidden && hudState.placeScenes.on(place) && !hudState.placeScenes.found[place.id])
    .sort(
      (placeA, placeB) => vectorLength(placeA.x - player.x, placeA.y - player.y) - vectorLength(placeB.x - player.x, placeB.y - player.y),
    );
  if (unfoundPlaces[0]) {
    goToPlace(unfoundPlaces[0]);
  } else {
    showToast('Все находки уже найдены', 3000);
  }
}

/** ставит игрока на улице лицом к дому */
export function goToBuilding(buildingIndex: number) {
  if (race.enabled) return;
  const addressSpot = getAddressLocator().spot(buildingIndex);
  if (addressSpot) {
    return jumpWhenReady(addressSpot.x, addressSpot.y, () => {
      placementState.playerMode = 'walk';
      placePlayer(addressSpot.x, addressSpot.y, 0);
      player.yaw = Math.atan2(addressSpot.facadeX - player.x, addressSpot.facadeY - player.y);
      player.pitch =
        addressSpot.pitch ?? clamp(0.3 - vectorLength(addressSpot.facadeX - player.x, addressSpot.facadeY - player.y) * 0.008, 0.06, 0.2);
      updateHud();
    });
  }
  const buildings = tileStreamingState.city.buildings;
  const ringStart = buildings.ring[buildings.firstRing[buildingIndex]];
  const ringEnd = buildings.ring[buildings.firstRing[buildingIndex] + 1];
  let centerX = 0;
  let centerY = 0;
  for (let pointIndex = ringStart; pointIndex < ringEnd; pointIndex++) {
    centerX += buildings.pointX[pointIndex] / (ringEnd - ringStart);
    centerY += buildings.pointY[pointIndex] / (ringEnd - ringStart);
  }
  let nearestDistance = 1000000000;
  let standPoint = [centerX + 20, centerY];
  const streetName = tileStreamingState.city.names[buildings.street[buildingIndex] - 1];
  for (const isOwnStreetOnly of [1, 0]) {
    for (const road of roadsNear(centerX, centerY, 1)) {
      if (
        road.roadClass == 6 ||
        road.roadClass == 5 ||
        road.roadClass == 0 ||
        (isOwnStreetOnly && tileStreamingState.city.names[road.nameIndex - 1] != streetName)
      ) {
        continue;
      }
      const points = road.points;
      for (let i = 0; i < points.length - 2; i += 2) {
        const dx = points[i + 2] - points[i];
        const dy = points[i + 3] - points[i + 1];
        const t = clamp(((centerX - points[i]) * dx + (centerY - points[i + 1]) * dy) / (dx * dx + dy * dy + 1e-9), 0, 1);
        const roadX = points[i] + dx * t;
        const roadY = points[i + 1] + dy * t;
        const distance = vectorLength(roadX - centerX, roadY - centerY);
        if (distance < nearestDistance) {
          const pieceLength = vectorLength(dx, dy) || 1;
          const side = (centerX - roadX) * -dy + (centerY - roadY) * dx > 0 ? -1 : 1;
          const roadOffset = road.w / 2 + 1.2;
          nearestDistance = distance;
          standPoint = [roadX - (dy / pieceLength) * roadOffset * side, roadY + (dx / pieceLength) * roadOffset * side];
        }
      }
    }
    if (nearestDistance < 160) {
      break;
    }
  }
  const isPathClear = (startX: number, startY: number, endX: number, endY: number) => {
    const pathLength = vectorLength(endX - startX, endY - startY);
    for (let passed = 0; passed < pathLength - 1; passed += 1.5) {
      if (isInsideBuilding(startX + ((endX - startX) * passed) / pathLength, startY + ((endY - startY) * passed) / pathLength)) {
        return false;
      }
    }
    return true;
  };
  const facades: number[][] = [];
  let lookPoint = [centerX, centerY];
  let isFacadeFound = false;
  for (let pointIndex = ringStart; pointIndex < ringEnd; pointIndex++) {
    const nextPoint = pointIndex + 1 < ringEnd ? pointIndex + 1 : ringStart;
    const dx = buildings.pointX[nextPoint] - buildings.pointX[pointIndex];
    const dy = buildings.pointY[nextPoint] - buildings.pointY[pointIndex];
    const wallLength = vectorLength(dx, dy);
    if (wallLength > 5) {
      facades.push([
        wallLength,
        (buildings.pointX[pointIndex] + buildings.pointX[nextPoint]) / 2,
        (buildings.pointY[pointIndex] + buildings.pointY[nextPoint]) / 2,
        dy / wallLength,
        -dx / wallLength,
      ]);
    }
  }
  facades.sort((facadeA, facadeB) => facadeB[0] - facadeA[0]);
  facades.length = Math.min(facades.length, 12);
  for (const facade of facades) {
    if (isInsideBuilding(facade[1] + facade[3], facade[2] + facade[4])) {
      facade[3] = -facade[3];
      facade[4] = -facade[4];
    }
    if (
      !isFacadeFound &&
      vectorLength(facade[1] - standPoint[0], facade[2] - standPoint[1]) < 45 &&
      (standPoint[0] - facade[1]) * facade[3] + (standPoint[1] - facade[2]) * facade[4] > 3 &&
      isPathClear(standPoint[0], standPoint[1], facade[1] + facade[3], facade[2] + facade[4])
    ) {
      isFacadeFound = true;
      lookPoint = [facade[1], facade[2]];
    }
  }
  if (!isFacadeFound) {
    let bestScore = -1000000000;
    const roadPoint = standPoint;
    for (const facade of facades) {
      for (const standDistance of [18, 14, 10, 7]) {
        const x = facade[1] + facade[3] * standDistance;
        const y = facade[2] + facade[4] * standDistance;
        if (
          isInsideBuilding(x, y) ||
          groundHeightAt(x, y, 30) === null ||
          !isPathClear(x, y, facade[1] + facade[3], facade[2] + facade[4])
        ) {
          continue;
        }
        const score = standDistance * 0.6 + Math.min(facade[0], 40) * 0.4 - vectorLength(x - roadPoint[0], y - roadPoint[1]) * 0.12;
        if (score > bestScore) {
          bestScore = score;
          standPoint = [x, y];
          lookPoint = [facade[1], facade[2]];
        }
        break;
      }
    }
  }
  jumpWhenReady(standPoint[0], standPoint[1], () => {
    placementState.playerMode = 'walk';
    placePlayer(standPoint[0], standPoint[1], (Math.atan2(lookPoint[0] - standPoint[0], lookPoint[1] - standPoint[1]) * 180) / Math.PI);
    player.pitch = 0.12;
    updateHud();
  });
}
