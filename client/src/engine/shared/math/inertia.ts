import { clamp } from './scalar.ts';

/** Сильнее люди не разгоняются: остальное это удары о стену и переносы. */
const STRONGEST = 32;
/** Длиннее этого шага пружина на редких кадрах раскачивалась бы. */
const TICK = 1 / 120;

/** Что чувствует груз на пружине, пока тело разгоняется: ускорение вперёд и вправо от взгляда, м/с². */
export const createInertia = ({ frequency, damping }: { frequency: number; damping: number }) => {
  const axes = [{ value: 0, speed: 0 }, { value: 0, speed: 0 }];
  let previous: number[] | null = null;
  return {
    /** Без скорости пружина успокаивается: пешком игрок сейчас не идёт. */
    step(dt: number, velocity: number[] | null, yaw: number) {
      if (dt <= 0) return;
      const [ax, ay] = previous && velocity ? [(velocity[0] - previous[0]) / dt, (velocity[1] - previous[1]) / dt] : [0, 0];
      previous = velocity;
      const [s, c] = [Math.sin(yaw), Math.cos(yaw)];
      const felt = [ax * s + ay * c, ax * c - ay * s].map((value) => clamp(value, -STRONGEST, STRONGEST));
      const ticks = Math.ceil(dt / TICK);
      const tick = dt / ticks;
      axes.forEach((axis, i) => {
        for (let n = 0; n < ticks; n++) {
          axis.speed += (frequency ** 2 * (felt[i] - axis.value) - 2 * damping * frequency * axis.speed) * tick;
          axis.value += axis.speed * tick;
        }
      });
    },
    get ahead() {
      return axes[0].value;
    },
    get aside() {
      return axes[1].value;
    },
  };
};
