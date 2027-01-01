import { hooks } from '../../../../game.ts';
import { vectorLength } from '../../../shared/math/vector-length.ts';
import { lerp } from '../../../shared/math/scalar.ts';
import { waveHeight } from '../../water/waves.ts';
import { pushOutOfHulls, resolveParapets } from './barriers.ts';
import { jumpHint } from './jump-key.ts';
import { drift, keptAfterLanding, run } from './momentum.ts';
import type { Flag } from '../../../shared/math/scalar.ts';
import type { BodyState, WorldContext } from '../on-foot.ts';
import type { PressedKeys } from '../placement.ts';
import type { CameraBob } from './camera-bob.ts';
import type { Climbing } from './climb.ts';
import type { IceCover } from './ice-cover.ts';
import type { createSwimming } from './swim.ts';
import type { Vec2 } from '../../../shared/math/vec3.ts';

const EYE_HEIGHT = 1.72;
const GRAVITY = 18;

/** кадр пешком: разгон, препятствия, лёд, прыжок и падение */
export function createWalk({
  context,
  body,
  ice,
  climbing,
  cameraBob,
  swimming,
}: {
  context: WorldContext;
  body: BodyState;
  ice: IceCover;
  climbing: Climbing;
  cameraBob: CameraBob;
  swimming: ReturnType<typeof createSwimming>;
}) {
  const {
    player,
    push: pushFromWalls,
    collideWithParkedCars: pushFromCars,
    pushFromTrams,
    getScenes,
    ground: groundAt,
    water: isWater,
    tiles,
    tileOf,
    toast,
    particles,
    waterLevel: getWaterLevel,
    mode: getMode,
  } = context;
  const { isFrozen, isOnIceAt } = ice;
  const { findStairs, findClimbSpot, startClimb, stepClimb } = climbing;
  const { landingImpact, stepCameraBob } = cameraBob;
  const collideResult = [0, 0, 0];
  const step = { edgeSpot: null as number[] | null, isVaulting: false as boolean | undefined };
  const forgetMotionAfterTeleport = () => {
    if (Math.abs(player.x - body.lastX) + Math.abs(player.y - body.lastY) > 1.5) {
      body.velocityX = body.velocityY = 0;
      body.climbTween = null;
      body.bounceOffset = body.bounceVelocity = 0;
      if (player.swim && !isWater(player.x, player.y)) {
        player.swim = 0;
      }
    }
  };
  const readJumpKey = (dt: number, keys: PressedKeys) => {
    body.jumpBuffer -= dt;
    if ((keys.Space && !player.wasSpaceDown) || player.isJumpQueued) {
      body.jumpBuffer = 0.16;
      player.isJumpQueued = 0;
    }
    player.wasSpaceDown = keys.Space;
  };
  const accelerate = (dt: number, forwardInput: number, sideInput: number, inputLength: number, isRunning: Flag, isOnIce: boolean) => {
    const sinYaw = Math.sin(player.yaw);
    const cosYaw = Math.cos(player.yaw);
    player.drag = Math.max(0, (player.drag || 0) - dt * 1.6);
    const carried = hooks.player.carry(dt, {
      velocityX: body.velocityX,
      velocityY: body.velocityY,
      sideInput,
      forwardInput,
      air: player.air,
      onIce: isOnIce,
    });
    if (carried) {
      [body.velocityX, body.velocityY] = carried;
      return;
    }
    const speed = ((isRunning ? 11 * hooks.player.boost() : 4.2 * hooks.player.pace) * (1 - 0.55 * player.drag)) / inputLength;
    const wantVx = (sinYaw * forwardInput + cosYaw * sideInput) * speed;
    const wantVy = (cosYaw * forwardInput - sinYaw * sideInput) * speed;
    const hasInput = forwardInput || sideInput;
    if (isOnIce) {
      const blend = 1 - Math.exp(-dt * (hasInput ? 1.05 : 0.42));
      body.velocityX += (wantVx - body.velocityX) * blend;
      body.velocityY += (wantVy - body.velocityY) * blend;
      return;
    }
    const move = player.air && !step.isVaulting ? drift : run;
    [body.velocityX, body.velocityY] = move([body.velocityX, body.velocityY], [wantVx, wantVy], dt);
  };
  /** сдвигает игрока мелкими шагами; false, если по дороге сменился режим */
  const moveInSubsteps = (dt: number) => {
    const moveX = body.velocityX * dt;
    const moveY = body.velocityY * dt;
    const substeps = Math.ceil(vectorLength(moveX, moveY) / 0.25) || 1;
    const feetZ = player.eyeHeight - EYE_HEIGHT;
    step.edgeSpot = null;
    step.isVaulting &&= player.air;
    for (let i = 0; i < substeps; i++) {
      const [freeX, freeY, isAtLowFence] = pushFromWalls(
        ...(getScenes().push(
          ...(pushFromTrams(
            ...(pushFromCars(player.x, player.y, player.x + moveX / substeps, player.y + moveY / substeps) as Vec2),
          ) as Vec2),
        ) as Vec2),
        0.38,
        player.air ? feetZ : undefined,
      );
      let [x, y] = [freeX, freeY];
      step.isVaulting ||= isAtLowFence && player.air && player.verticalSpeed > 0;
      if (getMode() != 'walk') {
        return false;
      }
      const scenes = context.things();
      if (scenes) {
        const pushed = scenes.push(x, y, feetZ);
        x = pushed[0];
        y = pushed[1];
      }
      if (feetZ < 0.2 && player.g < 0) {
        pushOutOfHulls(context.hulls(), x, y, 0.4, collideResult);
        x = collideResult[1];
        y = collideResult[2];
      }
      resolveParapets(tiles.get(tileOf(x, y))?.parapets, x, y, 0.32, feetZ, collideResult);
      x = collideResult[1];
      y = collideResult[2];
      let ground = groundAt(x, y, feetZ);
      if (ground === null) {
        if (collideResult[0] > 0) {
          ground = collideResult[0];
        } else if (player.air || player.isOnParapet || player.g < 0 || player.isWallJumping) {
          ground = isOnIceAt(x, y) ? getWaterLevel() + 0.05 : -30;
        } else {
          const groundAlongX = groundAt(x, player.y, feetZ);
          const groundAlongY = groundAt(player.x, y, feetZ);
          if (groundAlongX !== null) {
            y = player.y;
            ground = groundAlongX;
          } else if (groundAlongY !== null) {
            x = player.x;
            ground = groundAlongY;
          } else {
            break;
          }
        }
      } else if (collideResult[0] > ground) {
        ground = collideResult[0];
      }
      if (player.g < 0 && ground > player.g + 1 && feetZ < ground - 0.6) {
        step.edgeSpot = [x, y];
        break;
      }
      player.x = x;
      player.y = y;
      player.g = ground;
      player.isOnParapet = collideResult[0] > 0 && ground == collideResult[0] ? 1 : 0;
    }
    return true;
  };
  const slideAlongObstacle = (dt: number, prevX: number, prevY: number, isOnIce: boolean) => {
    if (dt > 0) {
      const realVx = (player.x - prevX) / dt;
      const realVy = (player.y - prevY) / dt;
      const realSpeed = vectorLength(realVx, realVy);
      const wantSpeed = vectorLength(body.velocityX, body.velocityY);
      if (realSpeed < wantSpeed - 0.15) {
        const slideBlend = 1 - Math.exp(-dt * (isOnIce ? 30 : 24));
        if (isOnIce && wantSpeed > 2.4 && realSpeed < wantSpeed * 0.4) {
          body.velocityX = realVx - (body.velocityX - realVx) * 0.35;
          body.velocityY = realVy - (body.velocityY - realVy) * 0.35;
          landingImpact(wantSpeed * 0.7);
        } else {
          body.velocityX += (realVx - body.velocityX) * slideBlend;
          body.velocityY += (realVy - body.velocityY) * slideBlend;
        }
      }
    }
  };
  /** true, если игрок начал подниматься на набережную */
  const climbFromIce = (hasInput: number) => {
    const stairs = findStairs(player.x, player.y, 5.2);
    if (stairs && hasInput) {
      startClimb(stairs, 1);
      return true;
    }
    if (step.edgeSpot || (body.jumpBuffer > 0 && !player.air)) {
      const climbSpot = findClimbSpot(player.x, player.y);
      if (climbSpot && body.jumpBuffer > 0) {
        body.jumpBuffer = 0;
        startClimb(climbSpot, 1);
        return true;
      }
      const climbHint = jumpHint(' — забраться на набережную');
      if (step.edgeSpot && climbHint && !body.hasShownClimbHint) {
        body.hasShownClimbHint = 1;
        toast(climbHint);
      }
    }
    return false;
  };
  const jumpIfAsked = () => {
    if (body.jumpBuffer > 0 && !player.air) {
      body.jumpBuffer = 0;
      if (!hooks.player.jump()) {
        return;
      }
      player.verticalSpeed = 6.6;
      player.air = true;
      player.eyeHeight = Math.max(player.eyeHeight, player.g + EYE_HEIGHT);
      body.bounceVelocity += 0.5;
    }
  };
  /** true, если игрок упал в воду */
  const fallOrStand = (dt: number) => {
    const standZ = player.g + EYE_HEIGHT;
    if (player.air || player.eyeHeight > standZ + 0.36) {
      player.air = true;
      player.verticalSpeed -= GRAVITY * dt;
      player.eyeHeight += player.verticalSpeed * dt;
      if (player.eyeHeight <= standZ && player.verticalSpeed <= 0) {
        const sliding = hooks.player.land(-player.verticalSpeed, body.velocityX, body.velocityY);
        landingImpact(sliding ? 3 : -player.verticalSpeed);
        const kept = sliding ? 1 : keptAfterLanding(-player.verticalSpeed);
        body.velocityX *= kept;
        body.velocityY *= kept;
        player.eyeHeight = standZ;
        player.verticalSpeed = 0;
        player.air = false;
      } else if (
        !isOnIceAt(player.x, player.y) &&
        isWater(player.x, player.y) &&
        player.eyeHeight - EYE_HEIGHT < getWaterLevel() + waveHeight(player.x, player.y) &&
        player.g < getWaterLevel()
      ) {
        swimming.fallIntoWater();
        return true;
      }
    } else {
      player.eyeHeight = lerp(player.eyeHeight, standZ, Math.min(1, dt * 16));
      if (player.eyeHeight < standZ - 0.6) {
        player.eyeHeight = standZ - 0.6;
      }
      player.verticalSpeed = 0;
    }
    return false;
  };
  return (dt: number, forwardInput: number, sideInput: number, isRunning: Flag, keys: PressedKeys) => {
    const inputLength = Math.max(1, vectorLength(forwardInput, sideInput));
    forgetMotionAfterTeleport();
    if (body.climbTween) {
      stepClimb(dt);
      return;
    }
    const isOnIce = isFrozen() && !player.air && player.g < getWaterLevel() + 0.4;
    player.onIce = isOnIce;
    readJumpKey(dt, keys);
    if (player.swim) {
      const sinYaw = Math.sin(player.yaw);
      const cosYaw = Math.cos(player.yaw);
      swimming.swim(
        dt,
        (sinYaw * forwardInput + cosYaw * sideInput) / inputLength,
        (cosYaw * forwardInput - sinYaw * sideInput) / inputLength,
        isRunning,
      );
      return;
    }
    const hasInput = forwardInput || sideInput;
    accelerate(dt, forwardInput, sideInput, inputLength, isRunning, isOnIce);
    const prevX = player.x;
    const prevY = player.y;
    if (!moveInSubsteps(dt)) {
      return;
    }
    slideAlongObstacle(dt, prevX, prevY, isOnIce);
    if (isOnIce && climbFromIce(hasInput)) {
      return;
    }
    jumpIfAsked();
    if (fallOrStand(dt)) {
      return;
    }
    const movedSpeed = vectorLength(player.x - prevX, player.y - prevY) / (dt || 1);
    if (!player.air) {
      player.bobPhase += hooks.player.cadence(Math.min(movedSpeed, isOnIce ? (hasInput ? 2.2 : 0) : 20)) * dt;
    }
    player.velocityX = body.velocityX;
    player.velocityY = body.velocityY;
    player.cameraHeight = player.eyeHeight - hooks.player.lowered + stepCameraBob(dt, movedSpeed);
    if (body.dripTimer > 0 && (body.dripTimer -= dt) && Math.random() < dt * 22) {
      particles.emit(1, player.x, player.cameraHeight - 0.5 - Math.random(), -player.y, 0, 0, 0, 0.3, 0.018, 0.6, 9.8, 0.8, 0.85, 0.9, 0.6);
    }
    body.lastX = player.x;
    body.lastY = player.y;
  };
}
