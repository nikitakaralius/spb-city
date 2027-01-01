import { placementState, player } from '../../player/placement.ts';
import { isMobile } from '../../render/renderer.ts';
import { isWeakAndLow } from '../../tiles/tile-streaming.ts';
import { isMapOpen } from '../../ui/city-map.ts';
import { gs } from '../../ui/graphics-settings.ts';
import { isVeilUp } from '../enter-city.ts';
import { qualityLevelState } from '../quality-level.ts';
import type { LoopState } from './frame-loop.ts';

/** Когда рисовать кадр: частота экрана, бездействие игрока, питание от батареи. */
export type FramePacing = ReturnType<typeof createFramePacing>;

export function createFramePacing() {
  return {
    isIdle: false,
    isOnBattery: isMobile,
    lastActivityAt: 0,
    lastPoseX: 0,
    lastPoseY: 0,
    previousCallAt: 0,
    frameCount90Hz: 0,
    frameCountFaster: 0,
  };
}

/** следит за батареей и за тем, трогает ли игрок управление */
export function watchActivity(pacing: FramePacing) {
  if (!isMobile) {
    navigator.getBattery?.().then(
      (battery) => {
        const updateBattery = () => {
          pacing.isOnBattery = !battery.charging;
        };
        updateBattery();
        battery.onchargingchange = updateBattery;
      },
      () => {},
    );
  }
  for (const eventName of ['pointerdown', 'pointermove', 'keydown', 'wheel']) {
    addEventListener(
      eventName,
      () => {
        pacing.lastActivityAt = performance.now();
      },
      {
        passive: true,
        capture: true,
      },
    );
  }
}

/** считает вызовы кадра на экранах 90 Гц и быстрее */
export function countDisplayRate(pacing: FramePacing, now: number) {
  const callInterval = now - pacing.previousCallAt;
  pacing.previousCallAt = now;
  if (callInterval > 10 && callInterval < 12.5) {
    pacing.frameCount90Hz++;
  } else if (callInterval > 4 && callInterval <= 10) {
    pacing.frameCountFaster++;
  }
}

/** наименьший промежуток между кадрами: на карте и без движения рисовать чаще незачем */
function minFrameInterval(pacing: FramePacing, now: number, isCityReady: boolean) {
  pacing.isIdle = false;
  if (!isCityReady || isVeilUp || placementState.pendingJump || qualityLevelState.isWatchingStats) {
    return 0;
  }
  if (isMapOpen) {
    pacing.isIdle = true;
    return 180;
  }
  const poseX = player.x + player.eyeHeight * 3 + player.yaw * 9;
  const poseY = player.y + player.pitch * 9;
  if (Math.abs(poseX - pacing.lastPoseX) + Math.abs(poseY - pacing.lastPoseY) > 0.02) {
    pacing.lastPoseX = poseX;
    pacing.lastPoseY = poseY;
    pacing.lastActivityAt = now;
  }
  if (pacing.isOnBattery && now - pacing.lastActivityAt > 20000) {
    pacing.isIdle = true;
    return 28;
  }
  return 0;
}

export function isTooEarlyForFrame(pacing: FramePacing, now: number, loop: LoopState) {
  return (
    ((gs.fps < 2 || qualityLevelState.isHalfRateOn || isWeakAndLow()) &&
      now - loop.lastFrameAt < (gs.fps && !qualityLevelState.isHalfRateOn && !isWeakAndLow() ? 9.5 : 28)) ||
    now - loop.lastFrameAt < minFrameInterval(pacing, now, loop.isCityReady)
  );
}
