import { dynamics } from '../../../shared/driving/drive.ts';
import { hooks } from '../../../../game.ts';
import { vectorLength } from '../../../shared/math/vector-length.ts';
import { clamp, wrapAngle } from '../../../shared/math/scalar.ts';
import { createBodyContact } from './body-contact.ts';
import { createEdgeGuard } from './edge-guard.ts';
import { createSpeedLimit } from './speed-limit.ts';
import { createSuspension } from './suspension.ts';
import type { Flag } from '../../../shared/math/scalar.ts';
import type { CarGame, PlayerCar } from '../car-drive.ts';
import type { BodyFit } from './body-fit.ts';
import type { CarSound } from './car-sound.ts';
import type { Contacts } from './contacts.ts';
import type { DriverView } from './driver-view.ts';
import type { GatherCollision } from './gather-collision.ts';
import type { DrivingState } from './state.ts';

const DRY_GRIP = 8.2;

/** нажатые клавиши; рывок сцепления и ручника гаснет, как только прочитан */
export type CarKeys = Record<string, Flag>;

/** один кадр езды: физика колёс из hooks.car, затем столкновения, дорога, поворотник и взгляд */
export function createCarStep({ game, car, driving, contacts, gatherCollision, bodyFit: fit, view, sound }: {
  game: CarGame;
  car: PlayerCar;
  driving: DrivingState;
  contacts: Contacts;
  gatherCollision: GatherCollision;
  bodyFit: BodyFit;
  view: DriverView;
  sound: CarSound;
}): PlayerCar['step'] {
  const { sharedUniforms: uniforms, player } = game;
  const carState = car.carState;
  const motion = { sinHeading: 0, cosHeading: 0, velocityX: 0, velocityY: 0, contactKind: 0, impact: 0, startX: 0, startY: 0 };
  const { limitSpeed, watchPedestrians } = createSpeedLimit({ game, car, driving });
  const { moveThroughObstacles, feelImpact } = createBodyContact({ game, car, contacts, motion, gatherCollision });
  const keepOffEdges = createEdgeGuard({ car, driving, motion, bodyFit: fit });
  const { followGround, feelRoadBumps, swingBody } = createSuspension({ game, car, driving, motion, sound });
  const turnWheels = (dt: number, gasInput: number, steerInput: number, isHandbrake: boolean, keys: CarKeys) => {
    const wetness = uniforms.uWet.value;
    const winter = uniforms.uWinter.value;
    const grip = DRY_GRIP * (1 - 0.22 * wetness - 0.42 * winter);
    const pedals = dynamics.pedals(carState, gasInput, keys, car.isReady);
    const yawDelta = hooks.car.drive(carState, dt, {
      ...pedals,
      steering: steerInput,
      handbrake: isHandbrake,
      clutch: !!keys.clutchKick && car.isReady,
      grip: grip / DRY_GRIP,
      slope: carState.slopePitch,
      cap: car.cap,
    });
    player.yaw += yawDelta * hooks.car.follow;
    driving.lastYaw += yawDelta * hooks.car.follow;
    keys.clutchKick = false;
    return pedals.brake;
  };
  const noticeStuck = (dt: number, gasInput: number, moved: number, speed: number) => {
    if (Math.abs(gasInput) > 0.3 && moved < 0.4 * dt && car.isReady && driving.pedestrianAhead > 4) {
      driving.stuckTime += dt;
    } else if (speed > 1.5) {
      driving.stuckTime = Math.max(0, driving.stuckTime - dt * 2);
    }
    const wasStuck = car.stuck;
    car.stuck = driving.stuckTime > 1.8 || (car.stuck && driving.stuckTime > 0.2);
    if (car.stuck != wasStuck) {
      game.updateHud();
    }
  };
  const cancelTurnSignal = () => {
    const maxSteer = 0.6;
    if (car.turnSignal) {
      if (Math.abs(carState.steerAngle) > (0.1 * maxSteer) / 0.6 + 0.02 && Math.sign(carState.steerAngle) == (car.turnSignal == 2 ? 1 : -1) * 1) {
        driving.hasSteeredIntoTurn = 1;
      } else if (driving.hasSteeredIntoTurn && Math.abs(carState.steerAngle) < 0.015) {
        car.turnSignal = 0;
        driving.hasSteeredIntoTurn = 0;
      }
    }
  };
  const returnLookAhead = (dt: number, speed: number) => {
    if (Math.abs(player.yaw - driving.lastYaw) > 0.00001) {
      driving.sinceLookTime = 0;
    } else {
      driving.sinceLookTime += dt;
    }
    let yawOffset = wrapAngle(player.yaw - carState.a);
    if (Math.abs(yawOffset) > 2.55) {
      player.yaw = carState.a + Math.sign(yawOffset) * 2.55;
      yawOffset = Math.sign(yawOffset) * 2.55;
    }
    if (driving.sinceLookTime > 0.9 && speed > 0.8) {
      const blend = Math.min(1, dt * 4.5);
      const targetYawOffset = hooks.car.heading(carState);
      player.yaw += (targetYawOffset - yawOffset) * blend;
      player.pitch += (hooks.car.pitch - player.pitch) * blend;
    }
    player.pitch = clamp(player.pitch, -1.1, 0.7);
    driving.lastYaw = player.yaw;
  };
  return (dt: number, gasInput: number, steerInput: number, keys: CarKeys) => {
    const isHandbrake = car.isReady && !!(keys.Space || keys.handTap) &&
      !globalThis.document?.body?.classList.contains('menu');
    keys.handTap = false;
    carState.isHandbrakeOn = isHandbrake ? 1 : 0;
    if (!car.isReady) {
      gasInput = steerInput = 0;
    }
    limitSpeed(dt);
    watchPedestrians(dt);
    const previousSpeed = carState.speed;
    const braking = turnWheels(dt, gasInput, steerInput, isHandbrake, keys);
    const speed = Math.abs(carState.speed);
    moveThroughObstacles(dt);
    keepOffEdges();
    if (braking && previousSpeed * carState.speed < 0) carState.speed = 0;
    feelImpact(previousSpeed);
    followGround(dt);
    feelRoadBumps(speed);
    swingBody(dt);
    const moved = vectorLength(carState.x - motion.startX, carState.y - motion.startY);
    car.dist += moved;
    noticeStuck(dt, braking ? 0 : gasInput, moved, speed);
    cancelTurnSignal();
    returnLookAhead(dt, speed);
    view.syncPlayerToCar();
  };
}
