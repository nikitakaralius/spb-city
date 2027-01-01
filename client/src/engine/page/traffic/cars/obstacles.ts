import { clamp } from '../../../shared/math/scalar.ts';
import { busStopShift } from './bus-stops.ts';
import { routePoint } from './car-position.ts';
import { BYSTANDER, WAITING_WALKER } from './walkers-ahead.ts';
import type { TrafficCar } from './car-record.ts';
import type { Pace } from './driver.ts';
import type { TrafficBody } from './bodies.ts';
import type { CarPath } from './path-geometry.ts';
import type { TrafficState } from '../cars.ts';

const { sin, cos, atan2, min, max, abs } = Math;

/** ускорение, при котором машина держит дистанцию до едущего впереди */
const followAccel = (car: TrafficCar, pace: Pace, gap: number, leaderSpeed: number, minGap: number, headway: number) => {
  const desiredGap = minGap + max(0, car.speed * headway + (car.speed * (car.speed - leaderSpeed)) / 5.2);
  return min(pace.freeAccel, pace.maxAccel * (1 - (desiredGap / max(0.35, gap)) ** 2));
};

/** ускорение для остановки через distance метров, 99 означает, что тормозить рано */
export const stopAccel = (car: TrafficCar, pace: Pace, distance: number, minGap: number) =>
  distance < 48 ? (distance < 0.25 ? -5 : followAccel(car, pace, distance, 0, minGap, 0.35)) : 99;

const walkerPredictTimes = [1.5, 0.8, 0];

/** обе машины сворачивают на одну полосу, и другая уже ближе к ней */
const isMergingAhead = (car: TrafficCar, body: TrafficBody, connector: CarPath) => {
  const otherPath = body.owner.currentPath;
  const otherConnector = otherPath && (otherPath.isConnector ? otherPath : body.owner.route![body.owner.route!.indexOf(otherPath) + 1]);
  return (
    otherConnector &&
    connector &&
    (otherConnector === otherPath || (body.speed > 2 && !connector.cluster)) &&
    otherConnector.isConnector &&
    otherConnector !== connector &&
    otherConnector.a === connector.a &&
    otherConnector.laneIndex === connector.laneIndex &&
    otherConnector.len - (otherConnector === otherPath ? body.owner.at : body.owner.at! - otherPath.len)! <
      connector.len - (connector === car.currentPath ? car.at : car.at - car.currentPath.len) + (body.owner.id! < car.id ? 2 : -2) &&
    cos(body.yaw - car.yaw) > 0.5
  );
};

/** кузова и пешеходы рядом с машиной, которые могут помешать */
const collectNearby = (traffic: TrafficState, car: TrafficCar, connector: CarPath, range: number, foundBodies: TrafficBody[], foundWalkers: number[][]) => {
  const { walkers, bystanders } = traffic;
  foundBodies.length = 0;
  foundWalkers.length = 0;
  const rangeSq = (range + 9) ** 2;
  const hx = sin(car.yaw);
  const hy = cos(car.yaw);
  const minAhead = (car.currentPath.isConnector && abs(car.currentPath.turn!) > 1) || (connector && connector.isConnector && abs(connector.turn!) > 1) ? -99 : -car.halfLength - 1.5;
  for (const body of traffic.flow.near(car, range + 12)) {
    if (body.owner === car || abs(body.z - car.z) > 2.4) {
      continue;
    }
    const dx = body.x - car.x;
    const dy = body.y - car.y;
    if (
      dx * dx + dy * dy < rangeSq + (body.halfLength > 3 ? 60 : 0) &&
      dx * hx + dy * hy > minAhead - body.halfLength &&
      !(
        car.stoppedTime > 2 &&
        body.owner.blocker === car &&
        body.owner.stoppedTime! > 2 &&
        (cos(body.yaw - car.yaw) < -0.5
          ? car.stoppedTime > 5 && car.id < body.owner.id! && abs(dx * hy - dy * hx) > 1.5
          : car.waitReason != 'red' && dx * hx + dy * hy < 0)
      )
    ) {
      foundBodies.push(body);
    }
  }
  for (const walker of walkers) {
    const dx = walker[0] - car.x;
    const dy = walker[1] - car.y;
    if (dx * dx + dy * dy < rangeSq && abs(walker[4] - car.z) < 2) {
      foundWalkers.push(walker);
    }
  }
  if (car.currentPath.isConnector || car.currentPath.len - car.at < range) {
    for (const walker of bystanders) {
      const dx = walker[0] - car.x;
      const dy = walker[1] - car.y;
      if (dx * dx + dy * dy < 190 && abs(walker[6] - car.z) < 2) {
        foundWalkers.push(walker);
      }
    }
  }
};

/** обзор водителя: что мешает на маршруте и как из-за этого тормозить */
export function createObstacleScan(traffic: TrafficState) {
  const probeSample = [0, 0, 0, 0, 0];
  const bodies: TrafficBody[] = [];
  const walkers: number[][] = [];

  /** расстояние до пешехода, если он сейчас или вот-вот окажется на пути, иначе бесконечность */
  const walkerGapAt = (car: TrafficCar, walker: number[], reach: number, px: number, py: number, isMotorcade: boolean) => {
    const kind = walker[5];
    for (let i = kind ? 2 : 0; i < 3; i++) {
      const predictTime = walkerPredictTimes[i];
      const dx = walker[0] + walker[2] * predictTime - px;
      const dy = walker[1] + walker[3] * predictTime - py;
      if (dx * dx + dy * dy < (car.halfWidth + (kind == BYSTANDER ? 0.25 : 0.85)) ** 2) {
        if (kind == WAITING_WALKER) {
          const isTooLateToYield = car.speed * car.speed > 6.4 * (reach - car.halfLength - 1.6) + 1;
          if (isMotorcade || isTooLateToYield) {
            return Infinity;
          }
          car.yieldedWalkerAt = traffic.simTime;
        }
        return reach - car.halfLength - 0.6;
      }
    }
    return Infinity;
  };

  /** проходит маршрут вперёд шагами и возвращает ускорение с учётом помех, запоминая, кто впереди */
  return function accelForObstacles(car: TrafficCar, accel: number, pace: Pace) {
    const { isMotorcade, range } = pace;
    const connector = car.currentPath.isConnector ? car.currentPath : car.route[car.route.indexOf(car.currentPath) + 1];
    collectNearby(traffic, car, connector, range, bodies, walkers);
    if (!isMotorcade && bodies.length) accel = traffic.flow.merge(car, connector, bodies, accel);
    car.isWalkerAhead = 0;
    if (!bodies.length && !walkers.length) {
      return accel;
    }
    let walkerGap = Infinity;
    for (let reach = car.halfLength * 0.75; reach < range + car.halfLength; reach += 1.2) {
      const sample = routePoint(car, car.routeDistance + reach, probeSample);
      let shift = car.change ? traffic.flow.shift(car.change, car.routeDistance + reach) : car.sideShift;
      if (car.detourObstacle && car.speed > 0.3) {
        shift += clamp(car.targetShift - car.sideShift, -0.17 * (reach - car.halfLength * 0.75), 0.17 * (reach - car.halfLength * 0.75));
      }
      if (car.busStop) {
        shift += busStopShift(car, car.routeDistance + reach);
      }
      const px = sample[0] + sample[4] * shift;
      const py = sample[1] - sample[3] * shift;
      for (let i = bodies.length - 1; i >= 0; i--) {
        const body = bodies[i];
        const broadRadius = body.halfLength + car.halfWidth + body.w + 1.1;
        if (abs(body.x - px) > broadRadius || abs(body.y - py) > broadRadius) {
          continue;
        }
        const isMerging = !isMotorcade && isMergingAhead(car, body, connector);
        const clearance = car.halfWidth + body.w + (isMotorcade ? -0.04 : isMerging ? 1.1 : 0.16 + 0.5 * abs(sin(body.yaw - car.yaw)));
        if (!(abs(body.x - px) > body.halfLength + clearance || abs(body.y - py) > body.halfLength + clearance)) {
          for (let k = 0; k < body.circleCenters.length; k += 2) {
            const dx = body.circleCenters[k] - px;
            const dy = body.circleCenters[k + 1] - py;
            if (dx * dx + dy * dy >= clearance * clearance) {
              continue;
            }
            const alongOffset = dx * sample[3] + dy * sample[4];
            if (reach < car.halfLength + 0.5 && alongOffset < 0.3 && isMerging && body.speed > 2 && !connector.cluster) {
              accel = min(accel, (body.speed - 1.5 - car.speed) * 1.5);
            }
            if (
              (reach < car.halfLength + 0.5 && alongOffset < 0.3) ||
              (body.isGhost && (isMotorcade || cos(body.yaw - atan2(sample[3], sample[4])) > 0.75 || reach - car.halfLength < (car.speed * car.speed) / 12))
            ) {
              continue;
            }
            const gap = reach + max(0, alongOffset) - body.w - car.halfLength;
            const headingCos = cos(body.yaw - atan2(sample[3], sample[4]));
            const leaderSpeed = traffic.flow.speed(body, sample[3], sample[4]);
            if (!(!body.owner.player && body.owner.convoyPlace === undefined && headingCos < -0.3 && body.speed > 0.5 && gap > 12 && !isMotorcade)) {
              const limit = isMotorcade
                ? followAccel(car, pace, gap, leaderSpeed, body.owner.convoyPlace !== undefined ? 4.5 : 1.9, 0.32)
                : traffic.flow.follow(car, pace.freeAccel, pace.maxAccel, gap, leaderSpeed, isMerging);
              if (limit < accel) {
                accel = limit;
                car.blocker = body.owner;
                car.blockerBody = body;
              }
            }
            bodies.splice(i, 1);
            break;
          }
        }
      }
      for (const walker of walkers) {
        walkerGap = min(walkerGap, walkerGapAt(car, walker, reach, px, py, isMotorcade));
      }
      if (!bodies.length && !walkers.length) {
        break;
      }
    }
    if (walkerGap < Infinity) {
      accel = min(accel, stopAccel(car, pace, walkerGap, 1.4));
      car.isWalkerAhead = 1;
    }
    return accel;
  };
}
