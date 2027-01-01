import { hooks } from '../../../../game.ts';
import { Vector3 } from 'three';
import { gs } from '../../ui/graphics-settings.ts';
import { currentSky } from '../../weather/day-state.ts';
import { sharedUniforms } from '../shared-uniforms.ts';
import { renderHeight, renderWidth } from '../renderer.ts';
import { placementState, player } from '../../player/placement.ts';
import { currentGlider, placeGlideCamera } from '../../player/glide-mode.ts';
import { rideState } from '../../player/ride-mode.ts';
import { carState, playerCar } from '../../player/vehicle-modes.ts';
import { renderFrameState, camera, reflectionCamera } from '../render-frame.ts';

let currentFov = 54;

let fovMode = '';

/** угол обзора для режима и скорости */
export const targetFov = () => {
  const modeFov =
    placementState.playerMode == 'intro'
      ? 46
      : placementState.playerMode == 'boat'
        ? 58
        : placementState.playerMode == 'car'
          ? 58 + Math.min(14, Math.abs(carState.speed) * 0.36)
          : placementState.playerMode == 'glide'
            ? 54 + Math.abs(currentGlider()!.speed) * 0.4 + Math.max(0, currentGlider()!.sink - 12) * 0.25
            : placementState.playerMode == 'fly'
              ? 52
              : placementState.playerMode == 'roof' || placementState.playerMode == 'top'
                ? 56
                : 55;
  return (renderWidth < renderHeight ? Math.min(74, modeFov * 1.32) : modeFov) * (placementState.playerMode == 'intro' ? 1 : gs.fov);
};

/** плавно ведёт угол обзора к нужному, на заставке и сразу после неё ставит без плавности */
export const stepFov = (dt: number) => {
  const goalFov = targetFov();
  if (
    renderFrameState.shouldSnapFov ||
    (placementState.playerMode != fovMode && (placementState.playerMode == 'intro' || fovMode == 'intro'))
  ) {
    currentFov = goalFov;
  } else {
    currentFov += (goalFov - currentFov) * (1 - Math.exp(-dt * 5));
  }
  renderFrameState.shouldSnapFov = 0;
  fovMode = placementState.playerMode;
  camera.fov = currentFov;
};

export type CameraPose = typeof pose;

const pose = { position: null! as Vector3, yaw: 0, pitch: 0, roll: 0, height: 0 };

/** наклон и тряска головы пешком и на катере */
const swayHead = (dt: number) => {
  if ((placementState.playerMode == 'walk' || placementState.playerMode == 'boat') && !placementState.pendingJump) {
    pose.roll = player.roll || 0;
    pose.pitch += player.pitchOffset || 0;
    if (player.shake! > 0.004) {
      player.shake! *= Math.exp(-dt * 6);
      pose.pitch += Math.sin(renderFrameState.framesSinceReset * 2.1) * player.shake! * 0.05;
      pose.roll += Math.sin(renderFrameState.framesSinceReset * 1.7) * player.shake! * 0.06;
    }
  }
};

/** ставит камеру по игроку и его транспорту, возвращает положение и углы */
export function aimCamera(dt: number, cameraHeight: number) {
  const cameraPosition = (pose.position = new Vector3(player.x, cameraHeight, -player.y));
  pose.height = cameraHeight;
  pose.yaw = -player.yaw;
  pose.pitch = player.pitch;
  pose.roll = 0;
  swayHead(dt);
  if (placementState.playerMode == 'plane') {
    cameraPosition.copy(rideState.camera);
  }
  if (['glide', 'walk', 'roof'].includes(placementState.playerMode)) {
    placeGlideCamera(dt, cameraPosition, pose);
  }
  if (placementState.playerMode == 'boat') {
    const boatYaw = player.boatYaw ?? player.yaw;
    cameraPosition.x -= Math.sin(boatYaw) * 1.9;
    cameraPosition.z += Math.cos(boatYaw) * 1.9;
  }
  if (placementState.playerMode == 'car') {
    const carTilt = playerCar.aimCamera(cameraPosition);
    pose.pitch += carTilt[0];
    pose.roll += carTilt[1];
    camera.near = reflectionCamera.near = 0.12;
  }
  {
    const headlightStrength = placementState.playerMode == 'car' ? currentSky.night : 0;
    sharedUniforms.uCar.value.set(
      carState.x + Math.sin(carState.a) * 2.2,
      -carState.y - Math.cos(carState.a) * 2.2,
      Math.sin(carState.a) * headlightStrength,
      -Math.cos(carState.a) * headlightStrength,
    );
  }
  [pose.pitch, pose.yaw, pose.roll] = hooks.player.view(pose.pitch, pose.yaw, pose.roll, camera);
  camera.position.copy(cameraPosition);
  camera.rotation.set(pose.pitch, pose.yaw, pose.roll);
  hooks.player.camera(camera);
  // игра могла отодвинуть камеру, за самолёт или при падении: шейдеры и отражение должны знать, где глаз на самом деле
  cameraPosition.copy(camera.position);
  ({ x: pose.pitch, y: pose.yaw, z: pose.roll } = camera.rotation);
  camera.updateMatrixWorld();
  camera.updateProjectionMatrix();
  return pose;
}
