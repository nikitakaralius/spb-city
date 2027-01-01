import { hooks } from '../../../game.ts';
import { vectorLength } from '../../shared/math/vector-length.ts';
import { TILE_COLUMNS, tileIndexAt } from '../../shared/city/grid.ts';
import { createLandmarkTops } from '../../shared/landmarks/tops.ts';
import { createBuildingHitTest } from '../city/queries.ts';
import { TRAM_DOOR_Z } from '../people/tram-passengers.ts';
import { detailTiles, tileStreamingState } from '../tiles/tile-streaming.ts';
import { streetTrafficState } from '../traffic/street-traffic.ts';
import { player } from './placement.ts';
import { floodState } from '../water/flood.ts';
import { boardTram, salonPosition } from './tram-mode.ts';
import { clamp } from '../../shared/math/scalar.ts';
import type { Passage } from '../../shared/city/decode/buildings.ts';

/** отрезок стены: x1, y1, x2, y2, у некоторых ещё верх и низ */
export type WallSegment = number[] & { isFence?: boolean };

/** сквозной проход с рамкой, внутри которой он режет стены */
type BoundedPassage = Passage & { bounds?: number[] };

type SegmentBuilder = Generator<undefined, WallSegment[]>;

export const collisionState = {
  landmarkSegments: [] as WallSegment[],
  landmarkOutlines: null as number[][] | null,
  landmarkTops: createLandmarkTops(),
};

export const wallSegmentsByTile = new Map<number, WallSegment[]>();

let passagesByTile: Map<number, BoundedPassage[]> | undefined;

/** ограды плитки, по пять чисел: два конца и верх */
export const yardSegmentsByTile = new Map<number, ArrayLike<number> & Iterable<number> & { slice(from: number, to: number): Iterable<number> }>();

export const segmentBuilders = new Map<number, SegmentBuilder>();

export const wallSegmentsOf = (tileIndex: number) => {
  const ready = wallSegmentsByTile.get(tileIndex);
  if (ready) {
    return ready;
  }
  const builder = segmentBuilders.get(tileIndex) || buildWallSegments(tileIndex);
  let step: IteratorResult<undefined, WallSegment[]>;
  do {
    step = builder.next();
  } while (!step.done);
  segmentBuilders.delete(tileIndex);
  wallSegmentsByTile.set(tileIndex, step.value);
  return step.value;
};

export const prepareWallSegments = (tileIndex: number, budgetMs = 2) => {
  if (wallSegmentsByTile.has(tileIndex)) {
    return true;
  }
  let builder = segmentBuilders.get(tileIndex);
  if (!builder) {
    if (segmentBuilders.size > 40) {
      segmentBuilders.clear();
    }
    segmentBuilders.set(tileIndex, (builder = buildWallSegments(tileIndex)));
  }
  for (const startedAt = performance.now(); performance.now() - startedAt < budgetMs;) {
    const step = builder.next();
    if (step.done) {
      segmentBuilders.delete(tileIndex);
      wallSegmentsByTile.set(tileIndex, step.value);
      return true;
    }
  }
  return false;
};

/** генератор отрезков: дома, арки, проходы, достопримечательности */
function* buildWallSegments(tileIndex: number): SegmentBuilder {
  const segments: WallSegment[] = [];
  if (!passagesByTile) {
    passagesByTile = new Map();
    for (const passage of tileStreamingState.city.passages as BoundedPassage[]) {
      const ownerTile = tileIndexAt(passage.path[0], passage.path[1]);
      let bucket = passagesByTile.get(ownerTile);
      if (!bucket) {
        passagesByTile.set(ownerTile, (bucket = []));
      }
      bucket.push(passage);
      const points = passage.path;
      const margin = passage.w / 2 + 1.18;
      const bounds = (passage.bounds = [1000000000, 1000000000, -1000000000, -1000000000]);
      for (let i = 0; i < points.length; i += 2) {
        bounds[0] = Math.min(bounds[0], points[i] - margin);
        bounds[1] = Math.min(bounds[1], points[i + 1] - margin);
        bounds[2] = Math.max(bounds[2], points[i] + margin);
        bounds[3] = Math.max(bounds[3], points[i + 1] + margin);
      }
    }
  }
  const nearbyPassages: BoundedPassage[] = [];
  for (let rowOffset = -1; rowOffset < 2; rowOffset++) {
    for (let columnOffset = -1; columnOffset < 2; columnOffset++) {
      nearbyPassages.push(...(passagesByTile.get(tileIndex + rowOffset * TILE_COLUMNS + columnOffset) || []));
    }
  }
  const cutByPassages = (sourceSegments: WallSegment[], ownPassage?: Passage) => {
    let remaining = sourceSegments;
    let minX = 1000000000;
    let minY = 1000000000;
    let maxX = -1000000000;
    let maxY = -1000000000;
    for (const segment of sourceSegments) {
      minX = Math.min(minX, segment[0], segment[2]);
      maxX = Math.max(maxX, segment[0], segment[2]);
      minY = Math.min(minY, segment[1], segment[3]);
      maxY = Math.max(maxY, segment[1], segment[3]);
    }
    for (const passage of nearbyPassages) {
      const bounds = passage.bounds!;
      if (passage === ownPassage || bounds[0] > maxX || bounds[2] < minX || bounds[1] > maxY || bounds[3] < minY) {
        continue;
      }
      const points = passage.path;
      const halfWidth = passage.w / 2 - 0.12;
      for (let i = 0; i < points.length - 2; i += 2) {
        let directionX = points[i + 2] - points[i];
        let directionY = points[i + 3] - points[i + 1];
        const pieceLength = vectorLength(directionX, directionY);
        if (pieceLength < 0.1) {
          continue;
        }
        directionX /= pieceLength;
        directionY /= pieceLength;
        const margin = halfWidth + 1.3;
        const boxMinX = Math.min(points[i], points[i + 2]) - margin;
        const boxMaxX = Math.max(points[i], points[i + 2]) + margin;
        const boxMinY = Math.min(points[i + 1], points[i + 3]) - margin;
        const boxMaxY = Math.max(points[i + 1], points[i + 3]) + margin;
        const touchesBox = (segment: number[]) =>
          (segment[0] > boxMinX || segment[2] > boxMinX) &&
          (segment[0] < boxMaxX || segment[2] < boxMaxX) &&
          (segment[1] > boxMinY || segment[3] > boxMinY) &&
          (segment[1] < boxMaxY || segment[3] < boxMaxY);
        if (!remaining.some(touchesBox)) {
          continue;
        }
        const pieces: WallSegment[] = [];
        for (const segment of remaining) {
          if (!touchesBox(segment)) {
            pieces.push(segment);
            continue;
          }
          const startAlong = (segment[0] - points[i]) * directionX + (segment[1] - points[i + 1]) * directionY;
          const startAcross = -(segment[0] - points[i]) * directionY + (segment[1] - points[i + 1]) * directionX;
          const endAlong = (segment[2] - points[i]) * directionX + (segment[3] - points[i + 1]) * directionY;
          const endAcross = -(segment[2] - points[i]) * directionY + (segment[3] - points[i + 1]) * directionX;
          let enterT = 0;
          let exitT = 1;
          let isCrossing = true;
          for (const [start, delta, lowLimit, highLimit] of [
            [startAlong, endAlong - startAlong, -1.2, pieceLength + 1.2],
            [startAcross, endAcross - startAcross, -halfWidth, halfWidth],
          ]) {
            if (Math.abs(delta) < 0.000001) {
              if (start < lowLimit || start > highLimit) {
                isCrossing = false;
              }
            } else {
              let nearT = (lowLimit - start) / delta;
              let farT = (highLimit - start) / delta;
              if (nearT > farT) {
                [nearT, farT] = [farT, nearT];
              }
              enterT = Math.max(enterT, nearT);
              exitT = Math.min(exitT, farT);
            }
          }
          if (!isCrossing || enterT >= exitT) {
            pieces.push(segment);
            continue;
          }
          const pointAt = (t: number) => [segment[0] + (segment[2] - segment[0]) * t, segment[1] + (segment[3] - segment[1]) * t];
          const enterPoint = pointAt(enterT);
          const exitPoint = pointAt(exitT);
          if (enterT > 0.001) {
            pieces.push([segment[0], segment[1], ...enterPoint]);
          }
          if (exitT < 0.999) {
            pieces.push([...exitPoint, segment[2], segment[3]]);
          }
        }
        remaining = pieces;
      }
    }
    return remaining;
  };
  const buildings = tileStreamingState.city.buildings;
  const firstBuilding = buildings.firstInTile[tileIndex];
  if (firstBuilding >= 0) {
    for (let buildingIndex = firstBuilding; buildingIndex < firstBuilding + buildings.countInTile[tileIndex]; buildingIndex++) {
      if (!(buildingIndex & 7)) {
        yield;
      }
      if (buildings.baseHeightQuarters[buildingIndex] > 9) {
        continue;
      }
      const arches = buildings.arch.get(buildingIndex);
      const edges: number[][] = [];
      let edgeNumber = 0;
      for (let ringIndex = buildings.firstRing[buildingIndex]; ringIndex < buildings.firstRing[buildingIndex + 1]; ringIndex++) {
        const ringStart = buildings.ring[ringIndex];
        const ringEnd = buildings.ring[ringIndex + 1];
        for (let pointIndex = ringStart; pointIndex < ringEnd; pointIndex++) {
          const nextPoint = pointIndex + 1 < ringEnd ? pointIndex + 1 : ringStart;
          const startX = buildings.pointX[pointIndex];
          const startY = buildings.pointY[pointIndex];
          const endX = buildings.pointX[nextPoint];
          const endY = buildings.pointY[nextPoint];
          const arch = arches && arches.find((candidateArch) => candidateArch[0] == edgeNumber);
          edgeNumber++;
          if (arch) {
            const edgeLength = vectorLength(endX - startX, endY - startY);
            const archHalfWidth = arch[2] ? 1 : 1.55;
            const gapStart = (arch[1] - archHalfWidth) / edgeLength;
            const gapEnd = (arch[1] + archHalfWidth) / edgeLength;
            edges.push(
              [startX, startY, startX + (endX - startX) * gapStart, startY + (endY - startY) * gapStart],
              [startX + (endX - startX) * gapEnd, startY + (endY - startY) * gapEnd, endX, endY],
            );
          } else {
            edges.push([startX, startY, endX, endY]);
          }
        }
      }
      for (const segment of cutByPassages(edges)) {
        segments.push(segment);
      }
    }
  }
  for (const passage of passagesByTile.get(tileIndex) || []) {
    const points = passage.path;
    const sideSegments: number[][] = [];
    for (let i = 0; i < points.length - 2; i += 2) {
      const dx = points[i + 2] - points[i];
      const dy = points[i + 3] - points[i + 1];
      const pieceLength = vectorLength(dx, dy) || 1;
      const halfWidth = passage.w / 2;
      const offsetX = (-dy / pieceLength) * halfWidth;
      const offsetY = (dx / pieceLength) * halfWidth;
      for (const side of [1, -1]) {
        sideSegments.push([
          points[i] + offsetX * side,
          points[i + 1] + offsetY * side,
          points[i + 2] + offsetX * side,
          points[i + 3] + offsetY * side,
        ]);
      }
    }
    yield;
    segments.push(...cutByPassages(sideSegments, passage));
  }
  for (const landmarkSegment of collisionState.landmarkSegments) {
    if (tileIndexAt(landmarkSegment[0], landmarkSegment[1]) == tileIndex) {
      segments.push(landmarkSegment);
    }
  }
  const yardSegments = yardSegmentsByTile.get(tileIndex);
  if (yardSegments) {
    for (let i = 0; i < yardSegments.length; i += 5) {
      segments.push(Object.assign([...yardSegments.slice(i, i + 5)], { isFence: true }));
    }
  }
  return segments;
}

/** насколько ниже верха ограды могут быть ноги, чтобы перемахнуть её в прыжке */
const LEG_LIFT = 0.42;

/** выше этой ограды прыжок не достаёт */
const JUMPABLE_TOP = 1.5;

/** отодвигает круг от стен, возвращает точку и мешает ли низкая ограда; feetZ: высота ног в прыжке */
export function pushOutOfWalls(x: number, y: number, radius: number, feetZ = -Infinity): [x: number, y: number, isAtLowFence: boolean] {
  let isAtLowFence = false;
  for (let pass = 0; pass < 3; pass++) {
    let wasPushed = false;
    for (let rowOffset = -1; rowOffset < 2; rowOffset++) {
      for (let columnOffset = -1; columnOffset < 2; columnOffset++) {
        const tileIndex = tileIndexAt(x + columnOffset * 40, y + rowOffset * 40);
        if (!((columnOffset || rowOffset) && tileIndex == tileIndexAt(x, y) && (columnOffset || rowOffset))) {
          for (const segment of wallSegmentsOf(tileIndex)) {
            if (
              segment[4] < player.g ||
              segment[5] > player.g ||
              (segment.isFence && feetZ > segment[4] - LEG_LIFT) ||
              Math.min(segment[0], segment[2]) > x + radius ||
              Math.max(segment[0], segment[2]) < x - radius ||
              Math.min(segment[1], segment[3]) > y + radius ||
              Math.max(segment[1], segment[3]) < y - radius
            ) {
              continue;
            }
            const dx = segment[2] - segment[0];
            const dy = segment[3] - segment[1];
            let t = ((x - segment[0]) * dx + (y - segment[1]) * dy) / (dx * dx + dy * dy + 1e-9);
            t = clamp(t, 0, 1);
            const awayX = x - segment[0] - dx * t;
            const awayY = y - segment[1] - dy * t;
            const distance = vectorLength(awayX, awayY);
            if (distance < radius && distance > 0.000001) {
              x += (awayX / distance) * (radius - distance);
              y += (awayY / distance) * (radius - distance);
              wasPushed = true;
              isAtLowFence ||= segment.isFence! && segment[4] < JUMPABLE_TOP;
            }
          }
        }
      }
    }
    if (!wasPushed) {
      break;
    }
  }
  return [x, y, isAtLowFence];
}

let buildingHitTest: ReturnType<typeof createBuildingHitTest> | undefined;

export function isInsideBuilding(x: number, y: number) {
  return (buildingHitTest ||= createBuildingHitTest(tileStreamingState.city.buildings))(x, y);
}

let landmarkEdgesByRow = null as unknown as Map<number, number[][]>;

let indexedEdgeCount = -1;

/** стены достопримечательностей в полосе точки */
const landmarkEdgesNear = (y: number) => {
  if (indexedEdgeCount !== collisionState.landmarkOutlines!.length) {
    indexedEdgeCount = collisionState.landmarkOutlines!.length;
    landmarkEdgesByRow = new Map();
    for (const segment of collisionState.landmarkOutlines!) {
      if (segment[1] != segment[3]) {
        for (
          let row = Math.floor(Math.min(segment[1], segment[3]) / 4), lastRow = Math.floor(Math.max(segment[1], segment[3]) / 4);
          row <= lastRow;
          row++
        ) {
          const bucket = landmarkEdgesByRow.get(row);
          if (bucket) {
            bucket.push(segment);
          } else {
            landmarkEdgesByRow.set(row, [segment]);
          }
        }
      }
    }
  }
  return landmarkEdgesByRow.get(Math.floor(y / 4)) || [];
};

export const isInsideLandmark = (x: number, y: number) => {
  let rightWinding = 0;
  let leftWinding = 0;
  if (collisionState.landmarkOutlines) {
    for (const segment of landmarkEdgesNear(y)) {
      const startsAbove = segment[1] > y;
      const endsAbove = segment[3] > y;
      if (startsAbove != endsAbove) {
        if (((segment[2] - segment[0]) * (y - segment[1])) / (segment[3] - segment[1]) + segment[0] > x) {
          rightWinding += endsAbove ? 1 : -1;
        } else {
          leftWinding += endsAbove ? 1 : -1;
        }
      }
    }
  }
  return rightWinding != 0 && leftWinding != 0;
};

/** не пускает сквозь трамвай, в открытую дверь сажает */
export function collideWithTrams(x: number, y: number) {
  if (!streetTrafficState.trams || floodState.waterLevel > -0.2) {
    return [x, y];
  }
  for (const tram of streetTrafficState.trams) {
    if (!(!tram.sections || tram.distance > 40 || player.eyeHeight - 1.72 > tram.z + 2.6 || player.eyeHeight + 1 < tram.z)) {
      for (let sectionIndex = 0; sectionIndex < 2; sectionIndex++) {
        const [sectionX, sectionY, heading] = tram.sections[sectionIndex];
        const headingSin = Math.sin(heading);
        const headingCos = Math.cos(heading);
        const dx = x - sectionX;
        const dy = y - sectionY;
        const along = dx * headingSin + dy * headingCos;
        const across = dx * headingCos - dy * headingSin;
        const halfLength = 6.95;
        const halfWidth = 1.68;
        if (Math.abs(along) > halfLength || Math.abs(across) > halfWidth) {
          continue;
        }
        const openDoorZ = across > 0 && tram.doorOpenness! > 0.7 && TRAM_DOOR_Z.find((doorZ) => Math.abs(along - doorZ) < 0.42);
        if (openDoorZ !== false && openDoorZ !== undefined) {
          if (across < 1.05) {
            boardTram(tram);
            salonPosition[0] = 0.6;
            salonPosition[1] = sectionIndex ? -5.3 : openDoorZ;
            return [x, y];
          }
          continue;
        }
        if (halfWidth - Math.abs(across) < halfLength - Math.abs(along)) {
          const sideLimit = across < 0 ? -halfWidth : halfWidth;
          x += (sideLimit - across) * headingCos;
          y -= (sideLimit - across) * headingSin;
        } else {
          const endLimit = along < 0 ? -halfLength : halfLength;
          x += (endLimit - along) * headingSin;
          y += (endLimit - along) * headingCos;
        }
      }
    }
  }
  return [x, y];
}

/** не пускает сквозь стоящие машины */
export function collideWithParkedCars(previousX: number, previousY: number, x: number, y: number): number[] {
  const crashBlock = hooks.crash.block(x, y);
  if (crashBlock) {
    return crashBlock;
  }
  if (player.eyeHeight - 1.72 > 1.2) {
    return [x, y];
  }
  const tile = detailTiles.get(tileIndexAt(x, y));
  if (!tile || !tile.park) {
    return [x, y];
  }
  const parked = tile.park;
  const localX = x - tile.origin[0];
  const localZ = tile.origin[1] - y;
  for (let i = 0; i < parked.length; i += 4) {
    const dx = localX - parked[i];
    const dz = localZ - parked[i + 1];
    if (dx * dx + dz * dz > 8) {
      continue;
    }
    const carSin = Math.sin(parked[i + 2]);
    const carCos = Math.cos(parked[i + 2]);
    const along = dx * carSin + dz * carCos;
    const across = dx * carCos - dz * carSin;
    if (Math.abs(along) > 2.55 || Math.abs(across) > 1.22) {
      continue;
    }
    const previousDx = previousX - tile.origin[0] - parked[i];
    const previousDz = tile.origin[1] - previousY - parked[i + 1];
    const previousAlong = previousDx * carSin + previousDz * carCos;
    const previousAcross = previousDx * carCos - previousDz * carSin;
    if (Math.abs(previousAlong) < 2.54 && Math.abs(previousAcross) < 1.21) {
      continue;
    }
    const isSideHit = Math.abs(previousAcross) >= 1.21;
    const newAlong = isSideHit ? along : Math.sign(previousAlong) * 2.56;
    const newAcross = isSideHit ? Math.sign(previousAcross) * 1.23 : across;
    return [
      tile.origin[0] + parked[i] + newAlong * carSin + newAcross * carCos,
      tile.origin[1] - (parked[i + 1] + newAlong * carCos - newAcross * carSin),
    ];
  }
  return [x, y];
}
