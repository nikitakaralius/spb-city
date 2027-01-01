import { approach } from '../shared/smoothing.ts';
import { createUnsteady } from './unsteady.ts';
import type { WeaponName } from './catalog.ts';
import type { Movement } from './unsteady.ts';

interface Aimed {
  cone: number;
  shot: number;
  limit: number;
  calm: number;
  move: number;
  sway: number;
}

/**
 * Точность в прицеле, углы в радианах: 0.01 это метр в стороны на сотне метров.
 * cone: разброс спокойного одиночного выстрела, shot: сколько добавляет каждый следующий, limit: больше не вырастет,
 * calm: как быстро проходит, move: добавка на ходу, sway: насколько прицел гуляет в руках.
 */
export const AIMED: Record<WeaponName, Aimed> = {
  pistol: { cone: 0.006, shot: 0.0055, limit: 0.02, calm: 4.5, move: 0.016, sway: 0.0038 },
  beretta: { cone: 0.0052, shot: 0.0075, limit: 0.022, calm: 4, move: 0.016, sway: 0.0038 },
  mp9: { cone: 0.0065, shot: 0.0014, limit: 0.014, calm: 5, move: 0.011, sway: 0.003 },
  apc9: { cone: 0.0045, shot: 0.0013, limit: 0.012, calm: 5, move: 0.012, sway: 0.0026 },
  rifle: { cone: 0.0016, shot: 0.0011, limit: 0.01, calm: 5, move: 0.016, sway: 0.0021 },
  scar: { cone: 0.0011, shot: 0.0019, limit: 0.012, calm: 4.5, move: 0.02, sway: 0.0023 },
  shotgun: { cone: 0.045, shot: 0, limit: 0, calm: 1, move: 0.014, sway: 0.0024 },
  aa12: { cone: 0.05, shot: 0, limit: 0, calm: 1, move: 0.014, sway: 0.0026 },
  mrad: { cone: 0.0002, shot: 0.004, limit: 0.004, calm: 3, move: 0.03, sway: 0.0032 },
  barrett: { cone: 0.0003, shot: 0.012, limit: 0.016, calm: 2.2, move: 0.04, sway: 0.0042 },
  ak12: { cone: 0.0017, shot: 0.0014, limit: 0.011, calm: 4.8, move: 0.017, sway: 0.0022 },
  akm: { cone: 0.0026, shot: 0.0022, limit: 0.016, calm: 4.2, move: 0.02, sway: 0.0025 },
  vityaz: { cone: 0.004, shot: 0.0011, limit: 0.01, calm: 5.5, move: 0.011, sway: 0.0024 },
  pp2000: { cone: 0.007, shot: 0.0022, limit: 0.018, calm: 5, move: 0.01, sway: 0.0032 },
  saiga: { cone: 0.043, shot: 0, limit: 0, calm: 1, move: 0.014, sway: 0.0025 },
  svch: { cone: 0.0005, shot: 0.0045, limit: 0.011, calm: 3.6, move: 0.026, sway: 0.0028 },
};
const IN_AIR = 0.07;
const CROUCHED = { cone: 0.75, sway: 0.4 };

const { PI, max, min, sin } = Math;

/** Разброс в прицеле: растёт от выстрелов и движения, в приседе меньше. */
export const createAccuracy = () => {
  const unsteady = createUnsteady();
  let heat = 0;
  return {
    cone: (name: WeaponName, crouched = 0) => (AIMED[name].cone + heat + AIMED[name].move * unsteady.moving) * (1 - (1 - CROUCHED.cone) * crouched) + IN_AIR * unsteady.flying,
    step(name: WeaponName, dt: number, motion: Movement) {
      heat -= heat * approach(dt, AIMED[name].calm);
      unsteady.step(dt, motion);
    },
    shot: (name: WeaponName) => (heat = min(AIMED[name].limit, heat + AIMED[name].shot)),
    get moving() {
      return unsteady.moving;
    },
    reset: () => (heat = 0),
  };
};

const BREATH = 4;
const GASP = 2.5;
const HELD = 0.12;
const PANTING = 1.7;
const RHYTHM = { pitch: [0.23, 0.61], yaw: [0.15, 0.43] };

const wave = (time: number, [slow, fast]: number[]) => (sin(time * slow * 2 * PI) + 0.45 * sin(time * fast * 2 * PI + 1.3)) / 1.45;

/** Прицел гуляет в руках вместе со взглядом. Дыхание можно ненадолго задержать, потом нужно отдышаться. */
export const createSway = () => {
  let [time, air, rest, share] = [0, BREATH, 0, 1];
  return {
    /** wanted: игрок держит дыхание. */
    step(dt: number, wanted: boolean) {
      time += dt;
      rest = max(0, rest - dt);
      const held = wanted && air > 0 && !rest;
      air = held ? air - dt : min(BREATH, air + dt * (BREATH / GASP));
      if (held && air <= 0) rest = GASP;
      share += ((held ? HELD : rest ? PANTING : 1) - share) * approach(dt, held ? 9 : 4);
    },
    /** Сдвиг взгляда [вверх, вбок]. */
    turn(name: WeaponName, { crouched = 0, moving = 0 } = {}) {
      const reach = AIMED[name].sway * share * (1 - (1 - CROUCHED.sway) * crouched) * (1 + moving);
      return [wave(time, RHYTHM.pitch) * reach, wave(time + 7, RHYTHM.yaw) * reach];
    },
  };
};
