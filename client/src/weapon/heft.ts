import { createInertia } from '../engine/shared/math/inertia.ts';
import type { Held } from './projection.ts';

const SPRING = { frequency: 11, damping: 0.5 };
/** Метры и радианы на каждый м/с² ускорения. */
const LAG = { aside: 0.0007, back: 0.0009, dip: 0.0004, roll: 0.0022, yaw: 0.0011 };
const AIMED = 0.9;

/** Вес оружия: при разгоне оно отстаёт от рук, при остановке уходит вперёд. */
export const createHeft = () => {
  const inertia = createInertia(SPRING);
  return {
    step: inertia.step,
    place({ offset, turn }: Held, aim: number): Held {
      const loose = 1 - AIMED * aim;
      const [ahead, aside] = [inertia.ahead * loose, inertia.aside * loose];
      return {
        offset: [offset[0] - aside * LAG.aside, offset[1] - Math.abs(ahead) * LAG.dip, offset[2] + ahead * LAG.back],
        turn: [turn[0], turn[1] + aside * LAG.yaw, turn[2] + aside * LAG.roll],
      };
    },
  };
};
