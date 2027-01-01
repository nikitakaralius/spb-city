import { crew } from '../driving/cabin.ts';
import { race } from '../race/mode.ts';
import * as THREE from 'three';
import { hooks } from '../../../game.ts';
import { tileIndexAt } from '../../shared/city/grid.ts';
import { vectorLength } from '../../shared/math/vector-length.ts';
import { createPlayerCar } from './car-drive.ts';
import { createCarDelivery, isBesideCar } from './car-drive/delivery.ts';
import { createFleet } from './car-drive/fleet.ts';
import { exterior } from '../driving/garage.ts';
import { urlParams } from '../boot/page-context.ts';
import { currentSky } from '../weather/day-state.ts';
import { sharedUniforms } from '../render/shared-uniforms.ts';
import { isMobile, renderer } from '../render/webgl-renderer.ts';
import { createMaterial } from '../render/materials.ts';
import { coverWithSnapshot } from '../boot/enter-city.ts';
import { addMesh, scene } from '../render/mesh-registry.ts';
import { areTilesReady, detailTiles, tiles } from '../tiles/tile-streaming.ts';
import { isOnTramRails, movingCars, roadDirectionAt, standingCars, streetTrafficState } from '../traffic/street-traffic.ts';
import { placementState, player, setPlayerMode } from './placement.ts';
import { propGeometries } from '../props/prop-geometries.ts';
import { isInsideBuilding, wallSegmentsOf } from './collision.ts';
import { vehicleGroundAt, roadsNear } from '../city/ground-height.ts';
import { floodState } from '../water/flood.ts';
import { walkers } from '../people/walkers/kit.ts';
import { hudState, showToast, updateHud } from '../ui/hud.ts';
import { citySound } from './surroundings.ts';
import { postPipeline } from '../render/post-processing.ts';
import type { PlayerCar } from './car-drive.ts';
import type { Fleet } from './car-drive/fleet.ts';
import type { CarState } from './car-drive/state.ts';

const CAR_MARK_TIME = 8000;

export const vehicleModesState = {
  isCarRequested: 0,
  carMarkedUntil: 0,
};

export const isRiverFrozen = () => currentSky.win > 0.5 && floodState.waterLevel < -1;

export let playerCar: PlayerCar;

export let carState: CarState;

export let isCarEnabled: boolean;

/** общие машины боя, в городе пусто: там у игрока одна своя */
export let fleet: Fleet;

let deliverCar: ReturnType<typeof createCarDelivery>;

export function startPlayerCar() {
  playerCar = createPlayerCar({
    THREE,
    sharedUniforms,
    player,
    up: (texture) => renderer.initTexture(texture),
    createMaterial: (...shaderArgs) => createMaterial(...shaderArgs),
    add: (...meshArgs) => addMesh(...meshArgs),
    get scene() {
      return scene;
    },
    roadsNear: (x: number, y: number, tileRadius: number) => roadsNear(x, y, tileRadius),
    ground: (x: number, y: number, maxHeight: number) => vehicleGroundAt(x, y, maxHeight),
    isInsideBuilding: (x: number, y: number) => isInsideBuilding(x, y),
    tileOf: tileIndexAt,
    segs: (tileIndex: number) => wallSegmentsOf(tileIndex),
    detailTiles,
    tiles,
    get cars() {
      return movingCars;
    },
    get still() {
      return standingCars;
    },
    get people() {
      return walkers;
    },
    trams: () => streetTrafficState.trams,
    near: (x: number, y: number, farRadius: number, nearRadius) => areTilesReady(x, y, farRadius, nearRadius),
    roadDirectionAt: (x: number, y: number) => roadDirectionAt(x, y),
    isOnTramRails: (x: number, y: number) => isOnTramRails(x, y),
    own: (...motionArgs) => postPipeline.own(...motionArgs),
    propGeometries,
    gatherSceneryPosts: (x, y, radius, height) =>
      hudState.placeScenes && hudState.placeScenes.sols && hudState.placeScenes.sols(x, y, radius, height),
    isMobile,
    toast: (...toastArgs) => showToast(...toastArgs),
    updateHud: () => updateHud(),
    bump: (strength) => citySound && citySound.bump && citySound.bump(strength),
    honk: (pan) => citySound && citySound.hit && citySound.hit('horn', pan),
    getAudioContext: () => citySound && citySound.audioContext,
    out: () => citySound && citySound.out,
    isSoundOn: () => citySound && citySound.on !== false,
  });
  carState = playerCar.carState;
  isCarEnabled = urlParams.get('car') != '0';
  deliverCar = createCarDelivery({
    getParkedCar: () => playerCar.parkedCar,
    isReady: ({ x, y }) => areTilesReady(x, y, 300, 150),
    parkNear: ({ x, y }) => playerCar.park(x, y, player.yaw, player.g),
    onDelivered: markCar,
  });
  fleet = createFleet({
    car: playerCar,
    still: standingCars,
    player,
    ground: vehicleGroundAt,
    clearParked: (bodies) => hooks.crash.clearParked(bodies),
    dress: (body) => {
      exterior(body);
      body.isBodyHidden = false;
    },
    canSit: () => !crew.riding && placementState.playerMode == 'walk',
    sit: takeSeat,
  });
}

const isBesideOwnCar = () => !!playerCar.parkedCar && isBesideCar(playerCar.parkedCar, player);

export const canBoardCar = () => placementState.playerMode == 'walk' && isBesideOwnCar();

export const isCarMarked = () => performance.now() < vehicleModesState.carMarkedUntil;

const markCar = () => {
  vehicleModesState.carMarkedUntil = performance.now() + CAR_MARK_TIME;
};

function pointAtCar() {
  if (!playerCar.parkedCar) {
    return showToast(hooks.battle ? 'Свободных машин нет' : 'Рядом нет дороги');
  }
  markCar();
  showToast(`Машина в ${Math.round(vectorLength(playerCar.parkedCar.x - player.x, playerCar.parkedCar.y - player.y))} м, подойди к ней`);
}

function takeSeat() {
  coverWithSnapshot();
  vehicleModesState.isCarRequested = 0;
  playerCar.board();
  placementState.playerMode = 'car';
  updateHud();
}

/** сажает в машину, если игрок стоит рядом, иначе показывает, где она */
export function startDriving(): void {
  if(crew.riding)return;
  if (race.enabled) return;
  if (placementState.playerMode != 'walk') {
    markCar();
    return setPlayerMode('walk') as void;
  }
  if (!isBesideOwnCar()) {
    return pointAtCar();
  }
  if (hooks.battle) {
    if (fleet.mayBoard()) {
      fleet.board(fleet.near);
    }
    return;
  }
  if (!playerCar.isReady) {
    if (!vehicleModesState.isCarRequested) {
      vehicleModesState.isCarRequested = 1;
      setTimeout(() => vehicleModesState.isCarRequested && showToast('Завожу'), 350);
    }
    return;
  }
  takeSeat();
}

export function leaveCar() {
  if (race.enabled) return;
  const standSpot = playerCar.stand();
  playerCar.leave();
  placementState.playerMode = 'walk';
  player.x = standSpot[0];
  player.y = standSpot[1];
  player.g = standSpot[2];
  player.eyeHeight = player.cameraHeight = player.g + 1.72;
  player.verticalSpeed = 0;
  player.pitch = 0.04;
  updateHud();
}

export const returnCarToRoad = () => {
  if (race.enabled || crew.riding) return;
  coverWithSnapshot(500);
  playerCar.back();
};

function stepRide(dt: number) {
  if (placementState.playerMode != 'car') {
    playerCar.leave();
    return;
  }
  playerCar.horn(!!(placementState.pressedKeys.KeyC || placementState.pressedKeys.Horn));
  playerCar.stepSound(dt);
}

export function stepCar(dt: number) {
  if (vehicleModesState.isCarRequested && !canBoardCar()) {
    vehicleModesState.isCarRequested = 0;
  }
  if (canBoardCar() && playerCar.prep() && vehicleModesState.isCarRequested) {
    startDriving();
  }
  if (playerCar.on && !crew.riding) {
    stepRide(dt);
  }
  if (hooks.battle) {
    fleet.step(dt);
  } else if (!race.enabled && !crew.riding && isCarEnabled && !placementState.pendingJump) {
    deliverCar(dt, { mode: placementState.playerMode, x: player.x, y: player.y });
  }
}
