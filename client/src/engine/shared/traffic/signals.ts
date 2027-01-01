import { roadControls } from '../driving/road-controls.ts';
const controls = roadControls();
import { vectorLength } from '../math/vector-length.ts';
import { hash01 } from '../city/grid.ts';
import type { City } from '../city/decode.ts';
import type { StreetNode, Road } from '../city/decode/roads-and-water.ts';

/** дорога у светофора: участок, место на нём, направление, расстояние до светофора, длина участка */
type SignalApproach = [road: Road, segment: number, along: number, ux: number, uy: number, distance: number, length: number];

interface Signal {
  x: number;
  y: number;
  w: SignalApproach[];
  /** номер другого светофора того же перекрёстка */
  parent: number;
  isCrossroad?: boolean;
}

/** стоп-линия: участок, место, направления 1 | 2, отступы вперёд и назад, фаза */
export type RoadStop = [segment: number, along: number, directions: number, stopForward: number, stopBackward: number, phase: number];

/** столб светофора: место, высота, направление, отступ вбок, фаза */
export type SignalPost = [x: number, y: number, z: number, dirX: number, dirY: number, side: number, phase: number];

export type TrafficSignals = ReturnType<typeof buildTrafficSignals>;

/** группирует светофоры, стоп-линии на дорогах и столбы */
export function buildTrafficSignals(city: City) {
  const signals: Signal[] = [];
  const signalGrid = new Map<number, Signal[]>();
  const roadStops = new Map<Road, RoadStop[]>();
  const posts: SignalPost[] = [];
  const crossingGrid = new Map<number, StreetNode[]>();
  const CELL = 16;
  const gridKey = (cellX: number, cellY: number) => cellX * 8191 + cellY;
  const floor = Math.floor;
  for (const node of city.streetNodes) {
    if (node[0] == 3) {
      const key = gridKey(floor(node[1] / 32), floor(node[2] / 32));
      const bucket = crossingGrid.get(key);
      if (bucket) {
        bucket.push(node);
      } else {
        crossingGrid.set(key, [node]);
      }
    } else if (node[0] == 1) {
      const signal: Signal = {
        x: node[1],
        y: node[2],
        w: [],
        parent: signals.length,
      };
      signals.push(signal);
      const key = gridKey(floor(signal.x / CELL), floor(signal.y / CELL));
      const bucket = signalGrid.get(key);
      if (bucket) {
        bucket.push(signal);
      } else {
        signalGrid.set(key, [signal]);
      }
    }
  }
  for (const road of city.roads) {
    if (road.roadClass > 4) {
      continue;
    }
    const points = road.points;
    for (let i = 0; i < points.length / 2 - 1; i++) {
      const startX = points[i * 2];
      const startY = points[i * 2 + 1];
      const endX = points[i * 2 + 2];
      const endY = points[i * 2 + 3];
      const dx = endX - startX;
      const dy = endY - startY;
      const segmentLength = vectorLength(dx, dy);
      if (!(segmentLength < 0.01)) {
        for (
          let cellX = floor((Math.min(startX, endX) - 1) / CELL), lastCellX = floor((Math.max(startX, endX) + 1) / CELL);
          cellX <= lastCellX;
          cellX++
        ) {
          for (
            let cellY = floor((Math.min(startY, endY) - 1) / CELL), lastCellY = floor((Math.max(startY, endY) + 1) / CELL);
            cellY <= lastCellY;
            cellY++
          ) {
            for (const signal of signalGrid.get(gridKey(cellX, cellY)) || []) {
              const along = Math.min(segmentLength, Math.max(0, ((signal.x - startX) * dx + (signal.y - startY) * dy) / segmentLength));
              const distance = vectorLength(
                startX + (dx / segmentLength) * along - signal.x,
                startY + (dy / segmentLength) * along - signal.y,
              );
              if (distance > 1.1) {
                continue;
              }
              const existing = signal.w.find((approach) => approach[0] === road);
              if (existing) {
                if (distance < existing[5]) {
                  existing[1] = i;
                  existing[2] = along;
                  existing[3] = dx / segmentLength;
                  existing[4] = dy / segmentLength;
                  existing[5] = distance;
                }
              } else {
                signal.w.push([road, i, along, dx / segmentLength, dy / segmentLength, distance, segmentLength]);
              }
            }
          }
        }
      }
    }
  }
  const findRoot = (index: number) => {
    for (; signals[index].parent != index;) {
      index = signals[index].parent = signals[signals[index].parent].parent;
    }
    return index;
  };
  const clusterGrid = new Map<number, number[]>();
  signals.forEach((signal, index) => {
    if (!signal.w.length) {
      return;
    }
    const cellX = floor(signal.x / 32);
    const cellY = floor(signal.y / 32);
    for (let dx = -1; dx < 2; dx++) {
      for (let dy = -1; dy < 2; dy++) {
        for (const otherIndex of clusterGrid.get(gridKey(cellX + dx, cellY + dy)) || []) {
          if (vectorLength(signals[otherIndex].x - signal.x, signals[otherIndex].y - signal.y) < 32) {
            signals[findRoot(index)].parent = findRoot(otherIndex);
          }
        }
      }
    }
    const key = gridKey(cellX, cellY);
    if (clusterGrid.has(key)) {
      clusterGrid.get(key)!.push(index);
    } else {
      clusterGrid.set(key, [index]);
    }
  });
  const clusters = new Map<number, Signal[]>();
  signals.forEach((signal, index) => {
    if (!signal.w.length) {
      return;
    }
    const root = findRoot(index);
    if (clusters.has(root)) {
      clusters.get(root)!.push(signal);
    } else {
      clusters.set(root, [signal]);
    }
  });
  for (const cluster of clusters.values()) {
    let centerX = 0;
    let centerY = 0;
    let mainApproach: SignalApproach | null = null;
    for (const signal of cluster) {
      centerX += signal.x / cluster.length;
      centerY += signal.y / cluster.length;
      for (const approach of signal.w) {
        if (
          !mainApproach ||
          approach[0].roadClass < mainApproach[0].roadClass ||
          (approach[0].roadClass == mainApproach[0].roadClass && approach[0].w > mainApproach[0].w)
        ) {
          mainApproach = approach;
        }
      }
    }
    const basePhase = hash01(centerX, centerY);
    for (const signal of cluster) {
      signal.isCrossroad = signal.w.some((approach) => Math.abs(approach[3] * signal.w[0][4] - approach[4] * signal.w[0][3]) > 0.5);
    }
    for (const signal of cluster) {
      const isCrossroad = signal.isCrossroad;
      for (const approach of signal.w) {
        const [road, segmentIndex, along, ux, uy, , segmentLength] = approach;
        const lastSegment = road.points.length / 2 - 1;
        const phase = (basePhase + (Math.abs(ux * mainApproach![3] + uy * mainApproach![4]) > 0.707 ? 0 : 0.5)) % 1;
        let directionMask = 0;
        let crossHalfWidth = 1;
        let stopForward = 1;
        let stopBackward = 1;
        if (isCrossroad) {
          for (const otherApproach of signal.w) {
            if (Math.abs(otherApproach[3] * uy - otherApproach[4] * ux) > 0.5) {
              crossHalfWidth = Math.max(crossHalfWidth, Math.min(13, otherApproach[0].w / 2 + 3.5));
            }
          }
        }
        for (const direction of road.isOneWay ? [road.rules?.direction === -1 ? -1 : 1] : [1, -1]) {
          if (direction > 0 ? segmentIndex == 0 && along < 0.7 : segmentIndex == lastSegment - 1 && along > segmentLength - 0.7) {
            continue;
          }
          const forwardX = ux * direction;
          const forwardY = uy * direction;
          if (
            (!isCrossroad && cluster.length > 1 && (centerX - signal.x) * forwardX + (centerY - signal.y) * forwardY < -3) ||
            cluster.some((other) => {
              const dx = signal.x - other.x;
              const dy = signal.y - other.y;
              const ahead = dx * forwardX + dy * forwardY;
              return (
                other !== signal &&
                ahead > 3 &&
                ahead < 34 &&
                Math.abs(dx * forwardY - dy * forwardX) < (ahead > 8 ? Math.max(7, Math.min(10, ahead * 0.7)) : 7) &&
                (other.isCrossroad || isCrossroad)
              );
            })
          ) {
            continue;
          }
          let stopDistance = crossHalfWidth;
          const cellX = floor(signal.x / 32);
          const cellY = floor(signal.y / 32);
          for (let offsetX = -1; offsetX < 2; offsetX++) {
            for (let offsetY = -1; offsetY < 2; offsetY++) {
              for (const crossing of crossingGrid.get(gridKey(cellX + offsetX, cellY + offsetY)) || []) {
                const dx = signal.x - crossing[1];
                const dy = signal.y - crossing[2];
                const ahead = dx * forwardX + dy * forwardY;
                if (ahead > -9 && ahead < stopDistance + 13 && ahead < 26 && Math.abs(dx * forwardY - dy * forwardX) < road.w / 2 + 3) {
                  stopDistance = Math.max(stopDistance, ahead + 4);
                }
              }
            }
          }
          if (direction > 0) {
            stopForward = stopDistance;
          } else {
            stopBackward = stopDistance;
          }
          directionMask |= direction > 0 ? 1 : 2;
          if (road.w >= 5 && controls.faces(road, signal.x, signal.y, direction)) {
            posts.push([
              signal.x - forwardX * stopDistance,
              signal.y - forwardY * stopDistance,
              road.z ? road.z[segmentIndex] : 0,
              forwardX,
              forwardY,
              road.w / 2 + 0.55,
              phase,
            ]);
          }
        }
        if (directionMask) {
          const stop: RoadStop = [segmentIndex, along, directionMask, stopForward, stopBackward, phase];
          if (roadStops.has(road)) {
            roadStops.get(road)!.push(stop);
          } else {
            roadStops.set(road, [stop]);
          }
        }
      }
    }
  }
  return {
    at: roadStops,
    list: posts,
  };
}
