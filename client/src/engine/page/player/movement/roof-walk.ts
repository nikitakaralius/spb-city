import { hooks } from '../../../../game.ts';
import { vectorLength } from '../../../shared/math/vector-length.ts';
import { groundHeightAt } from '../../city/ground-height.ts';
import { showToast, updateHud } from '../../ui/hud.ts';
import { placementState, player } from '../placement.ts';
import { moveOnColonnade, roofWalker } from '../roof-mode.ts';
import { citySound } from '../surroundings.ts';
import type { Flag } from '../../../shared/math/scalar.ts';

/** кадр на крыше; с края можно упасть на улицу */
export function walkOnRoof(dt: number, forward: number, sideways: number, isFast: Flag) {
  const wasAirborne = roofWalker.air;
  const isRunning = hooks.player.running(isFast, forward);
  const pace = isRunning ? 1 : hooks.player.pace;
  const swing = hooks.player.roofCarry(dt, forward, sideways);
  const { x, y } = player;
  const hasFallen = roofWalker.move(dt, forward * pace, sideways * pace, isRunning, swing);
  player.cameraHeight -= hooks.player.lowered;
  if (hasFallen) {
    placementState.playerMode = 'walk';
    player.g = groundHeightAt(player.x, player.y, 30) ?? 0.15;
    player.air = true;
    updateHud();
    showToast('Вниз вышло быстрее, чем по лестнице');
  } else if (wasAirborne && !roofWalker.air) {
    hooks.player.land(roofWalker.hit!, dt ? (player.x - x) / dt : 0, dt ? (player.y - y) / dt : 0);
  }
  if (wasAirborne && !roofWalker.air && citySound.bump && roofWalker.hit! > 5) {
    citySound.bump(0.25);
  }
}

/** кадр на колоннаде Исаакия: пол всегда на одной высоте */
export function walkOnColonnade(dt: number, forward: number, sideways: number, isFast: Flag) {
  const yawCos = Math.cos(player.yaw);
  const yawSin = Math.sin(player.yaw);
  const inputLength = Math.max(1, vectorLength(forward, sideways));
  const step = ((isFast ? 5 : 2) / inputLength) * dt;
  const previousX = player.x;
  const previousY = player.y;
  moveOnColonnade((yawSin * forward + yawCos * sideways) * step, (yawCos * forward - yawSin * sideways) * step);
  const walkedDistance = vectorLength(player.x - previousX, player.y - previousY);
  player.bobPhase += walkedDistance * 1.75;
  player.eyeHeight = 46.72;
  player.cameraHeight = 46.72 + Math.abs(Math.sin(player.bobPhase)) * 0.04 * Math.min(1, walkedDistance / dt / 2);
}
