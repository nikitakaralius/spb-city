import { crew } from '../../driving/cabin.ts';
import { race, type GridSlot } from '../../race/mode.ts';
import { vectorLength } from '../../../shared/math/vector-length.ts';
import { pushCircleOut } from './contacts.ts';
import { CAR_TOP_SPEED } from './state.ts';
import type { CarGame, PlayerCar } from '../car-drive.ts';
import type { CarSound } from './car-sound.ts';
import type { Cockpit } from './cockpit-build.ts';
import type { Contacts } from './contacts.ts';
import type { DriverView } from './driver-view.ts';
import type { GatherCollision } from './gather-collision.ts';
import type { createSpawnSpotFinder } from './spawn-spot.ts';
import type { DrivingState } from './state.ts';

const STEP_ASIDE = 6;

/** где стоит машина: появление, возврат на дорогу, парковка и выход из неё */
export function createCarPlacement({ game, car, driving, contacts, gatherCollision, findSpawnSpot, view, cockpit, sound }: {
  game: CarGame;
  car: PlayerCar;
  driving: DrivingState;
  contacts: Contacts;
  gatherCollision: GatherCollision;
  findSpawnSpot: ReturnType<typeof createSpawnSpotFinder>;
  view: DriverView;
  cockpit: Cockpit;
  sound: CarSound;
}) {
  const { player } = game;
  const carState = car.carState;
  const resetCarAt = (spot: number[]) => {
    carState.placement = (carState.placement ?? 0) + 1;
    carState.brakeHold = false;
    carState.isHandbrakeOn = carState.isBraking = carState.throttle = carState.shiftTime = 0;
    carState.x = spot[0];
    carState.y = spot[1];
    carState.a = spot[2];
    carState.g = spot[3];
    carState.speed =
      carState.sideSpeed =
      carState.w =
      carState.steerAngle =
      carState.forwardAcceleration =
      carState.pitch =
      carState.pitchSpeed =
      carState.r =
      carState.rollSpeed =
      carState.heave =
      carState.heaveSpeed =
      carState.slopePitch =
      carState.slopeRoll =
        0;
    carState.gear = 1;
    carState.rpm = 900;
    carState.look = 0;
    driving.sinceLookTime = 9;
    player.yaw = driving.lastYaw = carState.a;
    player.pitch = -0.09;
    driving.safeX = carState.x;
    driving.safeY = carState.y;
    driving.safeHeading = carState.a;
    driving.safeGround = carState.g;
    driving.safeDistance = 0;
    driving.stuckTime = 0;
    car.stuck = false;
    car.turnSignal = 0;
    view.syncPlayerToCar();
  };
  const clearTraffic = (spot: number[]) => {
    for (let i = game.cars.length - 1; i >= 0; i--) {
      if (vectorLength(game.cars[i].x - spot[0], game.cars[i].y - spot[1]) < 11) {
        game.cars.splice(i, 1);
      }
    }
  };
  const removeParkedCar = () => {
    if (car.parkedCar) {
      const parkedIndex = game.still.indexOf(car.parkedCar);
      if (parkedIndex >= 0) {
        game.still.splice(parkedIndex, 1);
      }
      car.parkedCar = null;
    }
  };
  const parkAt = ([x, y, heading, ground]: number[]) => {
    removeParkedCar();
    car.parkedCar = { x, y, z: ground - 0.15, yaw: heading, kind: 9, colorSeed: car.colorSeed, lit: 0, on: 1 };
    game.still.push(car.parkedCar);
  };
  /** ставит машину у обочины рядом с точкой, false: места нет */
  const parkNear = (x: number, y: number, heading: number, ground: number) => {
    const spot =
      findSpawnSpot(x, y, heading, ground, { minDistance: STEP_ASIDE, isAtCurb: true }) ||
      findSpawnSpot(x, y, heading, ground, { minDistance: STEP_ASIDE });
    if (spot) {
      parkAt(spot);
    }
    return !!spot;
  };
  /** сажает игрока в его стоящую машину */
  const board = () => {
    const { x, y, yaw, z } = car.parkedCar!;
    removeParkedCar();
    resetCarAt([x, y, yaw, z + 0.15]);
    car.on = true;
    car.phase = 0;
    car.cap = CAR_TOP_SPEED;
    driving.lastBumpCell = 0;
  };
  const grid = ({ x, y, yaw, height }: GridSlot, canPlaceCar: (x:number,y:number,a:number,g:number)=>boolean) => {
    const ground = game.ground(x, y, height + .6);
    if (ground === null || Math.abs(ground - height) > .6) return false;
    clearTraffic([x, y]);
    if (!canPlaceCar(x, y, yaw, ground)) return false;
    parkAt([x, y, yaw, ground]);
    board();
    return true;
  };
  const returnToRoad = () => {
    if (race.enabled) return false;
    const spot =
      findSpawnSpot(carState.x, carState.y, carState.a, carState.g, { minDistance: 4 }) ||
      findSpawnSpot(driving.safeX, driving.safeY, driving.safeHeading, driving.safeGround);
    if (!spot) {
      game.toast('Рядом нет дороги');
      return false;
    }
    clearTraffic(spot);
    resetCarAt(spot);
    game.updateHud();
    return true;
  };
  const leave = () => {
    if (race.enabled) return;
    if (car.on) {
      car.on = false;
      car.stuck = false;
      car.turnSignal = 0;
      carState.speed = 0;
      parkAt([carState.x, carState.y, carState.a, carState.g]);
      cockpit.setVisible(false);
      sound.update(0);
    }
  };
  /** место рядом с машиной, куда выходит водитель */
  const findExitSpot = (anchor:Pick<typeof carState,'x'|'y'|'g'|'a'>=carState) => {
    let bestScore = 1000000000;
    let bestSpot: number[] | null = null;
    const sinHeading = Math.sin(anchor.a);
    const cosHeading = Math.cos(anchor.a);
    for (const sideways of [1.75, -1.75, 2.6, -2.6, 3.6, -3.6, 4.8, -4.8]) {
      for (const forward of [0.3, -1.4, 2, -2.6, 3.2]) {
        const x = anchor.x + cosHeading * sideways + sinHeading * forward;
        const y = anchor.y - sinHeading * sideways + cosHeading * forward;
        const ground = game.ground(x, y, anchor.g + 0.35);
        if (
          ground === null ||
          Math.abs(ground - anchor.g) > 0.5 ||
          game.isInsideBuilding(x, y) ||
          crew.touching(x,y,ground,.38,1.7).length>0 ||
          (gatherCollision(x, y, anchor.g, 2), pushCircleOut(contacts, x, y, 0.42))
        ) {
          continue;
        }
        const score = Math.abs(sideways) * 1.3 + Math.abs(forward) * 0.4 + (game.roadDirectionAt(x, y) ? 6 : 0) + (sideways < 0 ? 0.3 : 0);
        if (score < bestScore) {
          bestScore = score;
          bestSpot = [x, y, ground];
        }
      }
    }
    return bestSpot || [anchor.x, anchor.y, anchor.g];
  };
  const drop = () => {
    if (race.enabled) return;
    car.on = false;
    cockpit.setVisible(false);
    sound.update(0);
  };
  return { resetCarAt, removeParkedCar, grid, parkNear, board, returnToRoad, leave, findExitSpot, drop };
}
