import { roadCtl } from '../street.ts';
import { workerCityState } from '../worker-city.ts';
import { cityBridgeCeiling } from '../../geometry/roads.ts';
import { vectorLength } from '../../../shared/math/vector-length.ts';
import type { Vec3 } from '../../../shared/math/vec3.ts';
import type { StreetTileParts } from '../build-street-tile.ts';

/** рисует ленту вдоль линии: рвёт её на переходах и въездах в туннель, кладёт на мост */
export function createRoadRibbon({ originX, originY, decals, roads }: Pick<StreetTileParts, 'originX' | 'originY' | 'decals' | 'roads'>) {
  const crossingPoints = roadCtl.gaps(roads);
  const centerX = originX + 250;
  const centerY = originY + 250;
  const bridgeCeiling = cityBridgeCeiling();
  return (path: ArrayLike<number>, heights: ArrayLike<number> | null | undefined, width: number, material: number, color: number[], lift: number, junctionTrim: number, deckTop?: number) => {
    const pointCount = path.length / 2;
    const isDraped = heights && !(deckTop! > 2.7) && bridgeCeiling;
    const offsets = isDraped && width > 4 ? [0.5, 0.25, 0, -0.25, -0.5] : [0.5, -0.5];
    const offsetCount = offsets.length;
    let strip: number[][] = [];
    let travelled = 0;
    const flushStrip = () => {
      let previousRow: number | undefined;
      if (material == 5 && strip.length > 1) {
        strip = fadeStripEnds(strip);
      }
      for (let i = 0; i < strip.length; i++) {
        const point = strip[i];
        const previous = strip[Math.max(0, i - 1)];
        const next = strip[Math.min(strip.length - 1, i + 1)];
        const tangentLength = vectorLength(next[0] - previous[0], next[1] - previous[1]) || 1;
        const nx = -(next[1] - previous[1]) / tangentLength;
        const ny = (next[0] - previous[0]) / tangentLength;
        const vertexRow = offsets.map((offset) => {
          const x = point[0] + nx * width * offset;
          const y = point[1] + ny * width * offset;
          return decals.addVertex(
            x - originX,
            (isDraped ? bridgeCeiling(x, y, point[2]) : point[2]) + lift,
            -(y - originY),
            material,
            0,
            1,
            0,
            ...(color as Vec3),
            point[3] % 1400,
            width * offset,
            point[4] ?? 255,
          );
        })[0];
        if (
          previousRow !== undefined &&
          Math.abs((previous[0] + point[0]) / 2 - centerX) <= 250 &&
          Math.abs((previous[1] + point[1]) / 2 - centerY) <= 250 &&
          point[3] % 1400 > previous[3] % 1400
        ) {
          for (let k = 0; k < offsetCount - 1; k++) {
            decals.quad(previousRow + k, previousRow + k + 1, vertexRow + k + 1, vertexRow + k);
          }
        }
        previousRow = vertexRow;
      }
      strip = [];
    };
    for (let i = 0; i < pointCount; i++) {
      const x = path[i * 2];
      const y = path[i * 2 + 1];
      const z = heights ? heights[i] : 0;
      const isAtJunction = junctionTrim && workerCityState.isInTunnel(x, y);
      if (i) {
        const prevX = path[i * 2 - 2];
        const prevY = path[i * 2 - 1];
        const prevZ = heights ? heights[i - 1] : 0;
        const segmentLength = vectorLength(x - prevX, y - prevY);
        const isPrevJunction = junctionTrim && workerCityState.isInTunnel(prevX, prevY);
        let from = isPrevJunction ? Math.min(segmentLength, junctionTrim) : 0;
        const to = isAtJunction ? segmentLength - junctionTrim : segmentLength;
        if (isPrevJunction) {
          strip = [];
        }
        const pointAt = (distance: number) => [
          prevX + ((x - prevX) * distance) / segmentLength,
          prevY + ((y - prevY) * distance) / segmentLength,
          prevZ + ((z - prevZ) * distance) / segmentLength,
          travelled + distance,
        ];
        const crossings: number[][] = [];
        if (material == 5) {
          for (const [x2, y2, pad = 2.4] of crossingPoints) {
            const along = ((x2 - prevX) * (x - prevX) + (y2 - prevY) * (y - prevY)) / (segmentLength || 1);
            if (
              along > -pad &&
              along < segmentLength + pad &&
              Math.abs((x2 - prevX) * (y - prevY) - (y2 - prevY) * (x - prevX)) / (segmentLength || 1) < 1.2
            ) {
              crossings.push([along, pad]);
            }
          }
        }
        crossings.sort((a, b) => a[0] - b[0]);
        for (const [crossing, pad] of [...crossings, [null, 0]] as [crossing: number | null, pad: number][]) {
          const end = crossing === null ? to : Math.min(to, crossing - pad);
          if (end > from) {
            if (!strip.length) {
              strip.push(pointAt(from));
            }
            const steps = Math.max(1, Math.ceil((end - from) / (isDraped ? 2.2 : 60)));
            for (let k = 1; k <= steps; k++) {
              strip.push(pointAt(from + ((end - from) * k) / steps));
            }
          }
          if (crossing !== null) {
            flushStrip();
            strip = [];
            from = Math.max(from, crossing + pad);
          }
        }
        if (isAtJunction) {
          flushStrip();
          strip = [];
        }
        travelled += segmentLength;
      } else if (!isAtJunction) {
        strip.push([x, y, z, 0]);
      }
    }
    flushStrip();
  };
}

/** добавляет точки у концов полосы и прозрачность разметки: ноль на концах, полная через семь метров */
function fadeStripEnds(strip: number[][]) {
  const startDistance = strip[0][3];
  const endDistance = strip[strip.length - 1][3];
  const taper = Math.min(7, (endDistance - startDistance) * 0.45);
  const refined: number[][] = [];
  strip.forEach((point: number[], i: number) => {
    if (i) {
      const previous = strip[i - 1];
      for (const cut of [startDistance + taper, endDistance - taper]) {
        if (cut > previous[3] + 0.05 && cut < point[3] - 0.05) {
          const t = (cut - previous[3]) / (point[3] - previous[3]);
          refined.push([
            previous[0] + (point[0] - previous[0]) * t,
            previous[1] + (point[1] - previous[1]) * t,
            previous[2] + (point[2] - previous[2]) * t,
            cut,
          ]);
        }
      }
    }
    refined.push(point);
  });
  strip = refined.map((point) => [
    point[0],
    point[1],
    point[2],
    point[3],
    Math.max(0, Math.min(255, (255 * Math.min(point[3] - startDistance, endDistance - point[3])) / taper)),
  ]);
  return strip;
}
