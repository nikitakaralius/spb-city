import { vectorLength } from '../../shared/math/vector-length.ts';
import { CITY_MIN_X, CITY_MIN_Y, TILE_COLUMNS, TILE_ROWS, TILE_SIZE } from '../../shared/city/grid.ts';
import type { City } from '../../shared/city/decode.ts';

const HORIZON_BINS = 2880;

const BINS_PER_RADIAN = HORIZON_BINS / (Math.PI * 2);

const binCos = Float64Array.from({ length: HORIZON_BINS }, (_, bin) => Math.cos((bin + 0.5) / BINS_PER_RADIAN));

const binSin = Float64Array.from({ length: HORIZON_BINS }, (_, bin) => Math.sin((bin + 0.5) / BINS_PER_RADIAN));

const HORIZON_RINGS = [45, 110, 220, 420];

const HORIZON_FAR_RADIUS = 420;

const HORIZON_NEAR_RADIUS = 70;

/** отсекает скрытое за домами по горизонту с земли */
export interface HorizonOcclusion {
  far: Float32Array[];
  near: Float32Array[];
  /** 1: ничего не прятать */
  off?: number;
  /** до какого расстояния рисовать глубину стен заранее */
  prepassDistance?: number;
  eye(x: number, y: number, z: number, isEnabled: boolean): void;
  isBoxHidden(minX: number, minY: number, maxX: number, maxY: number, topZ: number): boolean;
}

export function createHorizonOcclusion(city: City): HorizonOcclusion {
  const buildings = city.buildings;
  const farHorizon = HORIZON_RINGS.map(() => new Float32Array(HORIZON_BINS));
  const nearHorizon = HORIZON_RINGS.map(() => new Float32Array(HORIZON_BINS));
  const occluderCache = new Map<number, Float64Array>();
  let farX = 1000000000;
  let farY = 0;
  let farZ = 0;
  let nearX = 1000000000;
  let nearY = 0;
  let nearZ = 0;
  let eyeX = 0;
  let eyeY = 0;
  let eyeZ = 0;
  let isActive = false;
  const passageGrid = new Map<number, number[]>();
  const gridKey = (x: number, y: number) => Math.floor(x / 60) * 4096 + Math.floor(y / 60);
  for (const passage of city.passages) {
    const points = passage.path;
    for (let i = 0; i < points.length - 2; i += 2) {
      const steps = Math.ceil(vectorLength(points[i + 2] - points[i], points[i + 3] - points[i + 1]) / 6) || 1;
      for (let k = 0; k <= steps; k++) {
        const x = points[i] + ((points[i + 2] - points[i]) * k) / steps;
        const y = points[i + 1] + ((points[i + 3] - points[i + 1]) * k) / steps;
        const key = gridKey(x, y);
        let cell = passageGrid.get(key);
        if (!cell) {
          passageGrid.set(key, (cell = []));
        }
        cell.push(x, y);
      }
    }
  }
  const touchesPassage = (minX: number, minY: number, maxX: number, maxY: number) => {
    for (let cellX = Math.floor((minX - 3) / 60); cellX <= Math.floor((maxX + 3) / 60); cellX++) {
      for (let cellY = Math.floor((minY - 3) / 60); cellY <= Math.floor((maxY + 3) / 60); cellY++) {
        const cell = passageGrid.get(cellX * 4096 + cellY);
        if (cell) {
          for (let i = 0; i < cell.length; i += 2) {
            if (cell[i] > minX - 3 && cell[i] < maxX + 3 && cell[i + 1] > minY - 3 && cell[i + 1] < maxY + 3) {
              return true;
            }
          }
        }
      }
    }
    return false;
  };
  const tileOccluders = (tileId: number) => {
    let cached = occluderCache.get(tileId);
    if (cached) {
      return cached;
    }
    const boxes: number[] = [];
    const tileStart = buildings.firstInTile[tileId];
    if (tileStart >= 0) {
      for (let building = tileStart; building < tileStart + buildings.countInTile[tileId]; building++) {
        if (
          buildings.baseHeightQuarters[building] > 1 ||
          buildings.heightQuarters[building] - buildings.baseHeightQuarters[building] < 20 ||
          buildings.flags[building] & 2 ||
          buildings.arch.has(building)
        ) {
          continue;
        }
        const ringStart = buildings.ring[buildings.firstRing[building]];
        const ringEnd = buildings.ring[buildings.firstRing[building] + 1];
        let minX = 1000000000;
        let minY = 1000000000;
        let maxX = -1000000000;
        let maxY = -1000000000;
        for (let i = ringStart; i < ringEnd; i++) {
          const x = buildings.pointX[i];
          const y = buildings.pointY[i];
          minX = Math.min(minX, x);
          maxX = Math.max(maxX, x);
          minY = Math.min(minY, y);
          maxY = Math.max(maxY, y);
        }
        if (!touchesPassage(minX, minY, maxX, maxY)) {
          boxes.push(minX, minY, maxX, maxY, buildings.heightQuarters[building] / 4 - 0.3, ringStart, ringEnd);
        }
      }
    }
    occluderCache.set(tileId, (cached = Float64Array.from(boxes)));
    if (occluderCache.size > 60) {
      occluderCache.delete(occluderCache.keys().next().value!);
    }
    return cached;
  };
  const drawWall = (horizon: Float32Array[], startX: number, startY: number, endX: number, endY: number, height: number) => {
    const cross = startX * endY - startY * endX;
    if (Math.abs(cross) < 0.001) {
      return;
    }
    let startBin = Math.atan2(startY, startX) * BINS_PER_RADIAN;
    let endBin = Math.atan2(endY, endX) * BINS_PER_RADIAN;
    if (cross < 0) {
      const swapped = startBin;
      startBin = endBin;
      endBin = swapped;
    }
    if (endBin < startBin) {
      endBin += HORIZON_BINS;
    }
    const firstBin = Math.ceil(startBin - 0.5);
    const lastBin = Math.floor(endBin - 0.5);
    if (lastBin < firstBin || lastBin - firstBin > HORIZON_BINS / 2) {
      return;
    }
    const dx = endY - startY;
    const dy = startX - endX;
    const lineOffset = startX * dx + startY * dy;
    for (let bin = firstBin; bin <= lastBin; bin++) {
      const slot = ((bin % HORIZON_BINS) + HORIZON_BINS) % HORIZON_BINS;
      const distance = lineOffset / (binCos[slot] * dx + binSin[slot] * dy);
      if (!(distance > 0.05)) {
        continue;
      }
      const slope = height / distance;
      for (let ring = 3; ring >= 0 && distance < HORIZON_RINGS[ring]; ring--) {
        if (slope > horizon[ring][slot]) {
          horizon[ring][slot] = slope;
        }
      }
    }
  };
  const rebuildHorizon = (horizon: Float32Array[], minRadius: number, maxRadius: number) => {
    for (const ringBins of horizon) {
      ringBins.fill(-9);
    }
    const firstColumn = Math.floor((eyeX - maxRadius - CITY_MIN_X) / TILE_SIZE);
    const lastColumn = Math.floor((eyeX + maxRadius - CITY_MIN_X) / TILE_SIZE);
    const firstRow = Math.floor((eyeY - maxRadius - CITY_MIN_Y) / TILE_SIZE);
    const lastRow = Math.floor((eyeY + maxRadius - CITY_MIN_Y) / TILE_SIZE);
    for (let row = Math.max(0, firstRow); row <= Math.min(TILE_ROWS - 1, lastRow); row++) {
      for (let column = Math.max(0, firstColumn); column <= Math.min(TILE_COLUMNS - 1, lastColumn); column++) {
        const boxes = tileOccluders(row * TILE_COLUMNS + column);
        for (let i = 0; i < boxes.length; i += 7) {
          const dx = Math.max(boxes[i] - eyeX, eyeX - boxes[i + 2], 0);
          const dy = Math.max(boxes[i + 1] - eyeY, eyeY - boxes[i + 3], 0);
          const distanceSq = dx * dx + dy * dy;
          if (distanceSq >= maxRadius * maxRadius || distanceSq < minRadius * minRadius) {
            continue;
          }
          const height = boxes[i + 4] - eyeZ;
          const ringStart = boxes[i + 5];
          const ringEnd = boxes[i + 6];
          let prevX = buildings.pointX[ringEnd - 1] - eyeX;
          let prevY = buildings.pointY[ringEnd - 1] - eyeY;
          for (let pointIndex = ringStart; pointIndex < ringEnd; pointIndex++) {
            const x = buildings.pointX[pointIndex] - eyeX;
            const y = buildings.pointY[pointIndex] - eyeY;
            drawWall(horizon, prevX, prevY, x, y, height);
            prevX = x;
            prevY = y;
          }
        }
      }
    }
  };
  return {
    far: farHorizon,
    near: nearHorizon,
    eye(x: number, y: number, z: number, isEnabled: boolean) {
      isActive = isEnabled && z < 45;
      if (!isActive) {
        return;
      }
      eyeX = x;
      eyeY = y;
      eyeZ = z;
      if (Math.abs(x - farX) + Math.abs(y - farY) + Math.abs(z - farZ) * 3 > 2) {
        farX = x;
        farY = y;
        farZ = z;
        rebuildHorizon(farHorizon, HORIZON_NEAR_RADIUS - 3, HORIZON_FAR_RADIUS);
        nearX = 1000000000;
      }
      if (Math.abs(x - nearX) + Math.abs(y - nearY) + Math.abs(z - nearZ) > 0.02) {
        nearX = x;
        nearY = y;
        nearZ = z;
        rebuildHorizon(nearHorizon, 0, HORIZON_NEAR_RADIUS);
      }
    },
    isBoxHidden(minX: number, minY: number, maxX: number, maxY: number, topZ: number) {
      if (!isActive) {
        return false;
      }
      const dx = Math.max(minX - eyeX, eyeX - maxX, 0);
      const dy = Math.max(minY - eyeY, eyeY - maxY, 0);
      const distance = vectorLength(dx, dy);
      let ring = 3;
      for (; ring >= 0 && HORIZON_RINGS[ring] > distance;) {
        ring--;
      }
      if (ring < 0) {
        return false;
      }
      let minAngle = 1000000000;
      let maxAngle = -1000000000;
      const centerAngle = Math.atan2((minY + maxY) / 2 - eyeY, (minX + maxX) / 2 - eyeX);
      for (let corner = 0; corner < 4; corner++) {
        let angle = Math.atan2((corner & 1 ? maxY : minY) - eyeY, (corner & 2 ? maxX : minX) - eyeX) - centerAngle;
        angle -= Math.round(angle / (Math.PI * 2)) * Math.PI * 2;
        minAngle = Math.min(minAngle, angle);
        maxAngle = Math.max(maxAngle, angle);
      }
      const slope =
        (topZ - eyeZ) /
        (topZ > eyeZ
          ? distance
          : vectorLength(Math.max(Math.abs(minX - eyeX), Math.abs(maxX - eyeX)), Math.max(Math.abs(minY - eyeY), Math.abs(maxY - eyeY))));
      const farBins = farHorizon[ring];
      const nearBins = nearHorizon[ring];
      for (
        let bin = Math.floor((centerAngle + minAngle) * BINS_PER_RADIAN) - 1,
          lastBin = Math.ceil((centerAngle + maxAngle) * BINS_PER_RADIAN) + 1;
        bin <= lastBin;
        bin++
      ) {
        const slot = ((bin % HORIZON_BINS) + HORIZON_BINS) % HORIZON_BINS;
        if (farBins[slot] <= slope && nearBins[slot] <= slope) {
          return false;
        }
      }
      return true;
    },
  };
}
