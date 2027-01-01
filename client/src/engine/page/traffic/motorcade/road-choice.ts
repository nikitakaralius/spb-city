import { roadNet } from '../../../shared/driving/roads.ts';
import type { CarTraffic } from '../cars.ts';
import type { City } from '../../../shared/city/decode.ts';
import type { Road } from '../../../shared/city/decode/roads-and-water.ts';
import type { Flag } from '../../../shared/math/scalar.ts';
import type { GraphArc } from '../cars/road-nodes.ts';
import type { RoadArc } from '../../../shared/driving/road-traffic.ts';

const { max, min } = Math;

export type RoadChoice = ReturnType<typeof createRoadChoice>;

interface RoadChoiceParts {
  traffic: CarTraffic;
  city: City;
  isRoadShut: (road: Road) => boolean;
  isOnTramTrack: (x: number, y: number) => boolean;
}

/** выбирает, по каким улицам ехать: широкие, прямо, без трамвайных путей, с запасом дороги впереди */
export const createRoadChoice = ({ traffic, city, isRoadShut, isOnTramTrack }: RoadChoiceParts) => {
  const isMajorRoad = (road: Road, isLoose?: Flag) =>
    road.roadClass > 0 && road.roadClass < 3 && road.w >= (isLoose ? 7 : 9) && road.points.length >= 4 && !isRoadShut(road);

  const roadRank = (road: Road) =>
    [0, 1.5, 0.9][road.roadClass] +
    min(0.8, road.w / 22) +
    (road.nameIndex && city.names[road.nameIndex - 1] == 'Невский проспект' ? 2 : 0);

  /** направления в начале и в конце улицы по ходу движения */
  const arcHeadings = (arc: GraphArc) => {
    const headingForward = traffic.headAt(arc.edge, 1);
    const headingBackward = traffic.headAt(arc.edge, -1);
    return arc.direction > 0
      ? [headingBackward, headingForward]
      : [
          [-headingForward[0], -headingForward[1]],
          [-headingBackward[0], -headingBackward[1]],
        ];
  };

  const measureTramTrack = (arc: GraphArc) => {
    const lane = traffic.lane(arc, -1);
    let onTrackCount = 0;
    let sampleCount = 0;
    for (let s = 0; s < lane.len; s += 9) {
      const point = traffic.pos(
        {
          route: [lane],
        },
        s,
      );
      sampleCount++;
      if (isOnTramTrack(point[0], point[1])) {
        onTrackCount++;
      }
    }
    return onTrackCount > 1 && onTrackCount / sampleCount > 0.3 ? 1 : 0;
  };

  const isAlongTramTrack = (arc: GraphArc) => (arc.isOnTramTrack ??= measureTramTrack(arc));

  const isUnsuitable = (arc: GraphArc, isRelaxed: Flag | undefined) =>
    isRelaxed ? isRoadShut(arc.r) || arc.r.roadClass > 3 || arc.r.w < 5 : !isMajorRoad(arc.r, 1) || isAlongTramTrack(arc);

  /** соседние улицы с оценкой: чем прямее и важнее, тем лучше */
  const adjacentArcs = (arc: GraphArc, isIncoming?: Flag, isRelaxed?: Flag) => {
    const node = isIncoming ? arc.from : arc.to;
    const headings = arcHeadings(arc);
    const ownHeading = isIncoming ? headings[0] : headings[1];
    const scored: [score: number, arc: GraphArc][] = [];
    for (const other of isIncoming ? traffic.inArcs(node) : traffic.outs(node)) {
      if (
        other.edge === arc.edge ||
        !(isIncoming ? roadNet.turn(other, arc) : roadNet.turn(arc, other)) ||
        isUnsuitable(other, isRelaxed)
      ) {
        continue;
      }
      const otherHeadings = arcHeadings(other);
      const otherHeading = isIncoming ? otherHeadings[1] : otherHeadings[0];
      const alignment = ownHeading[0] * otherHeading[0] + ownHeading[1] * otherHeading[1];
      if (alignment >= (isRelaxed ? -0.5 : 0.1)) {
        scored.push([alignment * 3 + roadRank(other.r) + (other.r.nameIndex && other.r.nameIndex === arc.r.nameIndex ? 1.2 : 0), other]);
      }
    }
    return scored;
  };

  /** сколько метров можно проехать дальше, но не больше need */
  const reachableLength = (arc: GraphArc, need: number, depth: number, visited: Set<GraphArc>) => {
    if (need <= 0 || !depth || visited.has(arc)) {
      return 0;
    }
    visited.add(arc);
    let longest = 0;
    for (const [, following] of adjacentArcs(arc)) {
      longest = max(longest, min(need, following.len + reachableLength(following, need - following.len, depth - 1, visited)));
      if (longest >= need) {
        break;
      }
    }
    return longest;
  };

  /** лучшая следующая улица, а с isIncoming лучшая предыдущая */
  const bestAdjacentArc = (arc: GraphArc, isIncoming?: Flag) => {
    let bestScore = -9;
    let bestArc: GraphArc | null = null;
    for (const [score, candidate] of adjacentArcs(arc, isIncoming)) {
      const total = score + (isIncoming ? 0 : reachableLength(candidate, 700, 40, new Set([arc])) / 100);
      if (total > bestScore) {
        bestScore = total;
        bestArc = candidate;
      }
    }
    if (!bestArc && !isIncoming) {
      for (const [score, candidate] of adjacentArcs(arc, 0, 1)) {
        if (score > bestScore) {
          bestScore = score;
          bestArc = candidate;
        }
      }
    }
    return bestArc;
  };

  return { isMajorRoad, roadRank, arcHeadings, isAlongTramTrack, reachableLength, bestAdjacentArc };
};
