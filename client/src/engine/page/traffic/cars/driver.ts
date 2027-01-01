import { raceSpeed } from './race-rules.ts';
import { clamp } from '../../../shared/math/scalar.ts';
import { findBusStop } from './bus-stops.ts';
import { carSpeedByClass } from './car-record.ts';
import { planDetour } from './detour.ts';
import { brakeForJunctions } from './junction-braking.ts';
import { createObstacleScan, stopAccel } from './obstacles.ts';
import { sirenYieldAccel } from './siren-yield.ts';
import type { TrafficCar } from './car-record.ts';
import type { TrafficState, TrafficWorld } from '../cars.ts';

const { sin, cos, min, max } = Math;

const NO_LIMIT = 99;

const MINIBUS_MODEL = 4;

/** как быстро машина хочет ехать в этот шаг и как далеко смотрит */
export interface Pace {
  isMotorcade: boolean;
  freeAccel: number;
  maxAccel: number;
  range: number;
}

/** торможение перед поворотами маршрута */
const bendAccel = (car: TrafficCar, range: number) => {
  let accel = NO_LIMIT;
  let base = -car.routeDistance;
  for (const path of car.route) {
    for (let i = 0; i < path.speedLimits.length; i++) {
      const limitS = path.speedLimits[i][0];
      const limitSpeed = path.speedLimits[i][1];
      const gap = path.isConnector ? base + limitS - 1.5 : base + limitS - 3;
      if (!(gap < (path.isConnector ? -3.5 : -6))) {
        if (car.speed > limitSpeed) {
          const decel = (car.speed * car.speed - limitSpeed * limitSpeed) / (2 * max(0.5, gap));
          if (gap <= 0) {
            accel = min(accel, -2.6);
          } else if (decel > 1.3) {
            accel = min(accel, -decel);
          }
        } else if (gap <= 0) {
          accel = min(accel, (limitSpeed - car.speed) * 1.6);
        }
      }
    }
    base += path.len;
    if (base > range) {
      break;
    }
  }
  return accel;
};

/** не проезжает мимо открытых дверей трамвая */
const tramDoorAccel = (car: TrafficCar, pace: Pace, tramDoorZones: number[][]) => {
  let accel = NO_LIMIT;
  for (const zone of tramDoorZones) {
    const dx = car.x - zone[0];
    const dy = car.y - zone[1];
    const along = dx * zone[2] + dy * zone[3];
    const side = dx * zone[3] - dy * zone[2];
    if (
      side > 1.4 &&
      side < 9 &&
      along < -car.halfLength &&
      along > -car.halfLength - 26 &&
      sin(car.yaw) * zone[2] + cos(car.yaw) * zone[3] > 0.7
    ) {
      const gap = -along - car.halfLength;
      if (car.speed * car.speed < 2 * 5.5 * gap || gap < 3) {
        accel = min(accel, stopAccel(car, pace, gap, 0.6));
      }
    }
  }
  return accel;
};

/** торможение перед концом маршрута, который некуда продолжить */
const routeEndAccel = (car: TrafficCar, pace: Pace) => {
  let remaining = -car.routeDistance - car.halfLength;
  for (const path of car.route) {
    remaining += path.len;
  }
  return stopAccel(car, pace, remaining - 0.6, 0.5);
};

/** едет ли рядом сзади машина, которую надо пропустить, отъезжая от остановки */
const isPassedFromBehind = (car: TrafficCar, cars: TrafficCar[]) =>
  cars.some((other: TrafficCar) => {
    if (other === car || other.speed < 1.5) {
      return false;
    }
    const dx = other.x - car.x;
    const dy = other.y - car.y;
    const ahead = dx * sin(car.yaw) + dy * cos(car.yaw);
    const side = dx * cos(car.yaw) - dy * sin(car.yaw);
    return ahead < car.halfLength && ahead > -22 && side < 1 && side > -3.6 && cos(other.yaw - car.yaw) > 0.7;
  });

/** подъезд к остановке, стоянка на ней и отъезд */
const busStopAccel = (car: TrafficCar, accel: number, pace: Pace, dt: number, cars: TrafficCar[]) => {
  const toBusStop = car.busStop!.stopDistance - car.routeDistance;
  if (car.dwellTime === 0) {
    if (toBusStop < 0.9 && car.speed < 0.25) {
      car.dwellTime = car.bus ? 7 + car.colorSeed * 4 : 3 + car.colorSeed * 2;
    } else if (toBusStop > -1) {
      accel = min(accel, stopAccel(car, pace, toBusStop + 0.35, 0.3));
    }
  } else if (car.dwellTime > 0) {
    accel = -3;
    car.dwellTime -= dt * 2;
    if (car.dwellTime <= 0) {
      if ((car.departDelays = (car.departDelays || 0) + 1) < 5 && isPassedFromBehind(car, cars)) {
        car.dwellTime = 1.2;
      } else {
        car.dwellTime = -1;
        car.departDelays = 0;
      }
    }
  }
  if (toBusStop < -24 || (car.dwellTime == 0 && toBusStop < -2)) {
    car.last = car.busStop!.id;
    car.busStop = null;
  }
  return accel;
};

/** доводит скорость до решения водителя: ускорение меняется плавно, резкое торможение срабатывает сразу */
const applyAccel = (car: TrafficCar, accel: number, dt: number) => {
  accel = clamp(accel, -7.5, 2.4);
  car.acceleration += clamp(accel - car.acceleration, -26 * dt, (car.acceleration < 0 ? 14 : 4) * dt);
  if (accel < -3) {
    car.acceleration = min(car.acceleration, accel * 0.8);
  }
  car.speed += car.acceleration * dt;
  if (car.speed < 0.02 && accel <= 0.05) {
    car.speed = 0;
    car.acceleration = min(0, car.acceleration);
  }
  car.speed = max(0, car.speed);
  car.finalSpeed = car.speed;
};

/** водитель: раз в два шага решает, с каким ускорением ехать */
export function createDriver({ traffic, world }: { traffic: TrafficState; world: TrafficWorld }) {
  const accelForObstacles = createObstacleScan(traffic);
  const pace: Pace = { isMotorcade: false, freeAccel: 0, maxAccel: 0, range: 0 };

  const updatePace = (car: TrafficCar) => {
    const isMotorcade = car.convoyPlace !== undefined;
    const maxAccel = isMotorcade ? 3.4 : car.bus ? 1.7 : 2.3;
    let desiredSpeed = isMotorcade
      ? car.convoySpeed * (car.convoyPlace ? 1.2 : 1)
      : min(99, carSpeedByClass[car.r.roadClass] * car.speedFactor * (car.sirenYield && car.sirenYield.run ? 1.5 : 1)) *
        (traffic.weather.win > 0.5 ? 0.82 : 1);
    if (traffic.race && !car.currentPath.isConnector) desiredSpeed = min(desiredSpeed, raceSpeed(car.currentPath));
    pace.isMotorcade = isMotorcade;
    pace.maxAccel = maxAccel;
    pace.freeAccel = max(-2, maxAccel * (1 - (car.speed / max(0.1, desiredSpeed)) ** 4));
    pace.range = min(66, 8 + car.speed * 1.6 + (car.speed * car.speed) / 4.4);
  };

  const decideAccel = (car: TrafficCar, dt: number) => {
    const { isMotorcade } = pace;
    car.blocker = null;
    let accel = min(pace.freeAccel, bendAccel(car, pace.range));
    accel = accelForObstacles(car, accel, pace);
    if (!isMotorcade) {
      if (!car.change && (car.detourObstacle || (car.blocker && car.speed < 9))) {
        planDetour(world, car);
      }
      accel = min(accel, tramDoorAccel(car, pace, traffic.tramDoorZones));
    }
    car.isWaitingLight = 0;
    if (car.end) {
      accel = min(accel, routeEndAccel(car, pace));
    }
    accel = min(accel, brakeForJunctions(car, pace, traffic.time));
    if ((car.bus || car.kind == MINIBUS_MODEL) && !isMotorcade) {
      if (!car.busStop) {
        findBusStop(car);
      }
      if (car.busStop) {
        accel = busStopAccel(car, accel, pace, dt, world.cars);
      }
    }
    if (car.sirenYield) {
      accel = min(accel, sirenYieldAccel(car));
    }
    return accel;
  };

  return function driveCar(car: TrafficCar, dt: number) {
    updatePace(car);
    const { isMotorcade } = pace;
    const hasDecision = car.decidedAcceleration === car.decidedAcceleration;
    if (!((traffic.frameCount + car.id) & 1) || isMotorcade || !hasDecision) {
      car.decidedAcceleration = decideAccel(car, dt);
    }
    applyAccel(car, car.decidedAcceleration, dt);
  };
}
