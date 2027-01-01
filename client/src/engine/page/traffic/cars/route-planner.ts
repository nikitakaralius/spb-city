import { choice, publicLane } from './race-spawner.ts';
import { roadNet } from '../../../shared/driving/roads.ts';
import { clamp } from '../../../shared/math/scalar.ts';
import { createClusterCrossing, isCrowded } from './cluster-crossing.ts';
import { samplePath } from './path-geometry.ts';
import { headingAtEnd } from './road-graph.ts';
import type { TrafficCar } from './car-record.ts';
import type { LaneOf, TrafficState, TrafficWorld } from '../cars.ts';
import type { RoadGraph } from './road-graph.ts';
import type { Connectors } from './connectors.ts';
import type { CarPath } from './path-geometry.ts';
import type { GraphArc } from './road-nodes.ts';
import type { RoadArc } from '../../../shared/driving/road-traffic.ts';
import type { NextArc } from './car-record.ts';

const { atan2, min, max, abs, random, PI } = Math;

const weightByRoadClass = [1.7, 1.5, 1, 0.3, 0.6];

/** достраивает маршрут, пока впереди меньше horizon метров */
export type ExtendRoute = (car: TrafficCar, horizon: number) => void;

interface RoutePlannerParts {
  traffic: TrafficState;
  world: TrafficWorld;
  graph: RoadGraph;
  laneOf: LaneOf;
  connectors: Connectors;
}

/** выбирает, куда машина поедет дальше, и достраивает её маршрут */
export function createRoutePlanner({ traffic, world, graph, laneOf, connectors }: RoutePlannerParts) {
  const { arcOf, outArcs, junctionCluster, isDeadEndArc } = graph;
  const crossInnerArcs = createClusterCrossing({ traffic, world, graph, laneOf });

  /** привлекательность поворота: прямо и по той же улице охотнее, из неудобной полосы и в тупик почти никогда */
  const turnWeight = (car: TrafficCar, lane: CarPath, option: GraphArc, turnAngle: number) => {
    const arc = lane.a;
    let weight = weightByRoadClass[option.r.roadClass];
    if (abs(turnAngle) < 0.5) {
      weight *= 3.2;
    }
    if (arc.r.nameIndex && arc.r.nameIndex == option.r.nameIndex) {
      weight *= 1.6;
    }
    if (isDeadEndArc(option)) {
      weight *= 0.0005;
    }
    if (turnAngle < -0.5 && lane.laneIndex > 0) {
      weight *= 0.02;
    }
    if (turnAngle > 0.5 && lane.laneIndex < arc.laneCount - 1) {
      weight *= 0.02;
    }
    if (car.bus && (option.r.roadClass > 2 || option.r.w < 8)) {
      weight *= 0.01;
    }
    if (isCrowded(traffic, option)) {
      weight *= 0.05;
    }
    return weight;
  };

  const chooseNextArc = (car: TrafficCar, lane: CarPath) => {
    const arc = lane.a;
    const options = outArcs(arc.to).filter((option) => option.edge !== arc.edge && !world.isRoadShut(option.r) && roadNet.turn(arc, option));
    const endSample = samplePath(lane, lane.len);
    let totalWeight = 0;
    let fallbackTurn: NextArc | null = null;
    const weighted: [weight: number, arc: GraphArc, turnAngle: number][] = [];
    for (const option of options) {
      const edge = option.edge;
      const heading = headingAtEnd(edge, option.direction > 0 ? -1 : 1);
      const hx = heading[0] * option.direction;
      const hy = heading[1] * option.direction;
      const turnCos = endSample[3] * hx + endSample[4] * hy;
      const turnSin = endSample[3] * hy - endSample[4] * hx;
      const turnAngle = atan2(turnSin, turnCos);
      if (turnCos < -0.86) {
        continue;
      }
      if (traffic.race && (roadNet.preference(lane,turnAngle)<1 || !option.laneCount ||
          !publicLane(option.r,option.direction,roadNet.lane(option,0,false)))) continue;
      if (option.r.roadClass == 4 && arc.r.roadClass != 4 && choice(car,random) < 0.5 && options.length > 1) {
        fallbackTurn = [option, turnAngle];
        continue;
      }
      totalWeight += turnWeight(car, lane, option, turnAngle) * roadNet.preference(lane, turnAngle);
      weighted.push([totalWeight, option, turnAngle]);
    }
    if (!weighted.length) {
      if (traffic.race) return fallbackTurn;
      return fallbackTurn || (arc.r.isOneWay || arc.len < 14 || arc.r.w < 9 || !roadNet.turn(arc, arcOf(arc.edge, -arc.direction)) ? null : [arcOf(arc.edge, -arc.direction), PI]);
    }
    const roll = choice(car,random) * totalWeight;
    return weighted.find((entry) => entry[0] >= roll)?.slice(1) as NextArc | undefined || [weighted[0][1], weighted[0][2]];
  };

  /** номер полосы на следующей дороге: поворот направо в крайнюю правую, налево в левую, прямо в ближайшую */
  const chooseLaneIndex = (lane: CarPath, nextArc: GraphArc, turnAngle: number, car: TrafficCar) => {
    if (car.convoyPlace !== undefined) {
      return -1;
    }
    if (car.bus || nextArc.laneCount < 2 || turnAngle > 2.6 || turnAngle < -0.5) {
      return 0;
    }
    if (turnAngle > 0.5) {
      return nextArc.laneCount - 1;
    }
    const endSample = samplePath(lane, lane.len);
    let bestOffset = 99;
    let bestLane = 0;
    for (let i = 0; i < nextArc.laneCount; i++) {
      const startSample = samplePath(laneOf(nextArc, i), 0);
      const offset = abs((startSample[0] - endSample[0]) * endSample[4] - (startSample[1] - endSample[1]) * endSample[3]);
      if (offset < bestOffset) {
        bestOffset = offset;
        bestLane = i;
      }
    }
    if (!junctionCluster(lane.a.to)) {
      return bestLane;
    }
    const laneCount = lane.a.laneCount;
    const currentLane = max(0, lane.laneIndex);
    return laneCount > nextArc.laneCount
      ? (((currentLane + 0.5) * nextArc.laneCount) / laneCount) | 0
      : clamp(bestLane, currentLane, nextArc.laneCount - laneCount + currentLane);
  };

  /** достраивает маршрут, пока впереди меньше horizon метров */
  return function extendRoute(car: TrafficCar, horizon: number) {
    let remaining = -car.routeDistance;
    for (const path of car.route) {
      remaining += path.len;
    }
    let guard = 0;
    for (; (remaining < horizon || (!car.next && car.route[car.route.length - 1].len < 25)) && guard++ < 14;) {
      const lastLane = car.route[car.route.length - 1];
      if (car.end) {
        break;
      }
      const choice = car.next ? car.next(lastLane) : chooseNextArc(car, lastLane);
      if (!choice) {
        car.end = 1;
        break;
      }
      let turnAngle = choice[1];
      const [nextArc, carriedStops] = crossInnerArcs(car, lastLane, choice[0]);
      if (nextArc !== choice[0]) {
        const endSample = samplePath(lastLane, lastLane.len);
        const heading = headingAtEnd(nextArc.edge, nextArc.direction > 0 ? -1 : 1);
        const hx = heading[0] * nextArc.direction;
        const hy = heading[1] * nextArc.direction;
        turnAngle = atan2(endSample[3] * hy - endSample[4] * hx, endSample[3] * hx + endSample[4] * hy);
      }
      const choiceIndex = chooseLaneIndex(lastLane, nextArc, turnAngle, car);
      const nextLane = laneOf(nextArc, roadNet.lane(nextArc, choiceIndex, car.bus));
      const isNewConnector = !connectors.hasConnector(lastLane, nextLane);
      const connector = connectors.connectLanes(lastLane, nextLane);
      if (isNewConnector && carriedStops.length && !lastLane.stopLines.some(([stopS]) => lastLane.len - stopS < 26)) {
        connector!.stopLines.push([min(0, carriedStops[0][0]), carriedStops[0][1]]);
      }
      car.route.push(connector!, nextLane);
      remaining += connector!.len + nextLane.len;
    }
  };
}
