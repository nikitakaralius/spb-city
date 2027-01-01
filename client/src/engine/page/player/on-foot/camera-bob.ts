import { createInertia } from '../../../shared/math/inertia.ts';
import { clamp, lerp } from '../../../shared/math/scalar.ts';
import type { BodyState, WorldContext } from '../on-foot.ts';

export type CameraBob = ReturnType<typeof createCameraBob>;

/** Корпус на пружине: с места подаётся вперёд, в повороте ложится внутрь. Взгляд от этого почти не уходит, чтобы не сбивать прицел. */
const TORSO = { frequency: 10, damping: 0.55 };
/** Радианы и метры на каждый м/с² ускорения. */
const LEAN = { roll: 0.0011, pitch: 0.0003, dip: 0.0011 };

/** качание камеры: пружина толчков, шаги, крен, наклон от разгона, удар при приземлении */
export function createCameraBob({ context, body, isFrozen }: { context: WorldContext; body: BodyState; isFrozen: () => boolean }) {
  const { player, citySound: sound, particles, getConditions } = context;
  const torso = createInertia(TORSO);
  const stepBounce = (dt: number) => {
    body.bounceVelocity += (-body.bounceOffset * 190 - body.bounceVelocity * 17) * dt;
    body.bounceOffset = clamp(body.bounceOffset + body.bounceVelocity * dt, -0.42, 0.2);
  };
  const landingImpact = (impactSpeed: number) => {
    if (!(impactSpeed < 2)) {
      body.bounceVelocity -= Math.min(3.2, impactSpeed * 0.3);
      if (sound.hit) {
        sound.hit(isFrozen() && player.g < 0 ? 'flap' : getConditions().win > 0.5 ? 'snow' : 'flap', Math.min(1, impactSpeed / 11));
      }
      if (getConditions().win > 0.5) {
        particles.emit(10, player.x, player.g + 0.05, -player.y, 0, 0.6, 0, 1.5, 0.09, 0.6, 3, 0.85, 0.88, 0.94, 0.5);
      }
      if (impactSpeed > 9) {
        player.shake = 0.25;
      }
    }
  };
  const stepCameraBob = (dt: number, speed: number) => {
    stepBounce(dt);

    const speedShare = Math.min(1, speed / 4.2);
    const bobSine = Math.sin(player.bobPhase);
    body.bobAmount = lerp(body.bobAmount, player.air || player.swim ? 0 : speedShare, Math.min(1, dt * 6));
    const lateralVelocity = body.velocityX * Math.cos(player.yaw) - body.velocityY * Math.sin(player.yaw);
    body.cameraRoll = lerp(
      body.cameraRoll,
      clamp(lateralVelocity * 0.0026, -0.02, 0.02) + bobSine * 0.0022 * body.bobAmount,
      Math.min(1, dt * 7),
    );
    torso.step(dt, [body.velocityX, body.velocityY], player.yaw);
    player.roll = body.cameraRoll - torso.aside * LEAN.roll;
    player.pitchOffset = body.bounceOffset * 0.16 - torso.ahead * LEAN.pitch;
    return body.bounceOffset - Math.abs(torso.ahead) * LEAN.dip + Math.abs(bobSine) * (0.034 + 0.012 * Math.min(1, speed / 11)) * body.bobAmount;
  };
  return { stepBounce, landingImpact, stepCameraBob };
}
