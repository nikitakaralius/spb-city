import { vectorLength } from '../../../shared/math/vector-length.ts';
import { currentPath } from './car-position.ts';
import { isLeaderShortOfExit } from './junction-approach.ts';
import { revokeGrant } from './junction-grants.ts';
import { createPathConflicts, isBodyOnPaths } from './path-conflicts.ts';
import { createTramCrossing } from './tram-crossing.ts';
import type { BodyOwner } from './bodies.ts';
import type { TrafficCar } from './car-record.ts';
import type { Grant } from './junction-grants.ts';
import type { Junction } from './junction-approach.ts';
import type { TrafficState, TrafficWorld } from '../cars.ts';
import type { CarPath } from './path-geometry.ts';
import type { Cluster } from './road-nodes.ts';
import type { StreetTram } from '../trams.ts';

const { cos, min, max } = Math;

/** стоит ли машина в очереди за target: тогда ждать её самой нельзя, иначе встанут обе */
const isQueuedBehind = (car: BodyOwner | null | undefined, target: BodyOwner) => {
  for (let i = 0; car && i < 8; i++) {
    if (!(car.speed < 0.3 && car.stoppedTime! > 1.5)) {
      return 0;
    }
    if (car.blocker === target) {
      return 1;
    }
    car = car.blocker;
  }
  return 0;
};

/** какие пути перекрёстка машине ещё предстоит проехать */
const remainingGrantPaths = (car: TrafficCar, grant: Grant) => {
  let i = 0;
  for (; i < grant.crossingPaths.length && !car.route.includes(grant.crossingPaths[i]);) {
    i++;
  }
  return grant.crossingPaths.slice(max(i, grant.crossingPaths.indexOf(currentPath(car))));
};

/** хватит ли машине места за перекрёстком, чтобы не встать на нём */
const hasRoomAfter = (car: TrafficCar, junction: Junction, cars: TrafficCar[]) => {
  let freeRoom = junction.out!.len;
  let claimedRoom = 0;
  for (const other of cars) {
    if (other === car) {
      continue;
    }
    if (currentPath(other) === junction.out) {
      freeRoom = min(freeRoom, other.at - other.halfLength + min(14, other.speed * 1.6));
    } else {
      for (const grant of other.grants) {
        if (grant.out === junction.out) {
          claimedRoom += other.halfLength * 2 + 2;
        }
      }
    }
  }
  return freeRoom - claimedRoom >= car.halfLength * 2 + 1.6;
};

/** стоящая машина поперёк пути через перекрёсток */
const findBodyInTheWay = (car: TrafficCar, junction: Junction, cars: TrafficCar[]) => {
  for (const other of cars) {
    if (
      other === car ||
      other.speed > 1 ||
      vectorLength(other.x - junction.cluster.x, other.y - junction.cluster.y) > 60 ||
      cos(other.yaw - car.yaw) > 0.5 ||
      (car.stoppedTime > 7 && other.blocker === car && other.stoppedTime > 5)
    ) {
      continue;
    }
    const radiusSq = (car.halfWidth + other.halfWidth) ** 2;
    if (isBodyOnPaths(junction.crossingPaths, other, radiusSq)) {
      return other;
    }
  }
  return null;
};

/** кортеж отбирает разрешение у машины, которая ещё не въехала и успеет остановиться */
const canTakeOverGrant = (other: TrafficCar, grant: Grant) => {
  if (
    grant.crossingPaths.includes(other.currentPath) ||
    other.route.indexOf(grant.crossingPaths[0], other.route.indexOf(other.currentPath)) <= 0
  ) {
    return false;
  }
  let gap = -other.at - other.halfLength;
  let i = other.route.indexOf(other.currentPath);
  for (; i < other.route.length && other.route[i] !== grant.crossingPaths[0];) {
    gap += other.route[i++].len;
  }
  return other.speed * other.speed < 8 * max(0.2, gap);
};

/** раздаёт разрешения на проезд перекрёстков: по старшинству и только тем, кто никому не помешает */
export function createJunctionPermits({ traffic, world }: { traffic: TrafficState; world: TrafficWorld }) {
  const { cars } = world;
  const hasPathConflict = createPathConflicts();
  const findCrossingTram = createTramCrossing(traffic);

  /** машина, которая уже получила разрешение и ещё мешает */
  const findRivalOnJunction = (car: TrafficCar, junction: Junction, approach: CarPath | undefined) => {
    const isMotorcade = car.convoyPlace !== undefined;
    const isPushy = isMotorcade || car.isJammed;
    for (const cluster of junction.clusters) {
      for (const other of cluster.in) {
        if (other.lastStepAt !== traffic.simTime) {
          cluster.in.delete(other);
          continue;
        }
        if (other === car) {
          continue;
        }
        const grant = other.grants.find((grant: Grant) => grant.cluster === cluster);
        if (!grant || (car.isJammed && other.convoyPlace !== undefined)) {
          continue;
        }
        if (isMotorcade && canTakeOverGrant(other, grant)) {
          revokeGrant(other, grant);
          continue;
        }
        const remainingPaths = remainingGrantPaths(other, grant);
        if (
          !isQueuedBehind(other, car) &&
          !(isPushy && (other.convoyPlace !== undefined || (other.speed < 0.3 && other.stoppedTime > 1.2))) &&
          hasPathConflict(car, junction, approach, other, remainingPaths, grant.approach)
        ) {
          return other;
        }
      }
    }
    return null;
  };

  /** ждущая машина, у которой старшинство выше и которая вот-вот поедет наперерез */
  const findSeniorRival = (car: TrafficCar, junction: Junction, approach: CarPath | undefined, waitingByCluster: Map<Cluster, TrafficCar[]>) => {
    let senior = null;
    let crossingLength = 0;
    for (const path of junction.crossingPaths) {
      crossingLength += path.len;
    }
    const crossingTime = (max(0, junction.distance) + crossingLength + car.halfLength * 2) / max(4, car.speed);
    for (const cluster of junction.clusters) {
      for (const rival of waitingByCluster.get(cluster) || []) {
        const rivalJunction = rival.nextJunction;
        if (
          !(
            rival === car ||
            !rivalJunction ||
            rivalJunction.red ||
            rivalJunction.full ||
            rivalJunction.priority <= junction.priority ||
            rival.grants.some((grant: Grant) => grant.cluster === cluster)
          ) &&
          !(max(0, rivalJunction.distance) / max(3.5, rival.speed) > crossingTime + 0.7) &&
          !(rival.speed < 1 && rival.waitReason) &&
          hasPathConflict(car, junction, approach, rival, rivalJunction.crossingPaths, rival.route[rivalJunction.entryIndex - 1])
        ) {
          senior = rival;
          break;
        }
      }
    }
    return senior;
  };

  const waitFor = (car: TrafficCar, reason: string, blocker: TrafficCar | StreetTram) => {
    car.waitReason = reason;
    car.yieldsTo = blocker;
  };

  /** проверяет препятствия по очереди и записывает в машину первое найденное */
  const mayCross = (car: TrafficCar, junction: Junction, approach: CarPath | undefined, waitingByCluster: Map<Cluster, TrafficCar[]>) => {
    const isMotorcade = car.convoyPlace !== undefined;
    const rival = findRivalOnJunction(car, junction, approach);
    if (rival) {
      waitFor(car, 'busy', rival);
      return false;
    }
    if (isMotorcade) {
      return true;
    }
    if (!car.isJammed) {
      if (traffic.flow.blocked(car, junction) || (junction.out && !hasRoomAfter(car, junction, cars))) {
        car.waitReason = 'full';
        junction.full = 1;
        return false;
      }
      const senior = findSeniorRival(car, junction, approach, waitingByCluster);
      if (senior) {
        waitFor(car, 'yield', senior);
        return false;
      }
    }
    const body = findBodyInTheWay(car, junction, cars);
    if (body) {
      waitFor(car, 'body', body);
      return false;
    }
    const tram = findCrossingTram(car, junction, approach, world.trams());
    if (tram) {
      waitFor(car, 'tram', tram);
      return false;
    }
    return true;
  };

  const grantPassage = (car: TrafficCar, junction: Junction, approach: CarPath | undefined) => {
    for (const cluster of junction.clusters) {
      cluster.in.add(car);
      car.grants.push({
        cluster,
        crossingPaths: junction.crossingPaths,
        approach,
        out: junction.out,
        last: junction.crossingPaths[junction.crossingPaths.length - 1],
      });
    }
    if (car.stoppingAt) car.stoppingAt = null;
    car.nextJunction = null;
    car.waitReason = '';
  };

  return (waitingByCluster: Map<Cluster, TrafficCar[]>) => {
    const queuedCars = cars
      .filter((car: TrafficCar) => car.nextJunction)
      .sort((first: TrafficCar, second: TrafficCar) => second.nextJunction!.priority - first.nextJunction!.priority);
    for (const car of queuedCars) {
      const junction = car.nextJunction;
      const isMotorcade = car.convoyPlace !== undefined;
      if (!isMotorcade && ((junction!.red && !car.isJammed) || junction!.line > (car.speed * car.speed) / 3.4 + 9)) {
        car.waitReason = 'red';
        continue;
      }
      if (!isMotorcade && isLeaderShortOfExit(car, junction!.clusters, junction!.distance)) {
        car.waitReason = 'за';
        continue;
      }
      const approach = car.route[junction!.entryIndex - 1];
      if (mayCross(car, junction!, approach, waitingByCluster)) {
        grantPassage(car, junction!, approach);
      }
    }
  };
}
