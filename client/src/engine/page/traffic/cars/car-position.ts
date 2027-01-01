import { clamp } from '../../../shared/math/scalar.ts';
import { busStopShift } from './bus-stops.ts';
import { samplePath } from './path-geometry.ts';
import type { TrafficCar } from './car-record.ts';
import type { TrafficFlow } from '../../driving/traffic-flow.ts';

const { atan2, min, max, abs } = Math;

const frontSample = [0, 0, 0, 0, 0];

const rearSample = [0, 0, 0, 0, 0];

export const currentPath = (car: TrafficCar) => car.currentPath || car.route[0];

/** точка маршрута на расстоянии s от начала его первого пути */
export const routePoint = (car: Pick<TrafficCar, 'route'>, s: number, out?: number[]) => {
  let i = 0;
  const route = car.route;
  for (; i < route.length - 1 && s > route[i].len;) {
    s -= route[i].len;
    i++;
  }
  return samplePath(route[i], s, out);
};

/** ставит кузов на маршрут: передняя и задняя оси едут каждая по своей точке */
export const placeCar = (car: TrafficCar) => {
  const halfWheelbase = car.bus ? 2.9 : 1.35;
  const front = routePoint(car, car.routeDistance + halfWheelbase, frontSample);
  const rear = routePoint(car, car.routeDistance - halfWheelbase, rearSample);
  let frontShift = car.sideShift;
  let rearShift = car.sideShift;
  if (car.busStop) {
    frontShift += busStopShift(car, car.routeDistance + halfWheelbase);
    rearShift += busStopShift(car, car.routeDistance - halfWheelbase);
  }
  if (car.shiftSpeed) {
    const skew = clamp(car.shiftSpeed / max(car.speed, 1.2), -0.35, 0.35) * halfWheelbase;
    frontShift += skew;
    rearShift -= skew;
  }
  const frontX = front[0] + front[4] * frontShift;
  const frontY = front[1] - front[3] * frontShift;
  const rearX = rear[0] + rear[4] * rearShift;
  const rearY = rear[1] - rear[3] * rearShift;
  car.x = (frontX + rearX) / 2;
  car.y = (frontY + rearY) / 2;
  car.yaw = atan2(frontX - rearX, frontY - rearY);
  car.z = (front[2] + rear[2]) / 2;
  car.pitch = atan2(front[2] - rear[2], 2 * halfWheelbase);
};

/** плавно сдвигает машину вбок к нужному смещению от полосы */
const shiftSideways = (car: TrafficCar, dt: number) => {
  const maxStep = max(car.speed * 0.2, car.sirenYield ? 0.25 : 0.12) * dt;
  const step = clamp(car.targetShift - car.sideShift, -maxStep, maxStep);
  car.sideShift += step;
  car.shiftSpeed += (step / dt - car.shiftSpeed) * min(1, dt * 2.5);
  if (!step && abs(car.shiftSpeed) < 0.01) {
    car.shiftSpeed = 0;
  }
};

/** убирает из маршрута пройденные пути */
const dropPassedPaths = (car: TrafficCar) => {
  for (; car.route.length > 1 && car.routeDistance - car.halfLength - 5 > car.route[0].len;) {
    car.routeDistance -= car.route[0].len;
    if (car.busStop) {
      car.busStop.stopDistance -= car.route[0].len;
    }
    car.route.shift();
  }
};

/** находит, на каком пути маршрута машина сейчас, и останавливает её в конце последнего */
const locateOnRoute = (car: TrafficCar) => {
  let along = car.routeDistance;
  let i = 0;
  for (; i < car.route.length - 1 && along > car.route[i].len;) {
    along -= car.route[i].len;
    i++;
  }
  const path = car.route[i];
  car.currentPath = path;
  car.at = along;
  car.r = path.a.r;
  car.arc = path.a;
  car.dir = path.a.direction;
  car.laneIndex = path.laneIndex;
  if (car.end && i == car.route.length - 1 && along > path.len - car.halfLength - 1) {
    car.routeDistance -= along - (path.len - car.halfLength - 1);
    car.speed = 0;
    car.gone = 1;
  }
};

/** продвигает машину по маршруту за шаг */
export const advanceCar = (car: TrafficCar, dt: number, flow: TrafficFlow) => {
  car.routeDistance += car.speed * dt;
  if (!flow.moving(car, dt) && (car.sideShift !== car.targetShift || car.shiftSpeed)) {
    shiftSideways(car, dt);
  }
  dropPassedPaths(car);
  locateOnRoute(car);
  placeCar(car);
  if (car.speed < 0.3) {
    car.stoppedTime += dt;
    if (car.nextJunction) {
      car.junctionWaitTime += dt;
    }
  } else if (car.speed > 2) {
    car.stoppedTime = 0;
    car.junctionWaitTime = 0;
  }
};
