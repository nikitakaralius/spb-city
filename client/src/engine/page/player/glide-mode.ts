import { race } from '../race/mode.ts';
import { Vector3 } from 'three';
import { hooks } from '../../../game.ts';
import { clamp, lerp } from '../../shared/math/scalar.ts';
import { floodState } from '../water/flood.ts';
import { updateHud } from '../ui/hud.ts';
import { pushOutOfWalls } from './collision.ts';
import { createFlight } from './glide/flight.ts';
import { placementState, player } from './placement.ts';
import { leaveOwnMode, rideState } from './ride-mode.ts';
import { createChase } from './ride/chase.ts';
import { roofWalker, standOnRoof } from './roof-mode.ts';
import { isSolidAt, surfaceAt } from './solid-top.ts';
import { citySound } from './surroundings.ts';
import type { FlightStart, FlightState } from './glide/flight.ts';
import type { BodySpot } from './ride/camera.ts';

const EYES = 1.72;
const BEHIND = { distance: 9.5, up: 2.6 };
const BEHIND_FALLING = { distance: 6, up: 1.6 };
const LEAN = 0.15;
const FLY_IN = 3.5;
const SETTLED = 0.01;
const FARTHEST_START = 150;

/** прыжок с крыши: ниже этой высоты купол не раскрыть */
const LOWEST_JUMP = 5;
const OPENING = 0.4;
const ROOF_JUMP = { speed: 7 };

/** кто ни разу не тронул парашют, тому он раскроется сам */
const SELF_OPENING = 70;

let flight: ReturnType<typeof createFlight> | null = null;
let isHandled = false;

const chase = createChase(isSolidAt);

/** где камера была в прошлом кадре и насколько она ещё не долетела до нового места */
const lastCamera = new Vector3();
const cameraOffset = new Vector3();
let isMoving = false;

const followFlight = ({ x, y, height }: BodySpot) => {
  player.x = x;
  player.y = y;
  player.g = height;
  player.eyeHeight = player.cameraHeight = height + EYES;
};

/** полёт или null: { isOpen, canopy, bank, speed, sink, above, course } */
export const currentGlider = () => (flight && placementState.playerMode == 'glide' ? flight.state : null);

/** isOpen: false начинает со свободного падения */
export function startGlide({ x, y, height, yaw, ...start }: FlightStart) {
  if (race.enabled) return;
  const wasRiding = placementState.playerMode == 'plane';
  leaveOwnMode();
  flight = createFlight({ x, y, height, yaw, opening: OPENING, ...start }, { surfaceAt });
  isHandled = false;
  followFlight(flight.state);
  if (wasRiding) {
    lastCamera.copy(rideState.camera);
  } else {
    player.yaw = yaw;
    lastCamera.set(x, player.cameraHeight, -y);
  }
  chase.reset();
  isMoving = true;
  placementState.playerMode = 'glide';
  updateHud();
}

const isFalling = () => (placementState.playerMode == 'roof' ? roofWalker.air : placementState.playerMode == 'walk' && player.air && !player.swim);

/** падает ли игрок с такой высоты, что купол успеет раскрыться */
export function canOpenGlider() {
  const height = player.eyeHeight - EYES;
  return isFalling() && height - surfaceAt(player.x, player.y, height).height >= LOWEST_JUMP;
}

/** раскрывает параплан в падении; возвращает, получилось ли */
export function openGlider() {
  if (!canOpenGlider()) {
    return false;
  }
  startGlide({ x: player.x, y: player.y, height: player.eyeHeight - EYES, yaw: player.yaw, sink: Math.max(0, -player.verticalSpeed), ...ROOF_JUMP });
  return true;
}

/** складывает купол в полёте или раскрывает его снова */
export function toggleGlider() {
  if (!currentGlider()) {
    return;
  }
  isHandled = true;
  if (flight!.state.isOpen) {
    flight!.close();
  } else {
    flight!.open();
  }
}

const landOnRoof = ({ x, y, height, sink }: FlightState) => {
  const { pitch } = player;
  standOnRoof([x, y, height]);
  player.pitch = pitch;
  hooks.player.land(sink);
};

const landOnStreet = ({ x, y, height, sink }: FlightState) => {
  placementState.playerMode = 'walk';
  player.g = height;
  [player.x, player.y] = pushOutOfWalls(x, y, 0.45);
  player.eyeHeight = player.cameraHeight = height + EYES;
  player.verticalSpeed = 0;
  player.shake = 0.12;
  citySound.step('');
  updateHud();
  hooks.player.land(sink);
};

/** над водой дальше действует ходьба: она роняет в воду и включает плавание, а зимой ставит на лёд */
const landOnWater = ({ sink }: FlightState) => {
  placementState.playerMode = 'walk';
  player.g = floodState.waterLevel;
  player.air = true;
  player.verticalSpeed = -sink;
  updateHud();
};

const LANDINGS = { roof: landOnRoof, ground: landOnStreet, water: landOnWater };

export function stepGlide(dt: number, forward: number, sideways: number) {
  if (!isHandled && flight!.state.above < SELF_OPENING) {
    flight!.open();
  }
  const { turned, landed } = flight!.step(dt, {
    turn: clamp(sideways, -1, 1),
    pitch: clamp(forward, -1, 1),
    look: player.yaw,
    gaze: player.pitch,
  });
  player.yaw += turned;
  followFlight(flight!.state);
  if (landed) {
    player.wasSpaceDown = placementState.pressedKeys.Space;
    LANDINGS[landed as keyof typeof LANDINGS](flight!.state);
    flight = null;
    isMoving = true;
  }
}

/** ставит камеру за спину летящего, а после прыжка и посадки плавно ведёт её на новое место */
export function placeGlideCamera(dt: number, position: Vector3, pose: { roll: number }) {
  if (placementState.playerMode == 'glide') {
    const { x, y, height, canopy } = flight!.state;
    const view = chase.step(dt, { x, y, height }, { yaw: player.yaw, pitch: player.pitch, distance: lerp(BEHIND_FALLING.distance, BEHIND.distance, canopy), up: lerp(BEHIND_FALLING.up, BEHIND.up, canopy) });
    position.set(view.x, view.height, -view.y);
    pose.roll -= flight!.state.bank * LEAN;
  }
  if (isMoving) {
    cameraOffset.copy(lastCamera).sub(position);
    if (cameraOffset.length() > FARTHEST_START) {
      cameraOffset.set(0, 0, 0);
    }
    isMoving = false;
  }
  cameraOffset.multiplyScalar(cameraOffset.length() < SETTLED ? 0 : Math.exp(-dt * FLY_IN));
  position.add(cameraOffset);
  lastCamera.copy(position);
}
