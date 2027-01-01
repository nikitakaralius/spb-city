import { choice, publicLane } from './race-spawner.ts';
import { roadNet } from '../../../shared/driving/roads.ts';
import { samplePath } from './path-geometry.ts';
import { headingAtEnd } from './road-graph.ts';
import type { LaneOf, TrafficState, TrafficWorld } from '../cars.ts';
import type { GraphArc } from './road-nodes.ts';
import type { RoadGraph } from './road-graph.ts';
import type { TrafficCar } from './car-record.ts';
import type { CarPath, StopLine } from './path-geometry.ts';
import type { RoadArc } from '../../../shared/driving/road-traffic.ts';

const { atan2, random } = Math;

/** машин на участке уже больше половины того, что он вмещает */
export const isCrowded = (traffic: TrafficState, arc: GraphArc) => ((traffic.arcLoad.get(arc) || 0) * 9) / (arc.len * arc.laneCount + 12) > 0.5;

interface ClusterCrossingParts {
  traffic: TrafficState;
  world: TrafficWorld;
  graph: RoadGraph;
  laneOf: LaneOf;
}

/** ведёт машину через перекрёсток из нескольких узлов с короткими участками между ними */
export function createClusterCrossing({ traffic, world, graph, laneOf }: ClusterCrossingParts) {
  const { outArcs, junctionSetback, junctionCluster, innerCluster, isDeadEndArc } = graph;

  /** на составном перекрёстке выбирает следующий короткий участок внутри него */
  const chooseInnerArc = (car: TrafficCar, lastLane: CarPath, innerArc: GraphArc, options: GraphArc[]) => {
    const heading = headingAtEnd(innerArc.edge, innerArc.direction);
    const hx = heading[0] * innerArc.direction;
    const hy = heading[1] * innerArc.direction;
    const endSample = samplePath(lastLane, lastLane.len);
    let totalWeight = 0;
    const weighted = options.map((option: GraphArc) => {
      const optionHeading = headingAtEnd(option.edge, option.direction > 0 ? -1 : 1);
      const alignment = (hx * optionHeading[0] + hy * optionHeading[1]) * option.direction;
      const turnAngle = atan2(
        (endSample[3] * optionHeading[1] - endSample[4] * optionHeading[0]) * option.direction,
        (endSample[3] * optionHeading[0] + endSample[4] * optionHeading[1]) * option.direction,
      );
      const isWrongLane = (turnAngle > 0.6 && lastLane.laneIndex < lastLane.a.laneCount - 1) || (turnAngle < -0.6 && lastLane.laneIndex > 0);
      const weight =
        (alignment > 0.8 ? 4 : alignment > -0.5 ? 1 : 0.03) *
        ((endSample[3] * optionHeading[0] + endSample[4] * optionHeading[1]) * option.direction < -0.7 ? 0.002 : 1) *
        (isDeadEndArc(option) ? 0.0005 : 1) *
        (isWrongLane ? 0.04 : 1) *
        (option.r.roadClass == 4 ? 0.4 : 1) *
        (car.bus && option.r.roadClass > 2 ? 0.02 : 1) *
        (isCrowded(traffic, option) ? 0.1 : 1);
      return [(totalWeight += weight), option] as [number, GraphArc];
    });
    const roll = choice(car,random) * totalWeight;
    return weighted.find((entry) => entry[0] >= roll)![1];
  };

  /** проходит составной перекрёсток насквозь: первая дорога за ним и стоп-линии, встреченные внутри */
  return function crossInnerArcs(car: TrafficCar, lastLane: CarPath, firstArc: GraphArc): [GraphArc, StopLine[]] {
    const carriedStops: StopLine[] = [];
    let nextArc = firstArc;
    const cluster = junctionCluster(lastLane.a.to);
    if (!cluster || car.next) {
      return [nextArc, carriedStops];
    }
    let skippedLength = 0;
    for (; innerCluster(nextArc) === cluster && skippedLength < 40;) {
      const options = outArcs(nextArc.to).filter((option: RoadArc) =>
        (!traffic.race || (option.laneCount && publicLane(option.r,option.direction,roadNet.lane(option,0,false)))) &&
        option.edge !== nextArc.edge && !world.isRoadShut(option.r) && roadNet.turn(nextArc, option));
      if (!options.length) {
        break;
      }
      const followingArc = chooseInnerArc(car, lastLane, nextArc, options);
      const lane = laneOf(nextArc, 0);
      const baseS = junctionSetback(lastLane.a.edge, lastLane.a.direction) + skippedLength + junctionSetback(nextArc.edge, -nextArc.direction);
      for (const [stopS, phase] of lane.stopLines) {
        carriedStops.push([baseS + stopS, phase]);
      }
      skippedLength += nextArc.len;
      nextArc = followingArc;
    }
    return [nextArc, carriedStops];
  };
}
