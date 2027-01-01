import { approach } from '../shared/smoothing.ts';

/** как движется игрок: скорость, м/с, и в воздухе ли он */
export interface Movement {
  speed: number;
  air?: boolean;
}

const WALK_SPEED = 4.2;
const FASTEST = 1.5;
const MOVING = { opens: 14, calms: 6 };
const FLYING = { opens: 30, calms: 4 };
/** Столько секунд после торможения руки ещё не успокаиваются: на разворот в стрейфе уходит меньше. */
const SETTLES_AFTER = 0.3;

const follow = (value: number, target: number, { opens, calms }: typeof MOVING, dt: number) =>
  value + (target - value) * approach(dt, target > value ? opens : calms);

/** Насколько движение сбивает руки. Сбивает сразу, проходит не сразу: на развороте в стрейфе и после прыжка точность не возвращается. */
export const createUnsteady = () => {
  let [moving, flying, slowed] = [0, 0, 0];
  return {
    step(dt: number, { speed, air }: Movement) {
      const wanted = Math.min(FASTEST, speed / WALK_SPEED);
      slowed = wanted < moving ? slowed + dt : 0;
      if (!slowed || slowed > SETTLES_AFTER) moving = follow(moving, wanted, MOVING, dt);
      flying = follow(flying, air ? 1 : 0, FLYING, dt);
    },
    get moving() { return moving; },
    get flying() { return flying; },
  };
};
