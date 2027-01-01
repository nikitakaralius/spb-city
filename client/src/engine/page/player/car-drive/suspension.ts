import { followRoad } from '../../../shared/driving/road-surface.ts';
import { hooks } from '../../../../game.ts';
import { clamp } from '../../../shared/math/scalar.ts';
import type { CarGame, PlayerCar } from '../car-drive.ts';
import type { BodyMotion } from './body-contact.ts';
import type { CarSound } from './car-sound.ts';
import type { DrivingState } from './state.ts';

/** кузов на подвеске: высота и уклон дороги, стыки и рельсы, качание */
export function createSuspension({ game, car, driving, motion, sound }: { game: CarGame; car: PlayerCar; driving: DrivingState; motion: BodyMotion; sound: CarSound }) {
  const carState = car.carState;
  const followGround = (dt: number) => {
    if (carState.vehicleProfile) return followRoad(carState, carState.vehicleProfile, game.ground);
    const ground = game.ground(carState.x, carState.y, carState.g + 0.6);
    const groundFront = game.ground(carState.x + motion.sinHeading * 1.21, carState.y + motion.cosHeading * 1.21, carState.g + 0.6);
    const groundRear = game.ground(carState.x - motion.sinHeading * 1.21, carState.y - motion.cosHeading * 1.21, carState.g + 0.6);
    if (ground !== null) {
      const rise = ground - carState.g;
      carState.g += Math.abs(rise) > 1.5 ? rise : rise * Math.min(1, dt * 12);
      if (groundFront !== null && groundRear !== null && Math.abs(groundFront - groundRear) < 0.9) {
        carState.slopePitch +=
          (clamp(Math.atan((groundFront - groundRear) / 2.42), -0.15, 0.15) - carState.slopePitch) * Math.min(1, dt * 6);
      }
    }
  };
  const feelRoadBumps = (speed: number) => {
    const bumpCell = Math.floor(carState.x / 2.6) * 7919 + Math.floor(carState.y / 2.6);
    if (bumpCell !== driving.lastBumpCell) {
      const noise = Math.abs(Math.sin(bumpCell * 12.9898) * 43758.5453) % 1;
      const bumpStrength = Math.min(1, speed / 12);
      const isOnTracks = game.isOnTramRails(carState.x, carState.y);
      if (driving.lastBumpCell && speed > 1 && isOnTracks) {
        carState.heaveSpeed -= 0.3 * bumpStrength;
        carState.rollSpeed += (((noise * 37) % 1) - 0.5) * 0.3 * bumpStrength;
        carState.pitchSpeed += (((noise * 91) % 1) - 0.5) * 0.14 * bumpStrength;
        sound.playBumpThud(bumpStrength * 0.5);
      }
      driving.lastBumpCell = bumpCell;
    }
  };
  const swingBody = (dt: number) => {
    for (let i = 0; i < 3; i++) {
      const step = dt / 3;
      carState.pitchSpeed += ((clamp(hooks.car.bodyPitch, -0.09, 0.09) - carState.pitch) * 95 - carState.pitchSpeed * 9) * step;
      carState.pitch += carState.pitchSpeed * step;
      carState.rollSpeed += ((clamp(hooks.car.bodyRoll, -0.17, 0.17) - carState.r) * 80 - carState.rollSpeed * 8) * step;
      carState.r += carState.rollSpeed * step;
      carState.heaveSpeed += (-carState.heave * 170 - carState.heaveSpeed * 11) * step;
      carState.heave = clamp(carState.heave + carState.heaveSpeed * step, -0.06, 0.05);
    }
  };
  return { followGround, feelRoadBumps, swingBody };
}
