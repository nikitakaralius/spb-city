import type { Game } from '../engine/page/boot/startup/game-object.ts';
import type { RigidBody } from '../engine/page/math/rigid-body/rigid-body.ts';
import type { People } from '../people/index.ts';
import type { Target } from '../people/targets.ts';

export type Surface = 'stone' | 'metal' | 'water' | 'ground' | 'prop' | 'person';

/** куда попал луч; surface null: ни во что */
export interface Hit {
  surface: Surface | null;
  distance: number;
  point: number[];
  body?: RigidBody;
  target?: Target;
}

export type Ballistics = ReturnType<typeof createBallistics>;

/** машина в потоке или у другого игрока, remote: чужая */
interface SolidCar {
  x: number;
  y: number;
  z: number;
  yaw: number;
  bus?: number;
  remote?: unknown;
}

const RANGE = 350;
const FIRST_STEP = 0.3;
const CAR = { length: 2.2, width: 0.9, height: 1.45 };
const BUS = { length: 5.9, width: 1.3, height: 3 };
const NORMAL_RAYS = 24;

const { abs, cos, hypot, max, sin } = Math;

const pointAlong = (from: number[], dir: number[], distance: number) => from.map((value: number, i: number) => value + dir[i] * distance);

const insideCar = (car: SolidCar, x: number, y: number, height: number) => {
  const [dx, dy] = [x - car.x, y - car.y];
  const [s, c] = [sin(car.yaw), cos(car.yaw)];
  const size = car.bus ? BUS : CAR;
  const above = height - (car.remote ? car.z : 0);
  if (car.remote && above < 0) return false;
  return above < size.height && abs(dx * s + dy * c) < size.length && abs(dx * c - dy * s) < size.width;
};

/** Идёт вдоль луча шагами, а найдя поверхность, уточняет место делением пополам. */
const march = (surfaceAlong: (distance: number) => Surface | null, range: number, start: number): { surface: Surface | null; distance: number } => {
  for (let t = start + FIRST_STEP, last = start; t < range; last = t, t += t < 40 ? 0.2 : 0.5) {
    let surface = surfaceAlong(t);
    if (!surface) continue;
    let [near, far] = [last, t];
    for (let i = 0; i < 7; i++) {
      const middle = (near + far) / 2;
      const found = surfaceAlong(middle);
      if (found) [far, surface] = [middle, found];
      else near = middle;
    }
    return { surface, distance: near };
  }
  return { surface: null, distance: range };
};

const findBody = (bodies: RigidBody[], from: number[], dir: number[], limit: number) => {
  let best: { body: RigidBody; distance: number } | null = null;
  for (const body of bodies) {
    if (!body.on) continue;
    const offset = [body.x - from[0], body.y - from[1], body.z - from[2]];
    const along = offset[0] * dir[0] + offset[1] * dir[1] + offset[2] * dir[2];
    if (along < 0.3 || along > (best?.distance ?? limit)) continue;
    const missed = offset[0] ** 2 + offset[1] ** 2 + offset[2] ** 2 - along ** 2;
    const radius = max(0.12, body.bodyType.boundingRadius * 0.7);
    if (missed < radius * radius) best = { body, distance: along };
  }
  return best;
};

/** Куда попадает луч. Точки и направления в осях отрисовки: y вверх, z = -y карты. */
export const createBallistics = (map: Game, people: Pick<People, 'trace'>) => {
  const solidAt = (x: number, y: number, height: number): Surface | null => {
    const roof = map.roofWalker.surfaceHeight(x, y, 1);
    if (roof > height) return 'stone';
    if (roof <= 0 && height < 14 && (map.isInsideBuilding(x, y) || map.inSol(x, y))) return 'stone';
    if (height >= 1.45) return null;
    const pushed = map.collideWithParkedCars(x, y, x, y);
    return pushed[0] !== x || pushed[1] !== y ? 'metal' : null;
  };

  const surfaceAt = (x: number, y: number, height: number, cars: SolidCar[]): Surface | null => {
    if (height <= (map.ground(x, y, height + 1) ?? map.waterLevel)) return map.water(x, y) && height < 0 ? 'water' : 'ground';
    return cars.some((car) => insideCar(car, x, y, height)) ? 'metal' : solidAt(x, y, height);
  };

  const findSurface = (from: number[], dir: number[], range: number, start: number) => {
    const cars = ([...map.cars, ...(map.still as SolidCar[]).filter(({ remote }) => remote)] as SolidCar[]).filter((car) => car.x !== undefined && hypot(car.x - from[0], car.y + from[2]) < RANGE);
    return march((distance: number) => {
      const [x, height, z] = pointAlong(from, dir, distance);
      return surfaceAt(x, -z, height, cars);
    }, range, start);
  };

  return {
    solidAt: ([x, height, z]: number[]) => solidAt(x, -z, height),
    wallNormal([x, height, z]: number[]) {
      const sum = [0, 0];
      for (let i = 0; i < NORMAL_RAYS; i++) {
        const [s, c] = [sin((i * Math.PI) / 12), cos((i * Math.PI) / 12)];
        if (solidAt(x + s * 0.4, -(z + c * 0.4), height)) continue;
        sum[0] += s;
        sum[1] += c;
      }
      const length = hypot(...sum);
      return length > 1 ? sum.map((value) => value / length) : null;
    },
    /** start: сколько метров от начала луча заведомо пусто. */
    trace(from: number[], dir: number[], range = RANGE, { people: living = true, start = 0 } = {}): Hit {
      const { surface, distance } = findSurface(from, dir, range, start);
      const person = living ? people.trace(from, dir, distance) : null;
      const thing = living ? findBody(map.looseProps?.physics.bodies ?? [], from, dir, person?.distance ?? distance) : null;
      if (thing) return { surface: 'prop', ...thing, point: pointAlong(from, dir, max(0, thing.distance - thing.body.bodyType.boundingRadius * 0.5)) };
      if (person) return { surface: 'person', ...person, point: pointAlong(from, dir, person.distance) };
      return { surface, distance, point: pointAlong(from, dir, distance) };
    },
  };
};
