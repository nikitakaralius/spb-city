/** Масса бегущего. Ускорения в м/с², скорости в м/с. */
const PUSH = { standing: 30, fading: 3, least: 9 };
const BRAKE = 22;
const TURN = 32;
/** Без опоры под ногами можно только немного подправить полёт. */
const AIR = 7;
const LANDING = { soft: 3, share: 0.04, most: 0.5 };

const { hypot, max, min } = Math;

/** Чем быстрее бежит, тем слабее каждый толчок. */
const pushAt = (speed: number) => max(PUSH.least, PUSH.standing - PUSH.fading * speed);

const towards = ([vx, vy]: number[], [dx, dy]: number[], share: number) => [vx + dx * share, vy + dy * share];

/** Скорость [x, y] через dt: ноги отталкиваются, тормозят и поворачивают не сильнее, чем держит земля. */
export const run = (velocity: number[], wanted: number[], dt: number) => {
  const speed = hypot(...velocity);
  const change = [wanted[0] - velocity[0], wanted[1] - velocity[1]];
  const size = hypot(...change);
  if (!size) return velocity;
  const ahead = speed ? (change[0] * velocity[0] + change[1] * velocity[1]) / speed : size;
  const aside = Math.sqrt(max(0, size ** 2 - ahead ** 2));
  const effort = hypot(ahead / (ahead > 0 ? pushAt(speed) : BRAKE), aside / TURN);
  return towards(velocity, change, min(1, dt / effort));
};

/** Скорость в прыжке: без клавиш летит как летел. */
export const drift = (velocity: number[], wanted: number[], dt: number) => {
  if (!hypot(...wanted)) return velocity;
  const change = [wanted[0] - velocity[0], wanted[1] - velocity[1]];
  const size = hypot(...change);
  return size ? towards(velocity, change, min(1, (AIR * dt) / size)) : velocity;
};

/** Какая доля скорости останется после удара о землю. */
export const keptAfterLanding = (impact: number) => 1 - min(LANDING.most, max(0, impact - LANDING.soft) * LANDING.share);
