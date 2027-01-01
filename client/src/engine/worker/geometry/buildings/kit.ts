import { workerCityState } from '../../tiles/worker-city.ts';
import { clipToPolygons, clipperScale } from '../polygon-clipping.ts';
import { triangulate } from '../triangulation.ts';
import { vectorLength } from '../../../shared/math/vector-length.ts';
import type { Path } from 'clipper-lib';
import type { Flag } from '../../../shared/math/scalar.ts';
import type { Vec3 } from '../../../shared/math/vec3.ts';
import type { TileMeshBuilder } from '../../tiles/tile-geometry.ts';

/** крыша, над которой на слабом устройстве будет плоская крышка */
type RoofCapture = [rings: number[][], roofY: number, color: number[], material: number];

export const buildingsState = {
  roofCapture: null as RoofCapture[] | null,
};

export const buildingSeed = (buildingIndex: number) => {
  const buildings = workerCityState.workerCity.buildings;
  const seeds = buildings.seed || (buildings.seed = new Int32Array(buildings.count));
  if (!seeds[buildingIndex]) {
    const firstPoint = buildings.ring[buildings.firstRing[buildingIndex]];
    seeds[buildingIndex] =
      (Math.imul(Math.round(buildings.pointX[firstPoint] * 4), 73856093) ^
        Math.imul(Math.round(buildings.pointY[firstPoint] * 4), 19349663)) |
      1;
  }
  return seeds[buildingIndex];
};

/** перекидывает диагонали треугольников для гладких скатов */
function flipRoofDiagonals(indices: number[], points: number[], heights: number[]) {
  const cross = (a: number, b: number, c: number) =>
    (points[b * 2] - points[a * 2]) * (points[c * 2 + 1] - points[a * 2 + 1]) -
    (points[b * 2 + 1] - points[a * 2 + 1]) * (points[c * 2] - points[a * 2]);
  const cost = (a: number, b: number, c: number) => {
    const doubleArea = cross(a, b, c);
    const riseB = heights[b] - heights[a];
    const riseC = heights[c] - heights[a];
    const gradX = riseB * (points[c * 2 + 1] - points[a * 2 + 1]) - riseC * (points[b * 2 + 1] - points[a * 2 + 1]);
    const gradY = riseC * (points[b * 2] - points[a * 2]) - riseB * (points[c * 2] - points[a * 2]);
    const slopeSq = (gradX * gradX + gradY * gradY) / (doubleArea * doubleArea + 1e-9);
    return Math.abs(doubleArea) * slopeSq * (1 + slopeSq);
  };
  for (let changed = 1, pass = 0; changed && pass < 8; pass++) {
    changed = 0;
    const edgeOwners = new Map<number, number>();
    const touched = new Set();
    for (let i = 0; i < indices.length; i += 3) {
      for (let side = 0; side < 3 && !touched.has(i); side++) {
        const a = indices[i + side];
        const b = indices[i + ((side + 1) % 3)];
        const key = a < b ? a * 8192 + b : b * 8192 + a;
        const other = edgeOwners.get(key);
        if (other === undefined) {
          edgeOwners.set(key, i);
          continue;
        }
        if (touched.has(other) || other == i) {
          continue;
        }
        const apex = indices[i + ((side + 2) % 3)];
        const opposite = [0, 1, 2].map((k) => indices[other + k]).find((index) => index != a && index != b);
        const orientation = Math.sign(cross(a, b, apex));
        if (!(
          opposite === undefined ||
          cross(a, opposite, apex) * orientation < 0.02 ||
          cross(opposite, b, apex) * orientation < 0.02 ||
          cost(a, opposite, apex) + cost(opposite, b, apex) > cost(a, b, apex) + cost(a, b, opposite) - 0.01
        )) {
          indices[i] = a;
          indices[i + 1] = opposite;
          indices[i + 2] = apex;
          indices[other] = opposite;
          indices[other + 1] = b;
          indices[other + 2] = apex;
          touched.add(i);
          touched.add(other);
          changed = 1;
        }
      }
    }
  }
}

/** наклонный пояс крыши между внешним и внутренним контуром */
export function addRoofBand(mesh: TileMeshBuilder, outerPaths: Path[], innerPaths: Path[], lowY: number, highY: number, color: number[], material: number, isSmooth?: Flag) {
  const vertexCache = new Map<string, number>();
  for (const polygon of clipToPolygons(2, outerPaths, innerPaths)) {
    const coords: number[] = [];
    const holeStarts: number[] = [];
    const unused = [];
    const pushPath = (path: Path) => {
      for (const point of path) {
        coords.push(point.X / clipperScale, point.Y / clipperScale);
      }
    };
    pushPath(polygon.outer);
    for (const hole of polygon.holes) {
      holeStarts.push(coords.length / 2);
      pushPath(hole);
    }
    const rimKeys = new Set();
    for (const path of isSmooth ? outerPaths : innerPaths) {
      for (const point of path) {
        rimKeys.add(point.X + ',' + point.Y);
      }
    }
    const heights: number[] = [];
    for (let i = 0; i < coords.length; i += 2) {
      heights.push(
        rimKeys.has(Math.round(coords[i] * clipperScale) + ',' + Math.round(coords[i + 1] * clipperScale)) == !isSmooth ? highY : lowY,
      );
    }
    const triangles = triangulate(coords, holeStarts);
    if (isSmooth) {
      flipRoofDiagonals(triangles, coords, heights);
    }
    for (let i = 0; i < triangles.length; i += 3) {
      const [ia, ib, ic] = [triangles[i], triangles[i + 1], triangles[i + 2]];
      const pointAt = (index: number) => [coords[index * 2], heights[index], -coords[index * 2 + 1]];
      const pointA = pointAt(ia);
      let pointB = pointAt(ib);
      let pointC = pointAt(ic);
      const ux = pointB[0] - pointA[0];
      const uy = pointB[1] - pointA[1];
      const uz = pointB[2] - pointA[2];
      const wx = pointC[0] - pointA[0];
      const wy = pointC[1] - pointA[1];
      const wz = pointC[2] - pointA[2];
      let nx = uy * wz - uz * wy;
      let ny = uz * wx - ux * wz;
      let nz = ux * wy - uy * wx;
      const normalLength = vectorLength(nx, ny, nz) || 1;
      if (ny < 0) {
        nx = -nx;
        ny = -ny;
        nz = -nz;
        [pointB, pointC] = [pointC, pointB];
      }
      nx /= normalLength;
      ny /= normalLength;
      nz /= normalLength;
      const horizontal = vectorLength(nx, nz) || 1;
      const alongX = nz / horizontal;
      const alongZ = -nx / horizontal;
      const facetKey = ((nx * 25) | 0) + ',' + ((nz * 25) | 0);
      const vertexIds = [pointA, pointB, pointC].map((point) => {
        const key = facetKey + ',' + point[0] + ',' + point[2];
        let vertex = vertexCache.get(key);
        if (vertex === undefined) {
          vertexCache.set(
            key,
            (vertex = mesh.addVertex(
              point[0],
              point[1],
              point[2],
              material,
              nx,
              ny,
              nz,
              ...(color as Vec3),
              point[0] * alongX + point[2] * alongZ,
              (point[0] * nx + point[2] * nz) / horizontal,
            )),
          );
        }
        return vertex;
      });
      mesh.indices.push(...vertexIds);
    }
  }
}
