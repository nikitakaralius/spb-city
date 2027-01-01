import { vectorLength } from '../math/vector-length.ts';
import type { City } from './decode.ts';
import type { Road } from './decode/roads-and-water.ts';
import type { Flag } from '../math/scalar.ts';

export type BridgeCeiling = NonNullable<ReturnType<typeof buildBridgeCeiling>>;

type RoadStartTest = (road: Road, x: number, y: number) => boolean;

const extraBridgeDecks = [
  [190.6, 81.2, 209.7, 79.9, 13.9, 0, 0.8, 0],
  [192.4, 105.6, 211.9, 104.4, 15.9, 0, 0.8, 0],
  [193.6, 120.9, 213.1, 119.8, 15.9, 0, 0.8, 0],
  [195.3, 139.3, 214, 138.8, 2.4, 0, 0.8, 0],
  ...[0, 1, 2, 3].map((i) => {
    const along = 9 + 15.3 * i;
    const x = -416 + 0.906 * along;
    const y = -829.3 + 0.422 * along;
    return [x - 0.3, y + 0.6, x + 7.5, y - 15.1, 16.3, 0, 0.6, 0];
  }),
  [583.3, -434, 594.4, -436.3, 19.4, 0, 0, 0],
  [579.9, -450.5, 590.9, -453.2, 15.4, 0, 0, 0],
  [576.7, -465, 587.8, -467.8, 15.4, 0, 0, 0],
];

export const isOnExtraDeck = (x: number, y: number, margin: number) =>
  extraBridgeDecks.some(([startX, startY, endX, endY, width]) => {
    if (Math.abs(x - startX) > 40 || Math.abs(y - startY) > 40) {
      return false;
    }
    const deckLength = vectorLength(endX - startX, endY - startY);
    const along = ((x - startX) * (endX - startX) + (y - startY) * (endY - startY)) / deckLength;
    const across = ((x - startX) * (endY - startY) - (y - startY) * (endX - startX)) / deckLength;
    return along > -2 && along < deckLength + 2 && Math.abs(across) < width / 2 + margin;
  });

const roadBulges: [startX: number, startY: number, bulges: number[][]][] = [
  [
    -672.5,
    -172.3,
    [
      [0, 70, 119, 3.6],
      [1, 42, 85, 2.2],
    ],
  ],
  [-416.8, -213.3, [[0, 163, 205, 1.6]]],
];

/** вставляет в дороги точки боковых отгибов */
function applyRoadBulges(city: City) {
  for (const [startX, startY, bulges] of roadBulges) {
    for (const road of city.roads) {
      if (
        Math.abs(road.points[0] - startX) < 0.6 &&
        Math.abs(road.points[1] - startY) < 0.6 &&
        road.w == 7.5 &&
        !road.z &&
        road.roadClass == 3
      ) {
        const points = road.points;
        const bentPoints: number[] = [];
        for (let i = 0; i < points.length; i += 2) {
          bentPoints.push(points[i], points[i + 1]);
          if (i + 3 < points.length) {
            for (const [segmentIndex, fromDistance, toDistance, offset] of bulges) {
              if (segmentIndex * 2 == i) {
                const dx = points[i + 2] - points[i];
                const dy = points[i + 3] - points[i + 1];
                const segmentLength = vectorLength(dx, dy);
                const ux = dx / segmentLength;
                const uy = dy / segmentLength;
                for (const [along, shift] of [
                  [fromDistance - 20, 0],
                  [fromDistance, offset],
                  [toDistance, offset],
                  [toDistance + 20, 0],
                ]) {
                  bentPoints.push(points[i] + ux * along + uy * shift, points[i + 1] + uy * along - ux * shift);
                }
              }
            }
          }
        }
        road.points = new Float32Array(bentPoints);
      }
    }
  }
}

const CLEARANCE_SLOPE = 0.12;

const ceilingNearSegment = (halfWidth: number, startX: number, startY: number, dx: number, dy: number, startZ: number, endZ: number, x: number, y: number, z: number) => {
  const segmentLength = vectorLength(dx, dy) || 0.01;
  const along = ((x - startX) * dx + (y - startY) * dy) / segmentLength;
  const across = Math.abs((x - startX) * dy - (y - startY) * dx) / segmentLength;
  const beyondEnds = Math.max(0, -along, along - segmentLength);
  const deckZ = startZ + (endZ - startZ) * Math.max(0, Math.min(1, along / segmentLength));
  return deckZ + CLEARANCE_SLOPE * vectorLength(beyondEnds, Math.max(0, across - halfWidth)) + 3 * Math.max(0, z - deckZ - 0.7);
};

const isLowBridgeRoad = (road: Road) =>
  road.isBridge && road.isOverWater && !road.own && ((road.roadClass < 5 && road.roadClass > 0) || road.wide) && !(road.peakHeight! > 2.7);

const CEILING_CELL = 20;

const cellKey = (cellX: number, cellY: number) => cellX * 8192 + cellY;

/** строит функцию ограничения высоты возле низких мостов */
export function buildBridgeCeiling(roads: Road[]) {
  let grid = null as Map<number, number[][]> | null;
  const addRoad = (road: Road, onlyExisting?: number) => {
    const points = road.points;
    const reach = road.w / 2 + 7;
    for (let i = 0; i < points.length - 2; i += 2) {
      const minCellX = Math.floor((Math.min(points[i], points[i + 2]) - reach) / CEILING_CELL);
      const maxCellX = Math.floor((Math.max(points[i], points[i + 2]) + reach) / CEILING_CELL);
      const minCellY = Math.floor((Math.min(points[i + 1], points[i + 3]) - reach) / CEILING_CELL);
      const maxCellY = Math.floor((Math.max(points[i + 1], points[i + 3]) + reach) / CEILING_CELL);
      let segment: number[] | null = null;
      for (let cellX = minCellX; cellX <= maxCellX; cellX++) {
        for (let cellY = minCellY; cellY <= maxCellY; cellY++) {
          const key = cellKey(cellX, cellY);
          let cell = grid!.get(key);
          if (!cell) {
            if (onlyExisting) {
              continue;
            }
            grid!.set(key, (cell = []));
          }
          cell.push(
            segment ||
              (segment = [
                road.w / 2,
                points[i],
                points[i + 1],
                points[i + 2] - points[i],
                points[i + 3] - points[i + 1],
                road.z ? road.z[i / 2] : 0,
                road.z ? road.z[i / 2 + 1] : 0,
              ]),
          );
        }
      }
    }
  };
  for (const road of roads) {
    if (isLowBridgeRoad(road)) {
      if (!grid) {
        grid = new Map();
      }
      addRoad(road);
    }
  }
  if (!grid) {
    return null;
  }
  for (const road of roads) {
    if (!road.isBridge && road.roadClass > 0 && road.roadClass < 5 && !road.own) {
      const points = road.points;
      let touches: Flag = 0;
      for (let i = 0; i < points.length && !touches; i += 2) {
        touches = grid.has(cellKey(Math.floor(points[i] / CEILING_CELL), Math.floor(points[i + 1] / CEILING_CELL)));
      }
      if (touches) {
        addRoad(road, 1);
      }
    }
  }
  return (x: number, y: number, z: number) => {
    const cell = grid.get(cellKey(Math.floor(x / CEILING_CELL), Math.floor(y / CEILING_CELL)));
    let limited = z;
    if (cell) {
      for (let i = 0; i < cell.length; i++) {
        const segment: number[] | null = cell[i];
        const ceiling = ceilingNearSegment(segment[0], segment[1], segment[2], segment[3], segment[4], segment[5], segment[6], x, y, z);
        if (ceiling < limited) {
          limited = ceiling;
        }
      }
    }
    return limited;
  };
}

const roadHeightOverrides: [startX: number, startY: number, heights: number[], endY?: number][] = [
  [1892, 1487.3, [5.6, 5.4, 5.1, 4.9, 4.7, 4.5, 4.4, 4.3, 4.2, 4.2]],
  [1906.8, 1604.8, [4.2, 4.2], 1616.8],
  [1906.8, 1616.8, [4.2, 4]],
  [1896.8, 1631, [4, 4.2]],
  [1909.75, 1641.75, [4, 3.9]],
  [1910.25, 1645, [3.9], 1663.25],
  [1910.25, 1645, [3.9, 3.55, 3.2, 2.85, 2.45, 2.05, 1.6, 1.15, 0.85, 0.8], 1869.5],
  [1895.3, 1619.3, [4.2, 4.2]],
  [1892.8, 1607.3, [4.2, 4.2, 4.3, 4.4, 4.5, 4.6, 4.7, 4.9, 5.2]],
  [1811, 1650.3, [0, 3.3, 3.6, 3.8, 3.9]],
  [1888.5, 1620.8, [3.9, 4.1, 4.2]],
  [1906.8, 1604.8, [4.2, 4.1, 3.9], 1614.8],
  [1915.5, 1614.8, [3.9, 3.6, 3.4, 3.2, 0, 0]],
  [1884.8, 1618.8, [0, 0, 0, 0]],
  [1916.5, 1609.5, [0, 0, 0]],
];

const roadCurbOverrides: [startX: number, startY: number, pointCount: number, curbs: number[][]][] = [
  [1910.25, 1645, 0, [[-1, 1.55, 11]]],
  [
    1910.25,
    1645,
    7,
    [
      [-1, 0.65, 6],
      [1, 1.6, 6],
    ],
  ],
  [1970, 1872.75, 0, [[-1, 8, 16]]],
  [1902, 1666.75, 5, [[-1, 0.55, 4]]],
  [1888.25, 1657.75, 4, [[-1, 0, 2.35]]],
  [
    1888.25,
    1657.75,
    11,
    [
      [-1, 0, 7],
      [1, 0, 7],
    ],
  ],
];

function applyCurbOverrides(road: Road, startsAt: RoadStartTest) {
  for (let i = 0; i < roadCurbOverrides.length; i++) {
    const override = roadCurbOverrides[i];
    const expectedCount = override[2];
    const pointCount = road.points.length / 2;
    if (startsAt(road, override[0], override[1]) && (expectedCount ? pointCount == expectedCount : pointCount > 10)) {
      road.bord = override[3];
    }
  }
}

/** назначает дороге высоты из таблицы */
function applyHeightOverrides(road: Road, startsAt: RoadStartTest) {
  for (let i = 0; i < roadHeightOverrides.length; i++) {
    const override = roadHeightOverrides[i];
    const heights: number[] = override[2];
    const endY = override[3];
    if (startsAt(road, override[0], override[1]) && (!endY || Math.abs(road.points[road.points.length - 1] - endY) < 0.6)) {
      if (heights.length == 6 && road.points.length == 10) {
        const points: number[] = [...road.points];
        points.splice(8, 0, 2009.6, 1600.2);
        road.points = new Float32Array(points);
      }
      const z = road.z || new Float32Array(road.points.length / 2);
      heights.forEach((height, index: number) => {
        if (index < z.length) {
          z[index] = height;
        }
      });
      road.z = z;
      if (road.isBridge && road.roadClass < 6) {
        road.dry = 1;
      }
    }
  }
}

/** ручные высоты, бордюры и новые участки дорог */
function applyManualRoadFixes(city: City) {
  const startsAt = (road: Road, x: number, y: number) => Math.abs(road.points[0] - x) < 0.6 && Math.abs(road.points[1] - y) < 0.6;
  for (let i = 0; i < city.roads.length; i++) {
    const road = city.roads[i];
    if (road.roadClass == 1 || road.roadClass == 6) {
      applyHeightOverrides(road, startsAt);
    }
  }
  const rampPoints = [
    1900, 1615, 4.2, 1901.6, 1629, 4, 1903.4, 1643, 4, 1904.8, 1649, 3.85, 1906.1, 1656.75, 3.4, 1907.5, 1666.75, 3, 1908.6, 1674.5, 2.6,
    1909.6, 1682.25, 2.2, 1911.5, 1689.75, 1.8, 1913.7, 1697.25, 1.4, 1916, 1705, 1, 1920, 1716.75, 0.8, 1924.2, 1728.5, 0.8, 1928.4,
    1740.25, 0.6,
  ];
  if (city.roads.some((road) => startsAt(road, 1896.8, 1631))) {
    for (const [fromIndex, toIndex, isBridge] of [
      [0, 1, false],
      [1, 2, true],
      [2, 13, false],
    ] as [from: number, to: number, isBridge: boolean][]) {
      const points = [];
      const heights: number[] = [];
      for (let i = fromIndex; i <= toIndex; i++) {
        points.push(rampPoints[i * 3], rampPoints[i * 3 + 1]);
        heights.push(rampPoints[i * 3 + 2] - 0.03);
      }
      city.roads.push({
        roadClass: 5,
        trackLift: 0.05,
        isBridge,
        isOneWay: false,
        isOverWater: false,
        w: 5,
        laneCount: 0,
        nameIndex: 0,
        points: new Float32Array(points),
        z: new Float32Array(heights),
        index: city.roads.length,
      });
    }
  }
  for (let i = 0; i < city.roads.length; i++) {
    const road = city.roads[i];
    if (road.roadClass == 1 || road.roadClass == 4) {
      applyCurbOverrides(road, startsAt);
    }
  }
  const narrowBridge = city.roads.find((road) => road.w == 5.5 && road.isBridge && startsAt(road, -5534, 2688));
  const mainBridge = city.roads.find(
    (road) => road.roadClass == 0 && road.isBridge && startsAt(road, -5534, 2688) && road.points[3] < 2688,
  );
  if (narrowBridge && mainBridge && narrowBridge.z && mainBridge.z && mainBridge.z[0] - narrowBridge.z[0] > 3) {
    const last = narrowBridge.z.length - 1;
    const jointIndex = 11;
    const jointZ = mainBridge.z[jointIndex];
    const endZ = narrowBridge.z[last];
    for (let i = 0; i <= last; i++) {
      narrowBridge.z[i] = i <= jointIndex ? mainBridge.z[i] : jointZ + ((endZ - jointZ) * (i - jointIndex)) / (last - jointIndex);
    }
  }
}

/** все правки дорог, высот мостов и кромок воды */
export function fixRoadsAndWater(city: City) {
  applyRoadBulges(city);
  applyManualRoadFixes(city);
  for (const road of city.roads) {
    if (road.w == 9 && vectorLength(road.points[0] - 464.3, road.points[1] + 811.5) < 0.6) {
      road.w = 7.2;
      road.maxSidewalkOffset = 0.8;
    }
  }
  for (const road of city.roads) {
    if (road.z && road.isBridge && Math.abs(road.points[0] - 581) < 16 && Math.abs(road.points[1] + 455) < 40) {
      for (let i = 0; i < road.z.length; i++) {
        if (Math.abs(road.points[i * 2] - 581) < 16 && Math.abs(road.points[i * 2 + 1] + 455) < 31.5) {
          road.z[i] = 0;
        }
      }
    }
  }
  const baseIndex = city.roads.length;
  extraBridgeDecks.forEach(([startX, startY, endX, endY, width, ...heights], i) =>
    city.roads.push({
      roadClass: 6,
      isBridge: true,
      isOneWay: false,
      isOverWater: true,
      w: width,
      laneCount: 0,
      nameIndex: 0,
      points: new Float32Array([startX, startY, (startX + endX) / 2, (startY + endY) / 2, endX, endY]),
      z: new Float32Array(heights),
      index: baseIndex + i,
      wide: 1,
    }),
  );
  const jointHeights = new Map<number, number>();
  const raisedEndKeys = (road: Road) =>
    [0, road.z!.length - 1]
      .filter((end) => road.z![end] > 1)
      .map((end) => Math.round(road.points[end * 2] * 4) * 200000 + Math.round(road.points[end * 2 + 1] * 4));
  const bridges = city.roads.filter((road) => road.z && road.isBridge && road.roadClass != 6);
  for (const road of city.roads) {
    if (road.z && road.isBridge) {
      let peak = 0;
      for (const z of road.z) {
        if (z > peak) {
          peak = z;
        }
      }
      road.peakHeight = peak;
    }
  }
  for (let pass = 0; pass < 4; pass++) {
    for (const road of bridges) {
      for (const key of raisedEndKeys(road)) {
        const highest = Math.max(road.peakHeight!, jointHeights.get(key) || 0);
        jointHeights.set(key, highest);
        road.peakHeight = highest;
      }
    }
  }
  {
    const ceiling = buildBridgeCeiling(city.roads);
    const updates: [Road, Float32Array][] = [];
    for (const road of city.roads) {
      if (road.z && isLowBridgeRoad(road)) {
        updates.push([road, road.z.map((z: number, i: number) => ceiling!(road.points[i * 2], road.points[i * 2 + 1], z))]);
      }
    }
    for (const [road, heights] of updates) {
      road.z = heights;
    }
  }
  for (const tileWater of city.waterByTile.values()) {
    for (const polygon of tileWater) {
      const points = polygon.outline;
      const count = points.length / 2;
      for (let i = 0; i < count; i++) {
        if (!polygon.bankKinds[i]) {
          continue;
        }
        const j = (i + 1) % count;
        const x = (points[i * 2] + points[j * 2]) / 2;
        const y = (points[i * 2 + 1] + points[j * 2 + 1]) / 2;
        if (isOnExtraDeck(x, y, 0.3)) {
          polygon.bankKinds[i] = 4;
        }
      }
    }
  }
}
