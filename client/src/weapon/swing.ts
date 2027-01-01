import { clamp } from '../shared/math.ts';
import { wrapAngle } from '../shared/angles.ts';
import type { Held } from './projection.ts';

const SPRING = { frequency: 9.5, damping: 0.5 };
const TICK = 1 / 120;
/** Быстрее взгляд не тянет оружие за собой, рад/с. */
const FASTEST = 5;
/** Радианы на каждый рад/с поворота. */
const LAG = { roll: 0.036, yaw: 0.008 };
/** Вправо повернул, вправо и завалил, как мотоцикл в повороте. */
const INTO_TURN = -1;

/** Оружие на пружине за взглядом: в повороте кренится, при остановке чуть проскакивает и возвращается. */
export const createSwing = () => {
  let [value, speed] = [0, 0];
  let previous: number | null = null;
  return {
    step(dt: number, yaw: number, weight: number) {
      if (dt <= 0) return;
      const rate = clamp(wrapAngle(yaw - (previous ?? yaw)) / dt, -FASTEST, FASTEST);
      previous = yaw;
      const frequency = SPRING.frequency / Math.sqrt(weight);
      const ticks = Math.ceil(dt / TICK);
      const tick = dt / ticks;
      for (let n = 0; n < ticks; n++) {
        speed += (frequency ** 2 * (rate - value) - 2 * SPRING.damping * frequency * speed) * tick;
        value += speed * tick;
      }
    },
    /** У глаза оружие не кренится, иначе сбился бы прицел. */
    place({ offset, turn }: Held, aim: number): Held {
      const lean = value * (1 - aim);
      return { offset, turn: [turn[0], turn[1] + lean * LAG.yaw, turn[2] + INTO_TURN * lean * LAG.roll] };
    },
  };
};
