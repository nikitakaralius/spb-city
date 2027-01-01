import { approach } from '../shared/smoothing.ts';
import type { Movement } from './accuracy.ts';
import type { WeaponName } from './catalog.ts';

interface Cone {
  stand: number;
  move: number;
  air: number;
  shot: number;
  limit: number;
  calm: number;
}

export { MARKS, STYLE } from './crosshair.ts';

const CONES: Record<WeaponName, Cone> = {
  pistol: { stand: 0.034, move: 0.024, air: 0.05, shot: 0.012, limit: 0.036, calm: 5 },
  rifle: { stand: 0.045, move: 0.034, air: 0.06, shot: 0.0075, limit: 0.045, calm: 4.5 },
  shotgun: { stand: 0.07, move: 0.022, air: 0.035, shot: 0.03, limit: 0.03, calm: 3 },
  beretta: { stand: 0.036, move: 0.024, air: 0.05, shot: 0.018, limit: 0.045, calm: 4.5 },
  mp9: { stand: 0.034, move: 0.018, air: 0.045, shot: 0.005, limit: 0.04, calm: 5 },
  apc9: { stand: 0.038, move: 0.024, air: 0.05, shot: 0.006, limit: 0.042, calm: 5 },
  scar: { stand: 0.055, move: 0.042, air: 0.07, shot: 0.013, limit: 0.055, calm: 4 },
  aa12: { stand: 0.068, move: 0.026, air: 0.04, shot: 0.01, limit: 0.035, calm: 4 },
  mrad: { stand: 0.1, move: 0.06, air: 0.09, shot: 0.04, limit: 0.04, calm: 3 },
  barrett: { stand: 0.12, move: 0.08, air: 0.1, shot: 0.06, limit: 0.06, calm: 2.5 },
  ak12: { stand: 0.047, move: 0.036, air: 0.062, shot: 0.0085, limit: 0.047, calm: 4.4 },
  akm: { stand: 0.055, move: 0.044, air: 0.07, shot: 0.016, limit: 0.055, calm: 4 },
  vityaz: { stand: 0.036, move: 0.022, air: 0.048, shot: 0.005, limit: 0.038, calm: 5.2 },
  pp2000: { stand: 0.033, move: 0.014, air: 0.042, shot: 0.007, limit: 0.04, calm: 5 },
  saiga: { stand: 0.066, move: 0.024, air: 0.038, shot: 0.016, limit: 0.035, calm: 3.6 },
  svch: { stand: 0.08, move: 0.05, air: 0.08, shot: 0.03, limit: 0.05, calm: 3.4 },
};
const WALK_SPEED = 4.2;
const FASTEST = 1.5;

const follow = (value: number, target: number, rate: number, dt: number) => value + (target - value) * (approach(dt, rate));

export const createHipfire = () => {
  let [moving, flying, bloom] = [0, 0, 0];
  return {
    cone: (name: WeaponName) => {
      const { stand, move, air } = CONES[name];
      return stand + move * moving + air * flying + bloom;
    },
    step: (name: WeaponName, dt: number, { speed, air }: Movement) => {
      moving = follow(moving, Math.min(FASTEST, speed / WALK_SPEED), 9, dt);
      flying = follow(flying, air ? 1 : 0, air ? 20 : 7, dt);
      bloom = follow(bloom, 0, CONES[name].calm, dt);
    },
    shot: (name: WeaponName) => (bloom = Math.min(CONES[name].limit, bloom + CONES[name].shot)),
    reset: () => (bloom = 0),
  };
};

export const scatter = (cone: number) => {
  const [reach, angle] = [cone * Math.sqrt(Math.random()), Math.random() * Math.PI * 2];
  return [Math.cos(angle) * reach, Math.sin(angle) * reach];
};
