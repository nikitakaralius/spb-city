import { clamp } from '../shared/math.ts';
import { approach, lerp, smooth } from '../shared/smoothing.ts';
import type { Carried } from './lean.ts';
import type { Held } from './projection.ts';

/** что делает игрок в этом кадре */
export interface Doing {
  /** м/с */
  speed: number;
  /** целится, стреляет, перезаряжает, копается в рюкзаке: рукам не до этого */
  busy: boolean;
  crouched: number;
  /** насколько тяжело оружие, обычный автомат 1 */
  weight: number;
}

const { cos, PI, sin } = Math;

/** Вдохов в секунду в покое и после долгого бега. */
const BREATH = { calm: 0.24, winded: 0.62, deeper: 1.3 };
const INHALE = { at: [0, 0.0042, 0.0016], turn: [0.0085, 0, 0.003] };
/** Мышцы держат ствол короткими поправками, а не качают его волнами. Насколько далеко поправка и через сколько секунд следующая. */
const NUDGE = { at: [0.002, 0.0016, 0.0016], turn: [0.007, 0.011, 0.014], least: 3, more: 4 };
const MUSCLES = { frequency: 15, damping: 0.62 };
/** Между поправками ствол проседает под своим весом, рад/с. */
const SAG = 0.0015;
const TICK = 1 / 120;
/** С такого бега сбивается дыхание, за столько секунд сбивается и возвращается. */
const RUNNING = 5;
const WINDED = { in: 7, out: 6 };
const WALKING = 2.2;
const CROUCHED = 0.45;
/** Время вскидки обычного автомата: тяжёлое оружие вскидывают дольше и держат труднее. */
const USUAL_TIME = 0.21;

interface Fidget extends Carried {
  seconds: number;
}

/** Перехватил рукоять, осмотрел оружие сбоку, поправил приклад. */
const FIDGETS: Fidget[] = [
  { seconds: 1.3, at: [-0.004, 0.007, 0.004], turn: [0.015, -0.035, 0.085] },
  { seconds: 2.1, at: [-0.012, 0.01, 0.006], turn: [0.05, 0.085, -0.15] },
  { seconds: 1.2, at: [0.002, -0.012, 0.022], turn: [0.045, 0.01, -0.02] },
];
const PAUSE = { least: 20, more: 25 };

/** Число от -1 до 1, своё для каждой поправки и оси: общих случайных чисел игры не тратит. */
const scattered = (n: number) => {
  const value = sin(n * 127.1 + 11.7) * 43758.5453;
  return (value - Math.floor(value)) * 2 - 1;
};

/** Руки: шесть пружин, которым время от времени дают новую цель. Тяжёлое оружие двигают реже, медленнее и короче. */
const createHands = () => {
  const reach = [...NUDGE.at, ...NUDGE.turn];
  const axes = reach.map(() => ({ value: 0, speed: 0, target: 0 }));
  let [wait, count] = [0, 0];
  return {
    step(dt: number, weight: number) {
      wait -= dt;
      axes[3].target -= SAG * weight * dt;
      if (wait <= 0) {
        count++;
        wait = (NUDGE.least + NUDGE.more * (scattered(count * 7) + 1) / 2) * weight;
        axes.forEach((axis, i) => (axis.target = (reach[i] * scattered(count * 7 + i + 1)) / weight));
      }
      const frequency = MUSCLES.frequency / weight;
      const ticks = Math.ceil(dt / TICK);
      const tick = dt / ticks;
      for (const axis of axes)
        for (let n = 0; n < ticks; n++) {
          axis.speed += (frequency ** 2 * (axis.target - axis.value) - 2 * MUSCLES.damping * frequency * axis.speed) * tick;
          axis.value += axis.speed * tick;
        }
    },
    at: (i: number) => axes[i].value,
    turn: (i: number) => axes[i + 3].value,
  };
};

/** Быстро начинает, плавно возвращает. */
const envelope = (part: number) => smooth(clamp(part / 0.3, 0, 1)) * smooth(clamp((1 - part) / 0.55, 0, 1));

/** Насколько тяжело держать оружие с таким временем вскидки. */
export const heaviness = (aimTime: number) => clamp(aimTime / USUAL_TIME, 0.75, 1.6);

/** Оружие от бедра в покое: дыхание, поправки рук и редкие движения. Куда летят пули, от этого не зависит. */
export const createIdle = (random = Math.random) => {
  const hands = createHands();
  let [breath, winded, still, free] = [0, 0, 0, 0];
  let [pause, age] = [PAUSE.least, 0];
  let fidget: Fidget | null = null;

  const rest = (longer = 0) => {
    fidget = null;
    pause = PAUSE.least + PAUSE.more * longer;
  };

  const move = (dt: number, calm: boolean) => {
    if (!calm) {
      if (free < 0.02) rest();
      return;
    }
    if (fidget) {
      age += dt;
      if (age >= fidget.seconds) rest(random());
      return;
    }
    pause -= dt;
    if (pause > 0) return;
    [fidget, age] = [FIDGETS[Math.min(FIDGETS.length - 1, Math.floor(random() * FIDGETS.length))], 0];
  };

  return {
    step(dt: number, { speed, busy, crouched, weight }: Doing) {
      hands.step(dt, weight);
      winded = clamp(winded + (speed > RUNNING ? dt / WINDED.in : -dt / WINDED.out), 0, 1);
      breath = (breath + lerp(BREATH.calm, BREATH.winded, winded) * dt) % 1;
      const steady = 1 - CROUCHED * crouched;
      still += ((busy ? 0 : clamp(1 - speed / WALKING, 0, 1) * steady) - still) * approach(dt, busy ? 16 : 5);
      const calm = !busy && speed < 0.3;
      free += (Number(calm) - free) * approach(dt, calm ? 6 : 16);
      move(dt, calm);
    },
    place({ offset, turn }: Held): Held {
      const lungs = (1 - cos(breath * 2 * PI)) / 2 - 0.5;
      const chest = lungs * still * (1 + BREATH.deeper * winded);
      const act = fidget ? envelope(age / fidget.seconds) * free : 0;
      return {
        offset: offset.map((value, i) => value + INHALE.at[i] * chest + hands.at(i) * still + (fidget?.at[i] ?? 0) * act),
        turn: turn.map((value, i) => value + INHALE.turn[i] * chest + hands.turn(i) * still + (fidget?.turn[i] ?? 0) * act),
      };
    },
  };
};
