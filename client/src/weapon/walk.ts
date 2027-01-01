import type { Carried } from './lean.ts';

/**
 * Шаг оружия. phase идёт вместе с ногами: каждые π ступня встаёт на землю, за 2π проходят обе.
 * Корпус переваливается с ноги на ногу, руки запаздывают за ним, поэтому оружие рисует пологую восьмёрку.
 */
const SIDE = { shift: 0.0075, roll: 0.021, yaw: 0.011, late: 0.35, rollLate: 0.7, yawLate: 1.05 };
const STEP = { drop: 0.0048, push: 0.0028, nod: 0.0075, late: 0.55, nodLate: 1.15 };
/** Ступня встаёт твёрже, чем отрывается. */
const HEEL = 0.22;

const { cos, sin } = Math;

/** Добавка к месту и повороту оружия. strength: от 0 стоит до 1 идёт, weight: насколько тяжело оружие, обычный автомат 1. */
export const stride = (phase: number, strength: number, weight = 1): Carried => {
  const side = (late: number) => sin(phase - late) * strength;
  const step = (late: number) => (cos(2 * (phase - late)) + HEEL * cos(4 * (phase - late))) * strength;
  return {
    at: [side(SIDE.late) * SIDE.shift, -step(STEP.late / 2) * STEP.drop * weight, step(STEP.late) * STEP.push],
    turn: [-step(STEP.nodLate / 2) * STEP.nod, (side(SIDE.yawLate) * SIDE.yaw) / weight, (-side(SIDE.rollLate) * SIDE.roll) / weight],
  };
};
