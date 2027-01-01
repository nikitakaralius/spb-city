import { vectorLength } from '../../../shared/math/vector-length.ts';
import { triangulate } from '../triangulation.ts';
import { addUpwardTriangle, clipToPolygons, clipperScale, offsetPaths, toClipperPath, triangulatePolygon } from '../polygon-clipping.ts';
import { workerCityState } from '../../tiles/worker-city.ts';
import { buildingRings } from '../../tiles/tile-geometry.ts';
import { hash01 } from '../../../shared/city/grid.ts';
import { addRoofBand, buildingSeed, buildingsState } from './kit.ts';
import { pickAt } from '../../../shared/people/crowd.ts';
import { roofColors } from '../wall-colors.ts';
import { addPitchedRoof } from './add-pitched-roof.ts';
import ClipperLib from 'clipper-lib';
import { VARIANT_PALETTES, addBox, addSoffit, isPointInRings, pickStyleVariant, ringMetrics } from '../facades.ts';
import type { Path } from 'clipper-lib';
import type { Flag } from '../../../shared/math/scalar.ts';
import type { Vec3 } from '../../../shared/math/vec3.ts';
import type { QuadCorners, TileMeshBuilder } from '../../tiles/tile-geometry.ts';

/** двускатная, сводчатая или односкатная крыша вдоль длинной стороны */
function addRidgeRoof(mesh: TileMeshBuilder, ring: number[], baseY: number, roofShape: number, roofHeight: number, color: number[], material: number) {
  let longest = 0;
  let axisX = 1;
  let axisY = 0;
  for (let i = 0; i < ring.length; i += 2) {
    const j = (i + 2) % ring.length;
    const edgeLength = vectorLength(ring[j] - ring[i], ring[j + 1] - ring[i + 1]);
    if (edgeLength > longest) {
      longest = edgeLength;
      axisX = (ring[j] - ring[i]) / edgeLength;
      axisY = (ring[j + 1] - ring[i + 1]) / edgeLength;
    }
  }
  let minCross = 1000000000;
  let maxCross = -1000000000;
  const crossOffset = (px: number, py: number) => px * -axisY + py * axisX;
  for (let i = 0; i < ring.length; i += 2) {
    const offset = crossOffset(ring[i], ring[i + 1]);
    minCross = Math.min(minCross, offset);
    maxCross = Math.max(maxCross, offset);
  }
  const crossMid = (minCross + maxCross) / 2;
  const crossHalf = (maxCross - minCross) / 2 || 1;
  const roofRise = (offset: number) => {
    const t = (offset - crossMid) / crossHalf;
    return roofShape == 8
      ? roofHeight * (t * 0.5 + 0.5)
      : roofShape == 7
        ? roofHeight * Math.sqrt(Math.max(0, 1 - t * t))
        : roofHeight * (1 - Math.abs(t));
  };
  const profileStops = roofShape == 7 ? [-1, -0.92, -0.72, -0.4, 0, 0.4, 0.72, 0.92, 1] : roofShape == 8 ? [-1, 1] : [-1, 0, 1];
  const clipHalfPlane = (polygon: number[], limit: number, side: number) => {
    const clipped: number[] = [];
    for (let i = 0; i < polygon.length; i += 2) {
      const j = (i + 2) % polygon.length;
      const distA = (crossOffset(polygon[i], polygon[i + 1]) - limit) * side;
      const distB = (crossOffset(polygon[j], polygon[j + 1]) - limit) * side;
      if (distA >= 0) {
        clipped.push(polygon[i], polygon[i + 1]);
      }
      if (distA * distB < 0) {
        const t = distA / (distA - distB);
        clipped.push(polygon[i] + (polygon[j] - polygon[i]) * t, polygon[i + 1] + (polygon[j + 1] - polygon[i + 1]) * t);
      }
    }
    return clipped;
  };
  for (let i = 0; i < profileStops.length - 1; i++) {
    const strip = clipHalfPlane(
      clipHalfPlane(ring, crossMid + crossHalf * profileStops[i], 1),
      crossMid + crossHalf * profileStops[i + 1],
      -1,
    );
    if (strip.length < 6) {
      continue;
    }
    const fromCross = crossMid + crossHalf * profileStops[i];
    const toCross = crossMid + crossHalf * profileStops[i + 1];
    const slope = (roofRise(toCross - 0.001) - roofRise(fromCross + 0.001)) / (toCross - fromCross);
    const slopeLength = vectorLength(1, slope);
    const normalX = (axisY * slope) / slopeLength;
    const normalY = 1 / slopeLength;
    const normalZ = (axisX * slope) / slopeLength;
    const stripVertices: number[] = [];
    for (let i = 0; i < strip.length; i += 2) {
      stripVertices.push(
        mesh.addVertex(
          strip[i],
          baseY + roofRise(Math.min(toCross, Math.max(fromCross, crossOffset(strip[i], strip[i + 1])))),
          -strip[i + 1],
          material,
          normalX,
          normalY,
          normalZ,
          ...(color as Vec3),
          (strip[i] * axisX + strip[i + 1] * axisY) % 1000,
          crossOffset(strip[i], strip[i + 1]) % 1000,
        ),
      );
    }
    const triangles = triangulate(strip);
    for (let i = 0; i < triangles.length; i += 3) {
      addUpwardTriangle(mesh, stripVertices[triangles[i]], stripVertices[triangles[i + 1]], stripVertices[triangles[i + 2]]);
    }
    for (let i = 0; i < strip.length; i += 2) {
      const j = (i + 2) % strip.length;
      const riseA = roofRise(crossOffset(strip[i], strip[i + 1]));
      const riseB = roofRise(crossOffset(strip[j], strip[j + 1]));
      if (riseA < 0.05 && riseB < 0.05) {
        continue;
      }
      const dx = strip[j] - strip[i];
      const dy = strip[j + 1] - strip[i + 1];
      const sideLength = vectorLength(dx, dy);
      if (
        sideLength < 0.05 ||
        (Math.abs(crossOffset(strip[i], strip[i + 1]) - crossOffset(strip[j], strip[j + 1])) < 0.02 &&
          Math.abs(Math.abs((crossOffset(strip[i], strip[i + 1]) - crossMid) / crossHalf) - 1) > 0.01)
      ) {
        continue;
      }
      const wallNormal = [dy / sideLength, 0, dx / sideLength];
      const wallColor = [210, 204, 190];
      const corners = [
        [strip[i], baseY, strip[i + 1]],
        [strip[j], baseY, strip[j + 1]],
        [strip[j], baseY + riseB, strip[j + 1]],
        [strip[i], baseY + riseA, strip[i + 1]],
      ].map((corner) => mesh.addVertex(corner[0], corner[1], -corner[2], 9, ...(wallNormal as Vec3), ...(wallColor as Vec3)));
      mesh.quad(...(corners as QuadCorners));
    }
  }
}

const onionDomeProfile = [
  [1, 0],
  [1.12, 0.08],
  [1.2, 0.18],
  [1.2, 0.28],
  [1.08, 0.4],
  [0.85, 0.52],
  [0.55, 0.64],
  [0.3, 0.76],
  [0.13, 0.88],
  [0.02, 1],
];

/** купол луковичный, круглый или шатёр поверх контура */
export function addDome(mesh: TileMeshBuilder, ring: number[], baseY: number, roofShape: number, roofHeight: number, color: number[], material: number, alpha = 255) {
  let centerX = 0;
  let centerY = 0;
  const cornerCount = ring.length / 2;
  for (let i = 0; i < cornerCount; i++) {
    centerX += ring[i * 2] / cornerCount;
    centerY += ring[i * 2 + 1] / cornerCount;
  }
  const profile =
    roofShape == 3
      ? onionDomeProfile
      : roofShape == 2
        ? [0, 1, 2, 3, 4, 5, 6, 7, 8].map((step) => [Math.cos((step * Math.PI) / 16) || 0.001, Math.sin((step * Math.PI) / 16)])
        : [
            [1, 0],
            [0.01, 1],
          ];
  let prevRow: number[] | undefined;
  profile.forEach(([radiusScale, heightScale], level) => {
    const below = profile[Math.max(0, level - 1)];
    const above = profile[Math.min(profile.length - 1, level + 1)];
    const rowVertices: number[] = [];
    let meanRadius = 0;
    for (let i = 0; i < cornerCount; i++) {
      meanRadius += vectorLength(ring[i * 2] - centerX, ring[i * 2 + 1] - centerY) / cornerCount;
    }
    const slopeRadial = (above[0] - below[0]) * meanRadius;
    const slopeUp = (above[1] - below[1]) * roofHeight;
    const slopeLength = vectorLength(slopeRadial, slopeUp) || 1;
    for (let i = 0; i <= cornerCount; i++) {
      const corner = i % cornerCount;
      const offsetX = ring[corner * 2] - centerX;
      const offsetY = ring[corner * 2 + 1] - centerY;
      const radius = vectorLength(offsetX, offsetY) || 1;
      rowVertices.push(
        mesh.addVertex(
          centerX + offsetX * radiusScale,
          baseY + roofHeight * heightScale,
          -(centerY + offsetY * radiusScale),
          material,
          ((offsetX / radius) * slopeUp) / slopeLength,
          -slopeRadial / slopeLength,
          ((-offsetY / radius) * slopeUp) / slopeLength,
          ...(color as Vec3),
          i,
          level,
          alpha,
        ),
      );
    }
    if (prevRow) {
      for (let i = 0; i < cornerCount; i++) {
        mesh.quad(prevRow[i], prevRow[i + 1], rowVertices[i + 1], rowVertices[i]);
      }
    }
    prevRow = rowVertices;
  });
}

/** случайные места на крыше вдали от краёв и соседей */
function scatterRoofSpots(buildingIndex: number, rings: number[][], roofArea: number, wanted: number) {
  const outline = rings[0];
  const spots: number[][] = [];
  let longest = 0;
  let axisAngle = 0;
  let minX = 1000000000;
  let minY = 1000000000;
  let maxX = -1000000000;
  let maxY = -1000000000;
  for (let i = 0; i < outline.length; i += 2) {
    const j = (i + 2) % outline.length;
    const edgeLength = vectorLength(outline[j] - outline[i], outline[j + 1] - outline[i + 1]);
    if (edgeLength > longest) {
      longest = edgeLength;
      axisAngle = Math.atan2(outline[j + 1] - outline[i + 1], outline[j] - outline[i]);
    }
    minX = Math.min(minX, outline[i]);
    maxX = Math.max(maxX, outline[i]);
    minY = Math.min(minY, outline[i + 1]);
    maxY = Math.max(maxY, outline[i + 1]);
  }
  axisAngle = ((axisAngle % Math.PI) + Math.PI) % Math.PI;
  const depthInside = (px: number, py: number) => {
    let nearest = 1000000000;
    let inside = false;
    for (const ring of rings) {
      for (let i = 0, j = ring.length - 2; i < ring.length; j = i, i += 2) {
        const ax = ring[j];
        const ay = ring[j + 1];
        const ex = ring[i] - ax;
        const ey = ring[i + 1] - ay;
        if (ring[i + 1] > py != ay > py && px < ((ax - ring[i]) * (py - ring[i + 1])) / (ay - ring[i + 1]) + ring[i]) {
          inside = !inside;
        }
        const t = Math.max(0, Math.min(1, ((px - ax) * ex + (py - ay) * ey) / (ex * ex + ey * ey + 0.000001)));
        nearest = Math.min(nearest, vectorLength(ax + ex * t - px, ay + ey * t - py));
      }
    }
    return inside ? nearest : -1;
  };
  const buildings = workerCityState.workerCity.buildings;
  const centerX = (minX + maxX) / 2;
  const centerY = (minY + maxY) / 2;
  const tallNeighbours: number[][][] = [];
  if (!buildings.kid) {
    indexTallNeighbours();
  }
  for (const neighbour of buildings.kid!.get(buildingIndex) || []) {
    tallNeighbours.push(buildingRings(neighbour));
  }
  for (let placed = 0, attempt = 0; placed < wanted && attempt < wanted * 14; attempt++) {
    const x = minX + (maxX - minX) * hash01(buildingIndex * 3 + placed, attempt + 300);
    const y = minY + (maxY - minY) * hash01(buildingIndex * 5 + placed, attempt + 700);
    if (!(
      depthInside(x, y) < 2.9 ||
      spots.some((spot) => vectorLength(spot[0] - x, spot[1] - y) < 15) ||
      tallNeighbours.some((neighbourRings) => {
        let inside = false;
        for (const ring of neighbourRings) {
          for (let i = 0, j = ring.length - 2; i < ring.length; j = i, i += 2) {
            if (
              ring[i + 1] > y != ring[j + 1] > y &&
              x < ((ring[j] - ring[i]) * (y - ring[i + 1])) / (ring[j + 1] - ring[i + 1]) + ring[i]
            ) {
              inside = !inside;
            }
          }
        }
        return inside;
      })
    )) {
      spots.push([x, y, axisAngle]);
      placed++;
    }
  }
  return spots;
}

/** места вдоль кромки крыши с отступом от края */
function scatterEdgeRoofSpots(rings: number[][], taken: number[][]) {
  const spots: number[][] = [];
  for (const ring of rings) {
    for (let i = 0; i < ring.length; i += 2) {
      const j = (i + 2) % ring.length;
      const dx = ring[j] - ring[i];
      const dy = ring[j + 1] - ring[i + 1];
      const edgeLength = vectorLength(dx, dy);
      if (edgeLength < 16) {
        continue;
      }
      const count = Math.round(edgeLength / 12);
      for (let k = 0; k < count; k++) {
        const t = (k + 0.5) / count;
        const x = ring[i] + dx * t - (dy / edgeLength) * 4.1;
        const y = ring[i + 1] + dy * t + (dx / edgeLength) * 4.1;
        if (!(
          spots.length > 17 ||
          depthInsideRings(rings, x, y) < 2.2 ||
          taken.some((other: number[]) => vectorLength(other[0] - x, other[1] - y) < 6) ||
          spots.some((other) => vectorLength(other[0] - x, other[1] - y) < 3.4)
        )) {
          spots.push([x, y, ((Math.atan2(dy, dx) % Math.PI) + Math.PI) % Math.PI]);
        }
      }
    }
  }
  return spots;
}

/** расстояние до края внутри контура, снаружи минус один */
const depthInsideRings = (rings: number[][], px: number, py: number) => {
  let nearest = 1000000000;
  let inside = false;
  for (const ring of rings) {
    for (let i = 0, j = ring.length - 2; i < ring.length; j = i, i += 2) {
      const ax = ring[j];
      const ay = ring[j + 1];
      const ex = ring[i] - ax;
      const ey = ring[i + 1] - ay;
      if (ring[i + 1] > py != ay > py && px < ((ax - ring[i]) * (py - ring[i + 1])) / (ay - ring[i + 1]) + ring[i]) {
        inside = !inside;
      }
      const t = Math.max(0, Math.min(1, ((px - ax) * ex + (py - ay) * ey) / (ex * ex + ey * ey + 0.000001)));
      nearest = Math.min(nearest, vectorLength(ax + ex * t - px, ay + ey * t - py));
    }
  }
  return inside ? nearest : -1;
};

/** ось и габариты контура по самой длинной стороне */
export const ringOrientedBox = (ring: number[]) => {
  let longest = 0;
  let axisX = 1;
  let axisY = 0;
  for (let i = 0; i < ring.length; i += 2) {
    const j = (i + 2) % ring.length;
    const dx = ring[j] - ring[i];
    const dy = ring[j + 1] - ring[i + 1];
    const edgeLength = vectorLength(dx, dy);
    if (edgeLength > longest) {
      longest = edgeLength;
      axisX = dx / edgeLength;
      axisY = dy / edgeLength;
    }
  }
  let minU = 1000000000;
  let maxU = -1000000000;
  let minV = 1000000000;
  let maxV = -1000000000;
  for (let i = 0; i < ring.length; i += 2) {
    const u = ring[i] * axisX + ring[i + 1] * axisY;
    const v = ring[i + 1] * axisX - ring[i] * axisY;
    minU = Math.min(minU, u);
    maxU = Math.max(maxU, u);
    minV = Math.min(minV, v);
    maxV = Math.max(maxV, v);
  }
  return maxU - minU >= maxV - minV ? [axisX, axisY, maxU - minU, maxV - minV] : [-axisY, axisX, maxV - minV, maxU - minU];
};

export const districtRandom = (buildingIndex: number, seed: number) => {
  const buildings = workerCityState.workerCity.buildings;
  const firstPoint = buildings.ring[buildings.firstRing[buildingIndex]];
  return hash01(Math.floor(buildings.pointX[firstPoint] / 420) + seed * 77, Math.floor(buildings.pointY[firstPoint] / 420));
};

/** тип фасада высотного дома от 0 до 7 */
export const facadeKindOf = (buildingIndex: number) => {
  const buildings = workerCityState.workerCity.buildings;
  const kindCache = buildings.facadeKind || (buildings.facadeKind = new Uint8Array(buildings.count));
  if (kindCache[buildingIndex]) {
    return kindCache[buildingIndex] - 1;
  }
  const style = buildings.style[buildingIndex];
  const height = buildings.heightQuarters[buildingIndex] / 4;
  const floors = Math.round((height - 0.8) / (style == 2 ? 2.8 : style == 3 ? 3 : 3.1));
  let kind = 0;
  if ((style == 2 || style == 3 || style == 8) && height - buildings.baseHeightQuarters[buildingIndex] / 4 >= 6) {
    if (style == 3) {
      kind = floors > 2 ? 7 : 0;
    } else if (style == 8) {
      kind = floors < 4 ? 0 : floors < 8 ? 2 : 6;
    } else if (floors > 16) {
      kind = 7;
    } else if (floors > 2 && floors < 7) {
      kind = 1;
    } else if (floors > 6) {
      const roll = districtRandom(buildingIndex, 1);
      kind = floors < 11 && ringOrientedBox(buildingRings(buildingIndex)[0])[2] > 58 ? (roll < 0.6 ? 3 : 5) : roll < 0.4 ? 4 : 5;
    }
  }
  kindCache[buildingIndex] = kind + 1;
  return kind;
};

/** сетка высоких частей зданий и поиск соседних по высоте */
function indexTallNeighbours() {
  const buildings = workerCityState.workerCity.buildings;
  const grid = new Map<number, number[]>();
  const neighbourIndex = (buildings.kid = new Map<number, number[]>());
  const cellKey = (x: number, y: number) => Math.floor(x / 60) * 4099 + Math.floor(y / 60);
  for (let i = 0; i < buildings.count; i++) {
    if (buildings.baseHeightQuarters[i] > 9) {
      const point = buildings.ring[buildings.firstRing[i]];
      const key = cellKey(buildings.pointX[point], buildings.pointY[point]);
      if (grid.has(key)) {
        grid.get(key)!.push(i);
      } else {
        grid.set(key, [i]);
      }
    }
  }
  buildings.kid.get = (buildingIndex: number) => {
    const outline = buildingRings(buildingIndex)[0];
    let minX = 1000000000;
    let minY = 1000000000;
    let maxX = -1000000000;
    let maxY = -1000000000;
    for (let i = 0; i < outline.length; i += 2) {
      minX = Math.min(minX, outline[i]);
      maxX = Math.max(maxX, outline[i]);
      minY = Math.min(minY, outline[i + 1]);
      maxY = Math.max(maxY, outline[i + 1]);
    }
    const found: number[] = [];
    for (let gx = Math.floor(minX / 60) - 1; gx <= Math.floor(maxX / 60) + 1; gx++) {
      for (let gy = Math.floor(minY / 60) - 1; gy <= Math.floor(maxY / 60) + 1; gy++) {
        for (const other of grid.get(gx * 4099 + gy) || []) {
          if (
            other != buildingIndex &&
            buildings.baseHeightQuarters[other] >= buildings.heightQuarters[buildingIndex] - 6 &&
            buildings.baseHeightQuarters[other] <= buildings.heightQuarters[buildingIndex] + 6
          ) {
            found.push(other);
          }
        }
      }
    }
    return found;
  };
}

/** выбирает и строит крышу дома по стилю и форме */
export function addBuildingRoof(
  mesh: TileMeshBuilder,
  roofRings: number[][],
  buildingIndex: number,
  footprintRings: number[][],
  eaveY: number,
  originX: number,
  originY: number,
  roofItems: number[],
  dormerList: number[],
  firewallEdges: Flag[][] | null | undefined,
  firewallColor: number[],
) {
  const buildings = workerCityState.workerCity.buildings;
  const style = buildings.style[buildingIndex] == 10 ? 6 : buildings.style[buildingIndex];
  const roll = hash01(buildingSeed(buildingIndex), 7);
  const taggedColor = buildings.roofColorIndex[buildingIndex]
    ? workerCityState.workerCity.palette[buildings.roofColorIndex[buildingIndex] - 1]
    : 0;
  const roofShape = buildings.roofShape[buildingIndex];
  const roofRise = buildings.roofHeightQuarters[buildingIndex] / 4;
  const isGilded = taggedColor && taggedColor[0] > 240 && taggedColor[2] < 100;
  const isFlatStyle = style == 2 || style == 3 || style == 4 || style == 5 || style == 7 || style == 8 || style == 11;
  const color = taggedColor || (isFlatStyle ? [96 + roll * 30, 96 + roll * 28, 98 + roll * 24] : pickAt(roofColors, roll));
  const facadeKind = facadeKindOf(buildingIndex);
  const material = isGilded ? 11 : isFlatStyle && (!roofShape || (roofShape == 1 && facadeKind)) ? 4 : 3;
  if (buildingsState.roofCapture) {
    buildingsState.roofCapture.push([roofRings, eaveY, color, material]);
  }
  const localRings = footprintRings.map((ring: number[]) => {
    const shifted = ring.slice();
    for (let i = 0; i < shifted.length; i += 2) {
      shifted[i] -= originX;
      shifted[i + 1] -= originY;
    }
    return shifted;
  });
  if (roofShape == 2 || roofShape == 3 || roofShape == 4) {
    return addDome(mesh, localRings[0], eaveY, roofShape, roofRise, color, material, isFlatStyle ? 240 : 255);
  }
  const isHistoric = (style == 0 || style == 1 || style == 6) && !(buildings.flags[buildingIndex] & 1);
  let rectangularity = 1;
  if (isHistoric && roofShape == 5) {
    const outline = localRings[0];
    let signedArea = 0;
    let minU = 1000000000;
    let maxU = -1000000000;
    let minV = 1000000000;
    let maxV = -1000000000;
    let longest = 0;
    let axisX = 1;
    let axisY = 0;
    for (let i = 0; i < outline.length; i += 2) {
      const j = (i + 2) % outline.length;
      const edgeLength = vectorLength(outline[j] - outline[i], outline[j + 1] - outline[i + 1]);
      signedArea += (outline[i] * outline[j + 1] - outline[j] * outline[i + 1]) / 2;
      if (edgeLength > longest) {
        longest = edgeLength;
        axisX = (outline[j] - outline[i]) / edgeLength;
        axisY = (outline[j + 1] - outline[i + 1]) / edgeLength;
      }
    }
    for (let i = 0; i < outline.length; i += 2) {
      const u = outline[i] * axisX + outline[i + 1] * axisY;
      const v = outline[i + 1] * axisX - outline[i] * axisY;
      minU = Math.min(minU, u);
      maxU = Math.max(maxU, u);
      minV = Math.min(minV, v);
      maxV = Math.max(maxV, v);
    }
    rectangularity = roofRings.length > 1 ? 0 : Math.abs(signedArea) / ((maxU - minU) * (maxV - minV));
  }
  if (((roofShape == 5 && style != 9) || roofShape == 7 || roofShape == 8) && roofRise > 0.2 && rectangularity > 0.8) {
    return addRidgeRoof(mesh, localRings[0], eaveY, roofShape, roofRise, color, material);
  }
  const paths = localRings.map((ring: number[]) => toClipperPath(ring, 0, 0));
  if (style == 9 && roofShape != 1 && !(buildings.flags[buildingIndex] & 1)) {
    return addCottageRoof(mesh, paths, localRings[0], buildingIndex, eaveY, roofItems);
  }
  if (isHistoric && (roofShape != 1 || style < 2)) {
    return addPitchedRoof(
      mesh,
      paths,
      buildingIndex,
      style,
      eaveY,
      roofRise,
      color,
      originX,
      originY,
      roofItems,
      dormerList,
      firewallEdges,
      firewallColor,
    );
  }
  if (
    roofShape != 1 &&
    (roofShape == 6 || style == 0 || style == 1 || style == 9 || (style == 6 && !(buildings.flags[buildingIndex] & 1)))
  ) {
    const inset = style == 9 ? 3 : 4.6;
    const rise = roofRise || (style == 9 ? 2.4 : style == 6 ? 2.8 : 2.1);
    const unusedThickness = 0.35;
    const unusedPaths = paths.map((path, pathIndex) => path);
    const unusedBase = 0;
    const profile = [
      [inset * 0.55, rise * 0.55],
      [inset, rise],
    ];
    let topPaths: Path[] | null = null;
    let prevRise = 0;
    let lowerPaths = paths;
    for (const [stepInset, stepRise] of profile) {
      const insetPaths = offsetPaths(paths, -stepInset, 0, 2).filter((path) => Math.abs(ClipperLib.Clipper.Area(path)) > 15000);
      if (!insetPaths.length) {
        break;
      }
      addRoofBand(mesh, lowerPaths, insetPaths, eaveY + prevRise, eaveY + stepRise, color, material);
      lowerPaths = insetPaths;
      prevRise = stepRise;
      topPaths = insetPaths;
    }
    for (const polygon of clipToPolygons(1, lowerPaths, [])) {
      triangulatePolygon(mesh, polygon, (x: number, y: number) => mesh.addVertex(x, eaveY + prevRise, -y, material, 0, 1, 0, ...(color as Vec3), x % 1000, y % 1000));
    }
    return;
  }
  const roofArea = Math.abs(ClipperLib.Clipper.Area(paths[0])) / clipperScale / clipperScale;
  if (isFlatStyle && roofArea > 150 && style != 7 && !(buildings.flags[buildingIndex] & 1)) {
    const parapetPaths = offsetPaths(paths, -0.4, 0, 2);
    if (parapetPaths.length) {
      const parapetColor = [178, 174, 166];
      const parapetDepth = 0.6;
      for (const path of parapetPaths) {
        for (let i = 0; i < path.length; i++) {
          const start = path[i];
          const end = path[(i + 1) % path.length];
          const dx = end.X - start.X;
          const dy = end.Y - start.Y;
          const edgeLength = vectorLength(dx, dy) || 1;
          const normal = [-dy / edgeLength, 0, -dx / edgeLength];
          mesh.quad(
            mesh.addVertex(end.X / clipperScale, eaveY - parapetDepth, -end.Y / clipperScale, 9, ...(normal as Vec3), ...(parapetColor as Vec3)),
            mesh.addVertex(start.X / clipperScale, eaveY - parapetDepth, -start.Y / clipperScale, 9, ...(normal as Vec3), ...(parapetColor as Vec3)),
            mesh.addVertex(start.X / clipperScale, eaveY, -start.Y / clipperScale, 9, ...(normal as Vec3), ...(parapetColor as Vec3)),
            mesh.addVertex(end.X / clipperScale, eaveY, -end.Y / clipperScale, 9, ...(normal as Vec3), ...(parapetColor as Vec3)),
          );
        }
      }
      addRoofBand(mesh, paths, parapetPaths, eaveY, eaveY, parapetColor, 9);
      for (const polygon of clipToPolygons(1, parapetPaths, [])) {
        triangulatePolygon(mesh, polygon, (x: number, y: number) =>
          mesh.addVertex(x, eaveY - parapetDepth, -y, material, 0, 1, 0, ...(color as Vec3), x % 1000, y % 1000),
        );
      }
      if ((style as number) == 4 || style == 5) {
        addFlatRoofDetails(mesh, footprintRings, buildingIndex, eaveY - parapetDepth, originX, originY);
      } else if (roofItems && facadeKind) {
        const penthousePaths =
          facadeKind == 7 &&
          roofArea > 260 &&
          hash01(buildingSeed(buildingIndex), 71) < 0.65 &&
          (buildings.kid || indexTallNeighbours(), !buildings.kid!.get(buildingIndex)!.length) &&
          offsetPaths(paths, -3.4, 0, 2).filter((path) => Math.abs(ClipperLib.Clipper.Area(path)) / clipperScale / clipperScale > 70);
        if (penthousePaths && penthousePaths.length) {
          const penthouseColor = [168, 166, 160];
          const baseY = eaveY - parapetDepth;
          const penthouseHeight = 3.1;
          for (const path of penthousePaths) {
            for (let i = 0; i < path.length; i++) {
              const start = path[i];
              const end = path[(i + 1) % path.length];
              const dx = end.X - start.X;
              const dy = end.Y - start.Y;
              const edgeLength = vectorLength(dx, dy) || 1;
              const normal = [dy / edgeLength, 0, dx / edgeLength];
              mesh.quad(
                mesh.addVertex(start.X / clipperScale, baseY, -start.Y / clipperScale, 9, ...(normal as Vec3), ...(penthouseColor as Vec3)),
                mesh.addVertex(end.X / clipperScale, baseY, -end.Y / clipperScale, 9, ...(normal as Vec3), ...(penthouseColor as Vec3)),
                mesh.addVertex(end.X / clipperScale, baseY + penthouseHeight, -end.Y / clipperScale, 9, ...(normal as Vec3), ...(penthouseColor as Vec3)),
                mesh.addVertex(start.X / clipperScale, baseY + penthouseHeight, -start.Y / clipperScale, 9, ...(normal as Vec3), ...(penthouseColor as Vec3)),
              );
            }
          }
          for (const polygon of clipToPolygons(1, penthousePaths, [])) {
            triangulatePolygon(mesh, polygon, (x: number, y: number) =>
              mesh.addVertex(x, baseY + penthouseHeight, -y, 4, 0, 1, 0, ...(color as Vec3), x % 1000, y % 1000),
            );
          }
        } else {
          const roofSpots =
            facadeKind < 3 ? [] : scatterRoofSpots(buildingIndex, footprintRings, roofArea, Math.min(8, (1 + roofArea / 420) | 0));
          for (const [x, y, angle] of roofSpots) {
            roofItems.push(x - originX, eaveY - parapetDepth, -(y - originY), (facadeKind == 6 ? 4 : 5) + angle / 20);
          }
          for (const [x, y, angle] of scatterEdgeRoofSpots(footprintRings, roofSpots)) {
            roofItems.push(x - originX, eaveY - parapetDepth, -(y - originY), (facadeKind == 2 || facadeKind == 6 ? 7 : 6) + angle / 20);
          }
        }
      } else if (roofItems && style != 4 && style != 11) {
        const wanted = Math.min(8, (1 + roofArea / 500) | 0);
        const unusedPath = parapetPaths[0];
        const spots = scatterRoofSpots(buildingIndex, footprintRings, roofArea, wanted);
        for (const [x, y, angle] of spots) {
          roofItems.push(x - originX, eaveY - parapetDepth, -(y - originY), 4 + angle / 20);
        }
      }
      return;
    }
  }
  for (const polygon of clipToPolygons(1, paths, [])) {
    triangulatePolygon(mesh, polygon, (x: number, y: number) =>
      mesh.addVertex(x, eaveY, -y, material, 0, 1, 0, ...(color as Vec3), x % 1000, y % 1000, style < 2 || style == 6 ? 240 : 255),
    );
  }
}

/** фонари, техблоки и вентиляция на плоской крыше */
function addFlatRoofDetails(mesh: TileMeshBuilder, rings: number[][], buildingIndex: number, roofY: number, originX: number, originY: number) {
  const buildings = workerCityState.workerCity.buildings;
  const style = buildings.style[buildingIndex];
  const metrics = ringMetrics(rings[0]);
  if (metrics.area < 220) {
    return;
  }
  if (!buildings.kid) {
    indexTallNeighbours();
  }
  const tallNeighbours = (buildings.kid!.get(buildingIndex) || []).map(buildingRings);
  const variant = pickStyleVariant(
    style,
    metrics,
    (buildings.heightQuarters[buildingIndex] - buildings.baseHeightQuarters[buildingIndex]) / 4,
    hash01(buildingSeed(buildingIndex), 1),
    0,
    0,
  );
  const taken: number[][] = [];
  const { cos, sin } = metrics;
  const claimSpot = (u: number, v: number, halfLength: number, halfWidth: number, margin = 1.2) => {
    if (taken.some((spot) => Math.abs(spot[0] - u) < spot[2] + halfLength + 1 && Math.abs(spot[1] - v) < spot[3] + halfWidth + 1)) {
      return false;
    }
    halfLength += margin;
    halfWidth += margin;
    const stepsU = Math.ceil(halfLength / 2);
    const stepsV = Math.ceil(halfWidth / 2);
    for (let i = -stepsU; i <= stepsU; i++) {
      for (let j = -stepsV; j <= stepsV; j++) {
        const su = u + (halfLength * i) / stepsU;
        const sv = v + (halfWidth * j) / stepsV;
        const x = metrics.x + su * cos - sv * sin;
        const y = metrics.y + su * sin + sv * cos;
        if (!isPointInRings(rings, x, y) || tallNeighbours.some((rings: number[][]) => isPointInRings(rings, x, y))) {
          return false;
        }
      }
    }
    return true;
  };
  const addUnit = (u: number, v: number, halfLength: number, halfWidth: number, height: number, color: number[]) => {
    taken.push([u, v, halfLength, halfWidth]);
    addBox(
      mesh,
      metrics.x + u * cos - v * sin - originX,
      metrics.y + u * sin + v * cos - originY,
      roofY,
      metrics.a,
      halfLength,
      halfWidth,
      height,
      color,
    );
  };
  const glassData = mesh.wallData;
  const addSkylight = (u: number, v: number, halfLength: number, halfWidth: number, height: number) => {
    taken.push([u, v, halfLength, halfWidth]);
    const x = metrics.x + u * cos - v * sin - originX;
    const y = metrics.y + u * sin + v * cos - originY;
    const corners = [
      [-halfLength, -halfWidth],
      [halfLength, -halfWidth],
      [halfLength, halfWidth],
      [-halfLength, halfWidth],
    ].map(([du, dv]) => [x + du * cos - dv * sin, y + du * sin + dv * cos]);
    for (let i = 0; i < 4; i++) {
      const start = corners[i];
      const end = corners[(i + 1) % 4];
      glassData!.push(
        start[0],
        -start[1],
        end[0],
        -end[1],
        roofY,
        roofY + height,
        0,
        buildingIndex & 65535,
        128,
        132,
        136,
        5,
        32,
        (hash01(buildingSeed(buildingIndex), 1) * 255) | 0,
        7,
        0,
      );
    }
    addBox(mesh, x, y, roofY + height - 0.02, metrics.a, halfLength + 0.25, halfWidth + 0.25, 0.16, [150, 152, 152]);
  };
  if ((style == 5 && metrics.area > 1300 && metrics.w > 7) || (style == 4 && variant == 1 && metrics.area > 5000)) {
    const unitHeight = style == 5 ? 1.6 : 3.2;
    const rowSpacing = style == 5 && variant != 2 ? Math.max(14, metrics.halfWidth / 4) : 1000;
    const rowCount = Math.max(1, Math.min(7, Math.floor((metrics.halfWidth * 2) / rowSpacing)));
    for (let row = 0; row < rowCount; row++) {
      const across = ((row + 0.5) / rowCount) * 2 * metrics.halfWidth - metrics.halfWidth;
      for (let along = -metrics.halfLength + 4, alongEnd; along < metrics.halfLength - 8; along = alongEnd + 5) {
        alongEnd = along + 3;
        if (!!claimSpot(along + 1.5, across, 1.5, unitHeight, 2)) {
          for (; alongEnd + 3 < metrics.halfLength - 3 && alongEnd - along < 54 && claimSpot(alongEnd + 1.5, across, 1.5, unitHeight, 2);) {
            alongEnd += 3;
          }
          if (alongEnd - along > 8) {
            addSkylight((along + alongEnd) / 2, across, (alongEnd - along) / 2, unitHeight, style == 5 ? 1.7 : 1.9);
          }
        }
      }
    }
  }
  if (style == 4 && variant == 2 && metrics.area > 350) {
    for (let attempt = 0; attempt < 6; attempt++) {
      const halfLength = Math.min(9, metrics.halfLength * 0.34);
      const halfWidth = Math.min(4.5, metrics.halfWidth * 0.34);
      const u = (hash01(buildingSeed(buildingIndex), attempt + 500) - 0.5) * metrics.halfLength;
      const v = (hash01(buildingSeed(buildingIndex), attempt + 510) - 0.5) * metrics.halfWidth;
      if (claimSpot(u, v, halfLength, halfWidth)) {
        addUnit(u, v, halfLength, halfWidth, 2.9, [112, 116, 120]);
        break;
      }
    }
  }
  const wanted = Math.min(style == 5 ? 7 : 12, (1 + metrics.area / (style == 5 ? 900 : 480)) | 0);
  for (let attempt = 0, placed = 0; attempt < wanted * 6 && placed < wanted; attempt++) {
    const roll = hash01(buildingIndex * 3, attempt + 520);
    const halfLength = style == 5 ? 0.6 : 0.9 + roll * 1.1;
    const halfWidth = style == 5 ? 0.6 : 0.8 + roll * 0.4;
    const u = (hash01(buildingIndex * 5, attempt + 540) * 2 - 1) * metrics.halfLength;
    const v = (hash01(buildingIndex * 7, attempt + 560) * 2 - 1) * metrics.halfWidth;
    if (claimSpot(u, v, halfLength, halfWidth)) {
      addUnit(u, v, halfLength, halfWidth, style == 5 ? 1.1 : 1.1 + roll * 0.7, roll < 0.5 ? [176, 180, 182] : [142, 146, 148]);
      placed++;
    }
  }
}

/** двускатная или вальмовая крыша малого дома с фронтонами */
function addCottageRoof(mesh: TileMeshBuilder, paths: Path[], ring: number[], buildingIndex: number, eaveY: number, chimneyList: number[]) {
  const buildings = workerCityState.workerCity.buildings;
  const roll = hash01(buildingSeed(buildingIndex), 7);
  const metrics = ringMetrics(ring);
  const roofColor = buildings.roofColorIndex[buildingIndex]
    ? workerCityState.workerCity.palette[buildings.roofColorIndex[buildingIndex] - 1]
    : pickAt(
        [
          [108, 70, 60],
          [84, 98, 86],
          [88, 90, 94],
          [110, 86, 72],
          [80, 86, 98],
          [134, 128, 120],
        ],
        roll,
      );
  const wallColor = buildings.wallColorIndex[buildingIndex]
    ? workerCityState.workerCity.palette[buildings.wallColorIndex[buildingIndex] - 1]
    : pickAt(
        VARIANT_PALETTES['9' + pickStyleVariant(9, metrics, 0, hash01(buildingSeed(buildingIndex), 1))],
        hash01(buildingSeed(buildingIndex), 2),
      );
  const trimColor = [206, 202, 192];
  const { cos, sin } = metrics;
  const roofShape = buildings.roofShape[buildingIndex];
  if (
    ring.length == 8 &&
    metrics.area / (4 * metrics.halfLength * metrics.halfWidth) > 0.88 &&
    metrics.halfWidth < 8 &&
    (roofShape == 5 || (roofShape != 6 && hash01(buildingSeed(buildingIndex), 70) < 0.65))
  ) {
    const rise =
      buildings.roofHeightQuarters[buildingIndex] > 4
        ? Math.min(buildings.roofHeightQuarters[buildingIndex] / 4, metrics.halfWidth * 1.3)
        : metrics.halfWidth * (0.62 + 0.3 * hash01(buildingSeed(buildingIndex), 71));
    const slope = rise / metrics.halfWidth;
    const overhang = 0.5;
    const thickness = 0.14;
    const vertexAt = (u: number, v: number, y: number, material: number, normal: number[], color: number[], texU = 0, texV = 0) =>
      mesh.addVertex(
        metrics.x + u * cos - v * sin,
        y,
        -(metrics.y + u * sin + v * cos),
        material,
        normal[0] * cos - normal[1] * sin,
        normal[2],
        -(normal[0] * sin + normal[1] * cos),
        ...(color as Vec3),
        texU,
        texV,
      );
    const halfLength = metrics.halfLength + overhang;
    const halfWidth = metrics.halfWidth + overhang;
    const slopeLength = vectorLength(1, slope);
    const lowY = eaveY - overhang * slope;
    const ridgeY = eaveY + rise;
    for (const side of [1, -1]) {
      const upNormal = [0, (side * slope) / slopeLength, 1 / slopeLength];
      const downNormal = upNormal.map((c: number) => -c);
      const addSlopeQuad = (a: number, b: number, c: number, d: number) => (side > 0 ? mesh.quad(a, b, c, d) : mesh.quad(b, a, d, c));
      addSlopeQuad(
        vertexAt(halfLength, side * halfWidth, lowY + thickness, 3, upNormal, roofColor, halfLength, 0),
        vertexAt(-halfLength, side * halfWidth, lowY + thickness, 3, upNormal, roofColor, -halfLength, 0),
        vertexAt(-halfLength, 0, ridgeY + thickness, 3, upNormal, roofColor, -halfLength, halfWidth * slopeLength),
        vertexAt(halfLength, 0, ridgeY + thickness, 3, upNormal, roofColor, halfLength, halfWidth * slopeLength),
      );
      addSlopeQuad(
        vertexAt(-halfLength, side * halfWidth, lowY, 9, downNormal, trimColor),
        vertexAt(halfLength, side * halfWidth, lowY, 9, downNormal, trimColor),
        vertexAt(halfLength, 0, ridgeY, 9, downNormal, trimColor),
        vertexAt(-halfLength, 0, ridgeY, 9, downNormal, trimColor),
      );
      addSlopeQuad(
        vertexAt(halfLength, side * halfWidth, lowY - 0.03, 9, [0, side, 0], trimColor),
        vertexAt(-halfLength, side * halfWidth, lowY - 0.03, 9, [0, side, 0], trimColor),
        vertexAt(-halfLength, side * halfWidth, lowY + thickness, 9, [0, side, 0], trimColor),
        vertexAt(halfLength, side * halfWidth, lowY + thickness, 9, [0, side, 0], trimColor),
      );
      for (const end of [1, -1]) {
        const endNormal = [end, 0, 0];
        ((a: number, b: number, c: number, d: number) => (end * side > 0 ? mesh.quad(a, b, c, d) : mesh.quad(b, a, d, c)))(
          vertexAt(end * halfLength, 0, ridgeY - 0.08, 9, endNormal, trimColor),
          vertexAt(end * halfLength, side * halfWidth, lowY - 0.08, 9, endNormal, trimColor),
          vertexAt(end * halfLength, side * halfWidth, lowY + thickness, 9, endNormal, trimColor),
          vertexAt(end * halfLength, 0, ridgeY + thickness, 9, endNormal, trimColor),
        );
      }
    }
    const gableColor =
      hash01(buildingSeed(buildingIndex), 72) < 0.5 ? wallColor : pickAt(VARIANT_PALETTES[91], hash01(buildingSeed(buildingIndex), 73));
    for (const end of [1, -1]) {
      const normal = [end, 0, 0];
      const addPanel = (u: number, halfWidth: number, y: number, height: number, color: number[]) => {
        const corners = [
          vertexAt(end * u, -halfWidth * end, y, 9, normal, color),
          vertexAt(end * u, halfWidth * end, y, 9, normal, color),
          vertexAt(end * u, halfWidth * end, y + height, 9, normal, color),
          vertexAt(end * u, -halfWidth * end, y + height, 9, normal, color),
        ];
        mesh.quad(...(corners as QuadCorners));
      };
      const apex = vertexAt(end * metrics.halfLength, 0, ridgeY, 9, normal, gableColor);
      mesh.quad(
        vertexAt(end * metrics.halfLength, -metrics.halfWidth * end, eaveY, 9, normal, gableColor),
        vertexAt(end * metrics.halfLength, metrics.halfWidth * end, eaveY, 9, normal, gableColor),
        apex,
        apex,
      );
      if (rise > 2) {
        addPanel(metrics.halfLength + 0.04, 0.58, eaveY + 0.35, 1.15, [232, 230, 224]);
        addPanel(metrics.halfLength + 0.07, 0.46, eaveY + 0.47, 0.91, [44, 52, 60]);
      }
    }
    if (chimneyList) {
      chimneyList.push(
        metrics.x + metrics.halfLength * 0.4 * cos + 0.38 * sin,
        ridgeY - 1,
        -(metrics.y + metrics.halfLength * 0.4 * sin - 0.38 * cos),
        metrics.a / 20,
      );
    }
    return;
  }
  let paths2 = offsetPaths(paths, 0.45, 0, 2);
  let y = eaveY - 0.25;
  const eavePaths = paths2;
  const isOuterCcw = ClipperLib.Clipper.Area(paths[0]) > 0;
  addSoffit(mesh, clipToPolygons(2, eavePaths, paths), y, trimColor);
  for (const path of eavePaths) {
    const isCcw = ClipperLib.Clipper.Area(path) > 0;
    for (let i = 0; i < path.length; i++) {
      const start = path[i];
      const end = path[(i + 1) % path.length];
      const dx = (end.X - start.X) / clipperScale;
      const dy = (end.Y - start.Y) / clipperScale;
      const edgeLength = vectorLength(dx, dy);
      if (edgeLength < 0.05) {
        continue;
      }
      const normal = [dy / edgeLength, 0, dx / edgeLength];
      mesh.quad(
        mesh.addVertex(start.X / clipperScale, y, -start.Y / clipperScale, 9, ...(normal as Vec3), ...(trimColor as Vec3)),
        mesh.addVertex(end.X / clipperScale, y, -end.Y / clipperScale, 9, ...(normal as Vec3), ...(trimColor as Vec3)),
        mesh.addVertex(end.X / clipperScale, y + 0.15, -end.Y / clipperScale, 9, ...(normal as Vec3), ...(trimColor as Vec3)),
        mesh.addVertex(start.X / clipperScale, y + 0.15, -start.Y / clipperScale, 9, ...(normal as Vec3), ...(trimColor as Vec3)),
      );
    }
  }
  y += 0.15;
  const step = Math.max(0.9, metrics.w / 2.6);
  const pitch = Math.min(0.75, (buildings.roofHeightQuarters[buildingIndex] / 4 || 9) / Math.max(2, metrics.w));
  for (let i = 0; i < 9; i++) {
    const inner = offsetPaths(paths2, -step, 0, 2).filter((path) => Math.abs(ClipperLib.Clipper.Area(path)) > 2000);
    if (!inner.length) {
      break;
    }
    addRoofBand(mesh, paths2, inner, y, y + step * pitch, roofColor, 3);
    paths2 = inner;
    y += step * pitch;
  }
  for (const polygon of clipToPolygons(1, paths2, [])) {
    triangulatePolygon(mesh, polygon, (x: number, y2: number) => mesh.addVertex(x, y, -y2, 3, 0, 1, 0, ...(roofColor as Vec3), x % 1000, y2 % 1000));
  }
  if (chimneyList && metrics.area < 900 && paths2[0]) {
    const topPath = paths2[0];
    const startX = topPath[0].X / clipperScale;
    const startY = topPath[0].Y / clipperScale;
    let centerX = 0;
    let centerY = 0;
    for (const point of topPath) {
      centerX += point.X / clipperScale / topPath.length;
      centerY += point.Y / clipperScale / topPath.length;
    }
    const ratio = Math.max(1, vectorLength(centerX - startX, centerY - startY) / 0.6);
    chimneyList.push(startX + (centerX - startX) / ratio, y - 1.2, -(startY + (centerY - startY) / ratio), metrics.a / 20);
  }
}
