import type { StandingCar, TrafficCar } from './car-record.ts';
import type { Flag } from '../../../shared/math/scalar.ts';
import type { StreetTram } from '../trams.ts';
import type { PlayerCarSpot, TrafficWorld, TramList } from '../cars.ts';
const { sin, cos, atan2, max } = Math;

/** чей кузов: машина потока, трамвай, стоящая машина или игрок */
export interface BodyOwner extends Partial<Omit<TrafficCar, 'speed'>> {
  speed: number;
  still?: Flag;
  tram?: StreetTram;
  player?: PlayerCarSpot;
}

/** кузов для проверки сближения */
export interface TrafficBody {
  owner: BodyOwner;
  x: number;
  y: number;
  z: number;
  yaw: number;
  speed: number;
  /** центры кругов вдоль оси: x, y подряд */
  circleCenters: number[];
  /** радиус кругов */
  w: number;
  halfLength: number;
  /** 1: будущее положение */
  isGhost: Flag;
}

/** кузов для проверки сближения: круги вдоль оси, w радиус; isGhost: будущее положение */
const makeBody = (owner: BodyOwner, x: number, y: number, yaw: number, halfLength: number, halfWidth: number, body?: TrafficBody) => {
  const hx = sin(yaw);
  const hy = cos(yaw);
  const circleCount = Math.ceil(halfLength / 1.35);
  const spacing = ((halfLength - halfWidth) / max(1, circleCount - 1)) * 2;
  if (!body || body.circleCenters.length != circleCount * 2) {
    body = {
      owner,
      x,
      y,
      z: 0,
      yaw,
      speed: 0,
      circleCenters: new Array(circleCount * 2).fill(0),
      w: halfWidth,
      halfLength,
      isGhost: 0,
    };
  }
  const points = body.circleCenters;
  for (let i = 0; i < circleCount; i++) {
    const offset = circleCount > 1 ? -(halfLength - halfWidth) + spacing * i : 0;
    points[i * 2] = x + hx * offset;
    points[i * 2 + 1] = y + hy * offset;
  }
  body.owner = owner;
  body.x = x;
  body.y = y;
  body.z = owner.z || 0;
  body.yaw = yaw;
  body.speed = owner.speed;
  body.w = halfWidth;
  body.halfLength = halfLength;
  return body;
};

const makeTramBody = (tram: StreetTram, x: number, y: number, yaw: number, halfLength: number) => makeBody({ speed: tram.speed, z: tram.z || 0, tram }, x, y, yaw, halfLength, 1.28);

/** собирает кузова всего, во что машина может въехать */
export function createBodyCollector(world: TrafficWorld) {
  const parkedBodies = new WeakMap<StandingCar, TrafficBody>();

  const parkedBody = (parked: StandingCar) => {
    let body = parkedBodies.get(parked);
    if (!body || body.x !== parked.x || body.y !== parked.y || body.yaw !== parked.yaw || body.z !== (parked.z || 0)) {
      body = makeBody({ speed: 0, z: parked.z || 0, still: 1 }, parked.x, parked.y, parked.yaw, 2.3, 1);
      parkedBodies.set(parked, body);
    }
    return body;
  };

  /** вагон там, где он будет через секунду-другую, чтобы ему заранее уступали */
  const addTramGhosts = (bodies: TrafficBody[], trams: TramList, tram: StreetTram) => {
    for (const seconds of [0.8, 1.6]) {
      const s = tram.pathDistance + tram.speed * seconds;
      const point = trams.at(tram, s);
      const behind = trams.at(tram, s - 2);
      const ghost = makeTramBody(tram, point[0], point[1], atan2(point[0] - behind[0], point[1] - behind[1]), 1.3);
      ghost.isGhost = 1;
      bodies.push(ghost);
    }
  };

  return (trams: TramList) => {
    const bodies = [];
    for (const car of world.cars) {
      bodies.push((car.collisionBody = makeBody(car, car.x, car.y, car.yaw, car.halfLength, car.halfWidth, car.collisionBody)));
    }
    for (const parked of world.parkedCars) {
      if (parked.on !== 0 && !(world.pilots && 'remote' in parked && parked.remote)) {
        bodies.push(parkedBody(parked));
      }
    }
    const local = world.playerCar?.();
    for (const playerCar of world.pilots ?? (local ? [local] : [])) {
      const owner = { speed: Math.hypot(playerCar.speed, playerCar.sideSpeed || 0), z: playerCar.g || 0, player: playerCar };
      bodies.push(makeBody(owner, playerCar.x, playerCar.y, playerCar.a, 2.3, 0.98));
    }
    for (const tram of trams) {
      if (tram.sections) {
        for (const [x, y, yaw] of tram.sections) {
          bodies.push(makeTramBody(tram, x, y, yaw, 6.6));
        }
      }
    }
    for (const tram of trams) {
      if (tram.sections && tram.speed > 1 && tram.distance < 450) {
        addTramGhosts(bodies, trams, tram);
      }
    }
    return bodies;
  };
}
