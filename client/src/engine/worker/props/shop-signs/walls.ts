import { voLayer } from '../../facades/layer.ts';
import { vectorLength } from '../../../shared/math/vector-length.ts';
import { workerCityState } from '../../tiles/worker-city.ts';
import { buildingRings, nearestRoad } from '../../tiles/tile-geometry.ts';
import { CORNER_TURRET_MARGIN, findTurretCorner, makeNeighbourHeightProbe } from '../../geometry/buildings.ts';
import { buildingHits } from '../../tiles/ground-mask.ts';
import { pickBayWindows } from '../../geometry/facades.ts';
import type { LitWall } from '../shop-lights.ts';

/** стена дома под вывеску */
export interface SignWall extends LitWall {
  wallLength: number;
  /** занятые участки, от и до */
  occupiedSpans: number[][];
  style: number;
  height: number;
  /** null, пока не проверили */
  facesRoad: boolean | null;
  b: number;
  edgeStart: number;
  outline: number[];
  /** есть ли у стены свой фасад */
  custom: unknown;
}

/** закрыт ли участок стены соседним домом */
export type WallBlockTest = (wall: SignWall, along: number, width: number) => boolean;

/** стены домов плитки, на которые можно вешать вывески, с уже занятыми участками */
export const collectSignWalls = (tile: number) => {
  const { buildings } = workerCityState.workerCity;
  const first = buildings.firstInTile[tile];
  const walls: SignWall[] = [];
  for (let buildingIndex = first; buildingIndex < first + buildings.countInTile[tile]; buildingIndex++) {
    if (
      buildings.baseHeightQuarters[buildingIndex] > 9 ||
      buildings.heightQuarters[buildingIndex] < 18 ||
      buildings.noShops[buildingIndex]
    ) {
      continue;
    }
    const outline = buildingRings(buildingIndex)[0];
    const pointCount = outline.length;
    for (let i = 0; i < pointCount; i += 2) {
      const next = (i + 2) % pointCount;
      const edgeLength = vectorLength(outline[next] - outline[i], outline[next + 1] - outline[i + 1]);
      if (edgeLength > 2.6) {
        walls.push({
          startX: outline[i],
          startY: outline[i + 1],
          dx: (outline[next] - outline[i]) / edgeLength,
          dy: (outline[next + 1] - outline[i + 1]) / edgeLength,
          wallLength: edgeLength,
          occupiedSpans: (buildings.arch.get(buildingIndex) || [])
            .filter((arch: number[]) => arch[0] == i / 2)
            .map((arch) => [arch[1] - (arch[2] ? 1.4 : 2), arch[1] + (arch[2] ? 1.4 : 2)]),
          style: buildings.style[buildingIndex],
          height: buildings.heightQuarters[buildingIndex] / 4,
          facesRoad: null,
          b: buildingIndex,
          edgeStart: i,
          outline,
          custom: voLayer.owner(buildings, buildingIndex, outline, i),
        });
      }
    }
  }
  for (const node of workerCityState.pointsByTile.get(tile) || []) {
    if (node[0] == 4) {
      for (const wall of walls) {
        const along = (node[1] - wall.startX) * wall.dx + (node[2] - wall.startY) * wall.dy;
        if (
          along > -2 &&
          along < wall.wallLength + 2 &&
          Math.abs((node[1] - wall.startX) * wall.dy - (node[2] - wall.startY) * wall.dx) < 1.2
        ) {
          wall.occupiedSpans.push([along - 3.2, along + 3.2]);
        }
      }
    }
  }
  return walls;
};

/** проверка: закрыт ли участок стены соседним домом */
export const createBlockedProbe = (tile: number) => (wall: SignWall, along: number, width: number) =>
  [-0.5, 0, 0.5].some((offset) =>
    buildingHits.in(
      tile,
      wall.startX + wall.dx * (along + width * offset) + wall.dy * 0.42,
      wall.startY + wall.dy * (along + width * offset) - wall.dx * 0.42,
      20,
    ),
  );

/** занимает на стене места арок, эркеров и угловых башенок */
const occupyFacadeDetails = (wall: SignWall, segments: number[]) => {
  const { buildings } = workerCityState.workerCity;
  const { b: buildingIndex, edgeStart, outline, wallLength, style } = wall;
  const pointCount = outline.length;
  const height = (buildings.heightQuarters[buildingIndex] - buildings.baseHeightQuarters[buildingIndex]) / 4;
  for (const arch of buildings.arch.get(buildingIndex) || []) {
    if (arch[0] == edgeStart / 2) {
      wall.occupiedSpans.push([arch[1] - 2.1, arch[1] + 2.1]);
    }
  }
  if ((style < 2 || style == 6) && !(buildings.flags[buildingIndex] & 1)) {
    const isWallBlocked = makeNeighbourHeightProbe(buildingIndex);
    const turretEdge = findTurretCorner(buildingIndex, outline, height, segments, isWallBlocked);
    for (const [start, span] of pickBayWindows(buildingIndex, edgeStart, wallLength, height, style, outline, isWallBlocked)) {
      wall.occupiedSpans.push([start - 0.1, start + span + 0.1]);
    }
    if (edgeStart == turretEdge) {
      wall.occupiedSpans.push([wallLength - CORNER_TURRET_MARGIN - 0.2, wallLength]);
    }
    if (turretEdge >= 0 && edgeStart == (turretEdge + 2) % pointCount) {
      wall.occupiedSpans.push([0, CORNER_TURRET_MARGIN + 0.2]);
    }
  }
};

/** выходит ли стена на улицу: ответ запоминается в самой стене */
const markStreetSide = (wall: SignWall, segments: number[]) => {
  const midX = wall.startX + (wall.dx * wall.wallLength) / 2 + wall.dy * 2;
  const midY = wall.startY + (wall.dy * wall.wallLength) / 2 - wall.dx * 2;
  const nearRoad = nearestRoad(segments, midX, midY, 30);
  const fartherRoad = nearestRoad(segments, midX + wall.dy * 5, midY - wall.dx * 5, 30);
  wall.facesRoad = !!nearRoad && (nearRoad[0] < 5 || (!!fartherRoad && fartherRoad[0] < nearRoad[0]));
  if (wall.facesRoad) {
    occupyFacadeDetails(wall, segments);
  }
};

/** ближайшая к точке стена с видом на улицу и место на ней */
export const findStreetWall = (walls: SignWall[], segments: number[], x: number, y: number) => {
  let bestDistance = 22;
  let bestWall = null;
  let bestAlong = 0;
  for (const wall of walls) {
    const along = (x - wall.startX) * wall.dx + (y - wall.startY) * wall.dy;
    const clamped = Math.max(0, Math.min(wall.wallLength, along));
    const distance = vectorLength(wall.startX + wall.dx * clamped - x, wall.startY + wall.dy * clamped - y);
    if (!(distance >= bestDistance)) {
      if (wall.facesRoad === null) {
        markStreetSide(wall, segments);
      }
      if (wall.facesRoad) {
        bestDistance = distance;
        bestWall = wall;
        bestAlong = clamped;
      }
    }
  }
  return { bestWall, bestAlong };
};
