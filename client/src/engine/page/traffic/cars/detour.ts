import { laneOffset } from '../lanes.ts';
import { routePoint } from './car-position.ts';
import type { TrafficCar } from './car-record.ts';
import type { TrafficWorld } from '../cars.ts';
import type { TrafficBody } from './bodies.ts';

const { sin, cos, max } = Math;

/** следит за начатым объездом и возвращает машину в полосу, когда помеха позади */
const continueDetour = (car: TrafficCar) => {
  const obstacle = car.detourObstacle!;
  const dx = obstacle!.x - car.x;
  const dy = obstacle!.y - car.y;
  const ahead = dx * sin(car.yaw) + dy * cos(car.yaw);
  const isStill = obstacle!.owner.still || obstacle!.owner.dwellTime! > 0 || (obstacle!.owner.speed || 0) < 0.4;
  if (obstacle!.owner.collisionBody) {
    car.detourObstacle = obstacle!.owner.collisionBody;
  }
  if (
    car.sirenYield ||
    car.currentPath.isConnector ||
    ahead < -(obstacle!.halfLength + car.halfLength + 0.6) ||
    (!isStill && ahead > obstacle!.halfLength + car.halfLength + 1) ||
    ((car.detourTime += 0.07) > 25 && car.speed < 0.3)
  ) {
    car.detourObstacle = null;
    if (!car.sirenYield || car.sirenYield.run) {
      car.targetShift = 0;
    }
  }
};

/** свободно ли место, куда машина сместится при объезде: нет ни попутных, ни трамвая */
const isDetourClear = (world: TrafficWorld, car: TrafficCar, blockerBody: TrafficBody, sample: number[], ahead: number, shift: number) => {
  for (const other of world.cars) {
    if (other === car || other === blockerBody.owner) {
      continue;
    }
    const dx = other.x - car.x;
    const dy = other.y - car.y;
    const ahead2 = dx * sample[3] + dy * sample[4];
    const side = dx * sample[4] - dy * sample[3];
    const isOncoming = sin(other.yaw) * sample[3] + cos(other.yaw) * sample[4] < -0.3;
    if (
      !isOncoming &&
      side < -0.9 &&
      side > shift - other.halfWidth - car.halfWidth - 0.3 &&
      ahead2 > -12 - max(0, other.speed - car.speed) * 3 &&
      ahead2 < ahead + blockerBody.halfLength + car.halfLength + 4
    ) {
      return false;
    }
  }
  for (const tram of world.trams()) {
    if (
      tram.sections &&
      tram.sections.some((section: number[]) => {
        const dx = section[0] - car.x;
        const dy = section[1] - car.y;
        const ahead2 = dx * sample[3] + dy * sample[4];
        const side = dx * sample[4] - dy * sample[3];
        return ahead2 > -30 && ahead2 < ahead + 45 && side < 0 && side > shift - 2.4;
      })
    ) {
      return false;
    }
  }
  return true;
};

/** объезд стоящей впереди помехи: смещение внутри своей полосы, без выезда на встречную */
export const planDetour = (world: TrafficWorld, car: TrafficCar) => {
  if (car.detourObstacle) {
    continueDetour(car);
    return;
  }
  const blockerBody = car.blockerBody;
  if (
    !blockerBody ||
    blockerBody.owner !== car.blocker ||
    car.sirenYield ||
    car.busStop ||
    car.currentPath.isConnector ||
    car.currentPath.laneIndex < 0 ||
    blockerBody.speed > 0.15 ||
    !(blockerBody.owner.still || blockerBody.owner.dwellTime! > 0)
  ) {
    return;
  }
  const lane = car.currentPath;
  const road = car.r;
  const dx = blockerBody.x - car.x;
  const dy = blockerBody.y - car.y;
  const ahead = dx * sin(car.yaw) + dy * cos(car.yaw);
  if (
    ahead < 0 ||
    ahead > 45 ||
    lane.len - car.at < ahead + blockerBody.halfLength + car.halfLength + 5 ||
    (car.nextJunction && car.nextJunction.line < ahead + blockerBody.halfLength + car.halfLength + 3)
  ) {
    return;
  }
  const sample = routePoint(car, car.routeDistance + ahead);
  const side = (blockerBody.x - sample[0]) * sample[4] - (blockerBody.y - sample[1]) * sample[3];
  const shift = side - blockerBody.w - car.halfWidth - 0.35;
  if (shift > -0.25 || -shift + car.halfWidth + .15 > Math.min(2, road.w / (road.laneCount || 1) / 2)) {
    return;
  }
  const laneOffset2 = -laneOffset(road, car.dir, lane.laneIndex) * car.dir;
  const leftEdge = road.isOneWay ? -road.w / 2 + 0.4 : 0;
  const crossesCenter = laneOffset2 + shift - car.halfWidth < leftEdge;
  if (!crossesCenter && isDetourClear(world, car, blockerBody, sample, ahead, shift)) {
    car.detourObstacle = blockerBody;
    car.detourTime = 0;
    car.targetShift = shift;
  }
};
