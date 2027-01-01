import { workerCityState } from '../tiles/worker-city.ts';
import { buildingRings, nearestRoad } from '../tiles/tile-geometry.ts';
import { vectorLength } from '../../shared/math/vector-length.ts';
import { hash01 } from '../../shared/city/grid.ts';
import { buildingSeed, buildingsState } from './buildings/kit.ts';
import { clipToPolygons, toClipperPath, triangulatePolygon } from './polygon-clipping.ts';
import type { Vec3 } from '../../shared/math/vec3.ts';
import type { TileMeshBuilder } from '../tiles/tile-geometry.ts';

/** высота того, что закрывает точку, 0: открыто */
export type CoverProbe = (x: number, y: number) => number;

/** закрыта ли точка перед стеной */
export type BlockTest = (x: number, y: number) => unknown;

/** участок стены в долях длины */
export type EdgeSpan = [from: number, to: number, isCovered: boolean];

/** сосед, который может закрыть стену */
type Blocker = [box: number[], rings: number[][], height: number];

let buildingBoundsIndex: { get: (key: number) => Uint32Array | undefined } | undefined;

const ROOF_PROBE_CELL = 40;

/** функция высоты соседних домов в точке возле дома */
export function makeNeighbourHeightProbe(buildingIndex: number): CoverProbe {
  const buildings = workerCityState.workerCity.buildings;
  const forEachCell = (box: number[], visit: (key: number) => void) => {
    for (let gx = Math.floor(box[0] / ROOF_PROBE_CELL); gx <= Math.floor(box[2] / ROOF_PROBE_CELL); gx++) {
      for (let gy = Math.floor(box[1] / ROOF_PROBE_CELL); gy <= Math.floor(box[3] / ROOF_PROBE_CELL); gy++) {
        visit(gx * 4099 + gy);
      }
    }
  };
  const paddedBounds = (index: number, pad: number) => {
    let minX = 1000000000;
    let minY = 1000000000;
    let maxX = -1000000000;
    let maxY = -1000000000;
    const ringIndex = buildings.firstRing[index];
    for (let i = buildings.ring[ringIndex]; i < buildings.ring[ringIndex + 1]; i++) {
      minX = Math.min(minX, buildings.pointX[i]);
      maxX = Math.max(maxX, buildings.pointX[i]);
      minY = Math.min(minY, buildings.pointY[i]);
      maxY = Math.max(maxY, buildings.pointY[i]);
    }
    return [minX - pad, minY - pad, maxX + pad, maxY + pad];
  };
  if (!buildingBoundsIndex) {
    const slots = new Map<number, number>();
    const forEachEntry = (visit: (key: number, index: number) => void) => {
      for (let i = 0; i < buildings.count; i++) {
        if (buildings.baseHeightQuarters[i] < 9 && buildings.heightQuarters[i] >= 24 && !(buildings.flags[i] & 2)) {
          forEachCell(paddedBounds(i, 0), (key) => visit(key, i));
        }
      }
    };
    let total = 0;
    forEachEntry((key) => {
      slots.set(key, (slots.get(key) || 0) + 1);
      total++;
    });
    const entries = new Uint32Array(total);
    total = 0;
    for (const [key, count] of slots) {
      slots.set(key, total);
      total += count;
    }
    const filled = new Uint32Array(total);
    forEachEntry((key, index: number) => {
      const offset = slots.get(key)!;
      entries[offset + filled[offset]++] = index;
    });
    buildingBoundsIndex = {
      get: (key: number) => {
        const offset = slots.get(key);
        if (offset !== undefined) {
          return entries.subarray(offset, offset + filled[offset]);
        }
      },
    };
  }
  const ownBox = paddedBounds(buildingIndex, 3);
  const nearby = new Set<number>();
  const blockers: Blocker[] = [];
  forEachCell(ownBox, (key) => {
    for (const other of buildingBoundsIndex!.get(key) || []) {
      nearby.add(other);
    }
  });
  for (const other of nearby) {
    if (other == buildingIndex) {
      continue;
    }
    const box = paddedBounds(other, 0);
    if (box[0] < ownBox[2] && box[2] > ownBox[0] && box[1] < ownBox[3] && box[3] > ownBox[1]) {
      blockers.push([box, buildingRings(other), buildings.heightQuarters[other] / 4]);
    }
  }
  return (x: number, y: number) => {
    let highest = 0;
    for (const [box, rings, height] of blockers) {
      if (height <= highest || x < box[0] || x > box[2] || y < box[1] || y > box[3]) {
        continue;
      }
      let inside = false;
      for (const ring of rings) {
        for (let i = 0, j = ring.length - 2; i < ring.length; j = i, i += 2) {
          if (ring[i + 1] > y != ring[j + 1] > y && x < ((ring[j] - ring[i]) * (y - ring[i + 1])) / (ring[j + 1] - ring[i + 1]) + ring[i]) {
            inside = !inside;
          }
        }
      }
      if (inside) {
        highest = height;
      }
    }
    return highest;
  };
}

export const isEdgeBlocked = (isCovered: BlockTest, ring: number[], edgeStart: number) => {
  const j = (edgeStart + 2) % ring.length;
  const dx = ring[j] - ring[edgeStart];
  const dy = ring[j + 1] - ring[edgeStart + 1];
  const edgeLength = vectorLength(dx, dy) || 1;
  let hits = 0;
  for (const t of [0.2, 0.5, 0.8]) {
    if (isCovered(ring[edgeStart] + dx * t + (dy / edgeLength) * 0.5, ring[edgeStart + 1] + dy * t - (dx / edgeLength) * 0.5)) {
      hits++;
    }
  }
  return hits > 1;
};

/** делит стену на участки по значению прикрытия снаружи */
export const splitEdgeByCover = (coverProbe: CoverProbe, ring: number[], edgeStart: number): EdgeSpan[] => {
  const j = (edgeStart + 2) % ring.length;
  const dx = ring[j] - ring[edgeStart];
  const dy = ring[j + 1] - ring[edgeStart + 1];
  const edgeLength = vectorLength(dx, dy) || 1;
  const isCoveredAt = (t: number) =>
    coverProbe(ring[edgeStart] + dx * t + (dy / edgeLength) * 0.5, ring[edgeStart + 1] + dy * t - (dx / edgeLength) * 0.5) > 0;
  const samples = [0.03, 0.27, 0.5, 0.73, 0.97].map(isCoveredAt);
  if (samples.every((sample) => sample == samples[0])) {
    return [[0, 1, samples[0]]];
  }
  const steps = Math.min(60, Math.ceil(edgeLength));
  const spans: EdgeSpan[] = [];
  for (let i = 0; i < steps; i++) {
    const covered = isCoveredAt((i + 0.5) / steps);
    if (!spans.length || spans[spans.length - 1][2] != covered) {
      spans.push([i / steps, (i + 1) / steps, covered]);
    } else {
      spans[spans.length - 1][1] = (i + 1) / steps;
    }
  }
  for (let i = 0; i < spans.length && spans.length > 1; i++) {
    if ((spans[i][1] - spans[i][0]) * edgeLength < 2.5) {
      if (i) {
        spans[i - 1][1] = spans[i][1];
      } else {
        spans[1][0] = 0;
      }
      spans.splice(i--, 1);
    }
  }
  for (let i = 1; i < spans.length; i++) {
    if (spans[i][2] == spans[i - 1][2]) {
      spans[i - 1][1] = spans[i][1];
      spans.splice(i--, 1);
    } else {
      let low = spans[i][0] - 1.5 / steps;
      let high = spans[i][0] + 1.5 / steps;
      const lowCover = isCoveredAt(low);
      if (lowCover != isCoveredAt(high)) {
        for (let k = 0; k < 6; k++) {
          const mid = (low + high) / 2;
          if (isCoveredAt(mid) == lowCover) {
            low = mid;
          } else {
            high = mid;
          }
        }
      }
      spans[i][0] = spans[i - 1][1] = (low + high) / 2;
    }
  }
  return spans;
};

/** материал первого этажа по близости улицы перед стеной */
export const streetFrontKind = (ring: number[], edgeStart: number, roadSegments: number[]) => {
  const j = (edgeStart + 2) % ring.length;
  const midX = (ring[edgeStart] + ring[j]) / 2;
  const midY = (ring[edgeStart + 1] + ring[j + 1]) / 2;
  const edgeLength = vectorLength(ring[j] - ring[edgeStart], ring[j + 1] - ring[edgeStart + 1]) || 1;
  const normalX = (ring[j + 1] - ring[edgeStart + 1]) / edgeLength;
  const normalY = -(ring[j] - ring[edgeStart]) / edgeLength;
  const nearRoad = nearestRoad(roadSegments, midX + normalX * 2, midY + normalY * 2, 26);
  if (!nearRoad) {
    return 0;
  }
  const fartherRoad = nearestRoad(roadSegments, midX + normalX * 8, midY + normalY * 8, 26);
  return (fartherRoad && fartherRoad[0] < nearRoad[0]) || nearRoad[0] < 4 ? (nearRoad[1] < 3 ? 12 : 4) : 0;
};

const SHOPPING_STREETS =
  /Рубинштейна|Белинского|Жуковского|Некрасова|Конюшенн|Казанская|Марата|Маяковского|Восстания|Гороховая|Садовая|Итальянская|Ломоносова|Пестеля|Моховая|Литейн|Владимирск|Большая Морская|Большой проспект|Каменноостровск/;

let shoppingStreetCache: Uint8Array | null = null;

export const shopfrontKind = (buildingIndex: number, buildingStyle: number, frontKind: number) => {
  if (frontKind != 4 || buildingStyle > 1 || workerCityState.workerCity.buildings.noShops[buildingIndex]) {
    return frontKind;
  }
  if (!shoppingStreetCache) {
    shoppingStreetCache = new Uint8Array(workerCityState.workerCity.names.length + 1);
  }
  const streetNameId = workerCityState.workerCity.buildings.street[buildingIndex];
  return (shoppingStreetCache[streetNameId] ||
    (shoppingStreetCache[streetNameId] = SHOPPING_STREETS.test(workerCityState.workerCity.names[streetNameId - 1] || '') ? 2 : 1)) > 1 ||
    hash01(buildingSeed(buildingIndex), 71) < 0.33
    ? 12
    : 4;
};

export const CORNER_TURRET_RADIUS = 2.5;

export const CORNER_TURRET_MARGIN = 3.3;

/** ищет парадный угол двух уличных стен для башенки */
export function findTurretCorner(buildingIndex: number, ring: number[], height: number, roadSegments: number[], isCovered: BlockTest) {
  const buildings = workerCityState.workerCity.buildings;
  const pointCount = ring.length;
  if (
    buildings.style[buildingIndex] > 1 ||
    buildings.wallColorIndex[buildingIndex] ||
    height < 13 ||
    height > 27 ||
    buildings.flags[buildingIndex] & 1 ||
    (buildings.style[buildingIndex] && hash01(buildingSeed(buildingIndex), 41) > 0.5)
  ) {
    return -1;
  }
  for (let i = 0; i < pointCount; i += 2) {
    if (hash01(buildingSeed(buildingIndex), i + 61) > 0.55) {
      continue;
    }
    const j = (i + 2) % pointCount;
    const k = (i + 4) % pointCount;
    const ax = ring[j] - ring[i];
    const ay = ring[j + 1] - ring[i + 1];
    const bx = ring[k] - ring[j];
    const by = ring[k + 1] - ring[j + 1];
    const lengthA = vectorLength(ax, ay);
    const lengthB = vectorLength(bx, by);
    if (lengthA < 9 || lengthB < 9 || ax * by - ay * bx < 0.2 * lengthA * lengthB) {
      continue;
    }
    const turnCos = (ax * bx + ay * by) / lengthA / lengthB;
    if (
      turnCos > 0.5 ||
      turnCos < -0.35 ||
      !streetFrontKind(ring, i, roadSegments) ||
      !streetFrontKind(ring, j, roadSegments) ||
      isEdgeBlocked(isCovered, ring, i) ||
      isEdgeBlocked(isCovered, ring, j) ||
      (buildings.arch.get(buildingIndex) || []).some(
        (arch: number[]) => (arch[0] == i / 2 && arch[1] > lengthA - 6) || (arch[0] == j / 2 && arch[1] < 6),
      )
    ) {
      continue;
    }
    let isFree = true;
    const center = cornerTurretCenter(ring, i);
    for (let side = 0; side < 8 && isFree; side++) {
      if (isCovered(center[0] + Math.cos(side * 0.785) * 3.2, center[1] + Math.sin(side * 0.785) * 3.2)) {
        isFree = false;
      }
    }
    if (isFree) {
      return i;
    }
  }
  return -1;
}

export const cornerTurretCenter = (ring: number[], edgeStart: number) => {
  const pointCount = ring.length;
  const j = (edgeStart + 2) % pointCount;
  const k = (edgeStart + 4) % pointCount;
  const lengthA = vectorLength(ring[j] - ring[edgeStart], ring[j + 1] - ring[edgeStart + 1]);
  const lengthB = vectorLength(ring[k] - ring[j], ring[k + 1] - ring[j + 1]);
  const bisectX = (ring[j + 1] - ring[edgeStart + 1]) / lengthA + (ring[k + 1] - ring[j + 1]) / lengthB;
  const bisectY = -(ring[j] - ring[edgeStart]) / lengthA - (ring[k] - ring[j]) / lengthB;
  const bisectLength = vectorLength(bisectX, bisectY);
  return [ring[j] - (bisectX / bisectLength) * 1.1, ring[j + 1] - (bisectY / bisectLength) * 1.1];
};

export const appendRoofCaps = (mesh: TileMeshBuilder, originX: number, originY: number) => {
  const firstIndex = mesh.indices.length;
  for (const [rings, roofY, color, material] of buildingsState.roofCapture!) {
    for (const polygon of clipToPolygons(
      1,
      rings.map((ring: number[]) => toClipperPath(ring, originX, originY)),
      [],
    )) {
      triangulatePolygon(mesh, polygon, (x: number, y: number) => mesh.addVertex(x, roofY, -y, material + 64, 0, 1, 0, ...(color as Vec3), x % 1000, y % 1000, 240));
    }
  }
  return [firstIndex, mesh.indices.length];
};
