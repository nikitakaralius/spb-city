import ClipperLib from 'clipper-lib';
import { clipPaths, clipToPolygons, clipperScale, offsetPaths, triangulatePolygon } from '../polygon-clipping.ts';
import { hash01 } from '../../../shared/city/grid.ts';
import { addRoofBand, buildingSeed } from './kit.ts';
import { vectorLength } from '../../../shared/math/vector-length.ts';
import { POSITION_SCALE } from '../../tiles/tile-geometry.ts';
import type { IntPoint, Path } from 'clipper-lib';
import type { Flag } from '../../../shared/math/scalar.ts';
import type { Vec3 } from '../../../shared/math/vec3.ts';
import type { QuadCorners, TileMeshBuilder } from '../../tiles/tile-geometry.ts';

/** ребро крыши и смотрит ли оно на глухую стену соседа */
type RoofEdge = [start: IntPoint, end: IntPoint, direction: number[], isFirewall: Flag | null | undefined];

/** скатная крыша с брандмауэрами, трубами и слуховыми окнами */
export function addPitchedRoof(
  mesh: TileMeshBuilder,
  roofPaths: Path[],
  buildingIndex: number,
  style: number,
  eaveY: number,
  roofRise: number,
  roofColor: number[],
  originX: number,
  originY: number,
  chimneyList: number[],
  dormerList: number[],
  firewallEdges: Flag[][] | null | undefined,
  firewallColor: number[],
) {
  const firstIndex = mesh.indices.length;
  const firstVertex = mesh.vertexCount;
  const roofArea = Math.abs(ClipperLib.Clipper.Area(roofPaths[0])) / clipperScale / clipperScale;
  const isTallMansard = style == 0 && !roofRise && eaveY > 12 && roofArea > 160 && hash01(buildingSeed(buildingIndex), 143) < 0.12;
  const pitch = roofRise
    ? Math.min(0.85, roofRise / 4.6)
    : style == 1
      ? 0.38
      : style == 6
        ? 0.5
        : 0.43 + hash01(buildingSeed(buildingIndex), 144) * 0.08;
  const profile = isTallMansard
    ? [
        [0.95, 2.1],
        [3.4, 3],
        [6, 3.6],
      ]
    : [2.3, 4.4, 6.6].map((inset) => [inset, Math.min(roofRise || 9, inset * pitch)]);
  const extensions: Path[] = [];
  const edges: RoofEdge[] = [];
  roofPaths.forEach((ring, ringIndex: number) => {
    const pointCount = ring.length;
    const edgeDirection = (i: number) => {
      const start = ring[(i + pointCount) % pointCount];
      const end = ring[(i + 1 + pointCount) % pointCount];
      const edgeLength = vectorLength(end.X - start.X, end.Y - start.Y) || 1;
      return [(end.X - start.X) / edgeLength, (end.Y - start.Y) / edgeLength];
    };
    const isFirewall = (i: number) => firewallEdges && firewallEdges[ringIndex] && firewallEdges[ringIndex][(i + pointCount) % pointCount];
    const reach = 900;
    const addExtension = (corners: number[][]) =>
      extensions.push(
        corners.map(([x, y]) => ({
          X: Math.round(x),
          Y: Math.round(y),
        })),
      );
    for (let i = 0; i < pointCount; i++) {
      const start = ring[i];
      const end = ring[(i + 1) % pointCount];
      const direction = edgeDirection(i);
      const outward = [direction[1], -direction[0]];
      const prevDirection = edgeDirection(i - 1);
      const nextDirection = edgeDirection(i + 1);
      edges.push([start, end, direction, isFirewall(i)]);
      if (!isFirewall(i)) {
        continue;
      }
      const startOut = !isFirewall(i - 1) && prevDirection[0] * outward[0] + prevDirection[1] * outward[1] > 0.6 ? prevDirection : outward;
      const endOut =
        !isFirewall(i + 1) && -(nextDirection[0] * outward[0] + nextDirection[1] * outward[1]) > 0.6
          ? [-nextDirection[0], -nextDirection[1]]
          : outward;
      const startInner = [start.X - outward[0] * 4, start.Y - outward[1] * 4];
      const endInner = [end.X - outward[0] * 4, end.Y - outward[1] * 4];
      addExtension([
        startInner,
        [start.X + startOut[0] * reach, start.Y + startOut[1] * reach],
        [end.X + endOut[0] * reach, end.Y + endOut[1] * reach],
        endInner,
      ]);
      if (isFirewall(i + 1) && direction[0] * nextDirection[1] - direction[1] * nextDirection[0] > 0.001) {
        const nextOut = [nextDirection[1], -nextDirection[0]];
        addExtension([
          endInner,
          [end.X + outward[0] * reach, end.Y + outward[1] * reach],
          [end.X + (outward[0] + nextOut[0]) * reach, end.Y + (outward[1] + nextOut[1]) * reach],
          [end.X + nextOut[0] * reach, end.Y + nextOut[1] * reach],
        ]);
      }
    }
  });
  const grownPaths = extensions.length ? clipPaths(1, roofPaths.concat(extensions), []) : roofPaths;
  let lowerPaths = roofPaths;
  let lowerRise = 0;
  let topPaths: Path[] | undefined;
  for (const [inset, rise] of profile) {
    const offsetPaths2 = offsetPaths(grownPaths, -inset, 0, 2);
    const insetPaths = (extensions.length ? clipPaths(0, offsetPaths2, roofPaths) : offsetPaths2).filter(
      (path) => Math.abs(ClipperLib.Clipper.Area(path)) > 15000,
    );
    if (!insetPaths.length) {
      break;
    }
    addRoofBand(mesh, lowerPaths, offsetPaths2, eaveY + lowerRise, eaveY + rise, roofColor, 3, 1);
    lowerPaths = topPaths = insetPaths;
    lowerRise = rise;
  }
  for (const polygon of clipToPolygons(1, lowerPaths, [])) {
    triangulatePolygon(mesh, polygon, (x: number, y: number) => mesh.addVertex(x, eaveY + lowerRise, -y, 3, 0, 1, 0, ...(roofColor as Vec3), x % 1000, y % 1000));
  }
  const endIndex = mesh.indices.length;
  const edgeUse = new Map<string, number[] | 0>();
  const pointKey = (vertex: number) => mesh.positions[vertex * 4] + ',' + mesh.positions[vertex * 4 + 2];
  const wallColor = firewallColor || [196, 182, 158];
  for (let i = firstVertex; i < mesh.vertexCount; i++) {
    mesh.colors[i * 4 + 3] = 240;
  }
  for (let i = firstIndex; i < endIndex; i += 3) {
    for (const [first, second, third] of [
      [0, 1, 2],
      [1, 2, 0],
      [2, 0, 1],
    ]) {
      const ia = mesh.indices.a[i + first];
      const ib = mesh.indices.a[i + second];
      const key = pointKey(ia) < pointKey(ib) ? pointKey(ia) + ' ' + pointKey(ib) : pointKey(ib) + ' ' + pointKey(ia);
      edgeUse.set(key, edgeUse.has(key) ? 0 : [ia, ib, mesh.indices.a[i + third]]);
    }
  }
  const firewalls = edges.filter((edge) => edge[3]);
  for (const openEdge of firewalls.length ? edgeUse.values() : []) {
    if (!openEdge) {
      continue;
    }
    const [pointA, pointB, pointC] = openEdge.map((vertex: number) => [
      mesh.positions[vertex * 4] / POSITION_SCALE,
      mesh.positions[vertex * 4 + 1] / POSITION_SCALE,
      mesh.positions[vertex * 4 + 2] / POSITION_SCALE,
    ]);
    if (
      Math.max(pointA[1], pointB[1]) < eaveY + 0.08 ||
      !firewalls.some(([start, end, direction]) =>
        [pointA, pointB].every((point) => {
          const dx = point[0] - start.X / clipperScale;
          const dy = -point[2] - start.Y / clipperScale;
          const along = dx * direction[0] + dy * direction[1];
          return (
            Math.abs(dx * direction[1] - dy * direction[0]) < 0.12 &&
            along > -0.2 &&
            along < vectorLength(end.X - start.X, end.Y - start.Y) / clipperScale + 0.2
          );
        }),
      )
    ) {
      continue;
    }
    const dx = pointB[0] - pointA[0];
    const dz = pointB[2] - pointA[2];
    const span = vectorLength(dx, dz);
    if (span < 0.05) {
      continue;
    }
    const side = (pointC[0] - pointA[0]) * dz - (pointC[2] - pointA[2]) * dx > 0 ? -1 : 1;
    const normal = [(dz / span) * side, 0, (-dx / span) * side];
    mesh.quad(
      ...(([
        [pointA, eaveY - 0.1],
        [pointB, eaveY - 0.1],
        [pointB, pointB[1]],
        [pointA, pointA[1]],
      ] as [number[], number][]).map(([point, y]) => mesh.addVertex(point[0], y, point[2], 9, ...(normal as Vec3), ...(wallColor as Vec3))) as QuadCorners),
    );
  }
  if (!dormerList || eaveY < 5) {
    return;
  }
  const roofHeightAt = (x: number, y: number) => {
    const z = -y;
    for (let i = firstIndex; i < endIndex; i += 3) {
      const ia = mesh.indices.a[i] * 4;
      const ib = mesh.indices.a[i + 1] * 4;
      const ic = mesh.indices.a[i + 2] * 4;
      const positions = mesh.positions;
      const ax = positions[ia] / POSITION_SCALE;
      const az = positions[ia + 2] / POSITION_SCALE;
      const bx = positions[ib] / POSITION_SCALE - ax;
      const bz = positions[ib + 2] / POSITION_SCALE - az;
      const cx = positions[ic] / POSITION_SCALE - ax;
      const cz = positions[ic + 2] / POSITION_SCALE - az;
      const det = bx * cz - bz * cx;
      if (Math.abs(det) < 0.00001) {
        continue;
      }
      const baryB = ((x - ax) * cz - (z - az) * cx) / det;
      const baryC = ((z - az) * bx - (x - ax) * bz) / det;
      if (baryB > -0.001 && baryC > -0.001 && baryB + baryC < 1.001) {
        return (
          (positions[ia + 1] + (positions[ib + 1] - positions[ia + 1]) * baryB + (positions[ic + 1] - positions[ia + 1]) * baryC) /
          POSITION_SCALE
        );
      }
    }
    return -99;
  };
  const occupied: number[][] = [];
  const isClear = (x: number, y: number, radius: number) => occupied.every((spot) => vectorLength(spot[0] - x, spot[1] - y) > radius);
  const placeChimney = (x: number, y: number, dirX: number, dirY: number, chimneyKind: number) => {
    const halfLength = chimneyKind == 1 ? 1.1 : 0.6;
    let lowest = 99;
    let highest = -99;
    for (const [along, across] of [
      [halfLength, 0.45],
      [-halfLength, 0.45],
      [halfLength, -0.45],
      [-halfLength, -0.45],
      [0, 0],
    ]) {
      const roofY = roofHeightAt(x + dirX * along - dirY * across, y + dirY * along + dirX * across);
      lowest = Math.min(lowest, roofY);
      highest = Math.max(highest, roofY);
    }
    if (!(lowest < 0 || highest - lowest > 1.2 || !isClear(x, y, 3))) {
      occupied.push([x, y]);
      chimneyList.push(x, lowest - 0.15, -y, chimneyKind + Math.atan2(dirY, dirX) / 20);
    }
  };
  let dormerCount = 0;
  const hasDormers = roofArea > 140 && style != 1 && eaveY > 8 ? 1 : 0;
  const maxDormers = isTallMansard ? 14 : 7;
  if (hasDormers) {
    edges.forEach(([start, end, direction, isFirewall], edgeIndex) => {
      const edgeLength = vectorLength(end.X - start.X, end.Y - start.Y) / clipperScale;
      if (isFirewall || edgeLength < (isTallMansard ? 6 : 11)) {
        return;
      }
      const slots = isTallMansard ? Math.floor(edgeLength / 2.8) : Math.min(4, (edgeLength / 9) | 0);
      const outX = direction[1];
      const outY = -direction[0];
      const setback = isTallMansard ? 0.3 : 1.5;
      for (let slot = 0; slot < slots && dormerCount < maxDormers; slot++) {
        if (!isTallMansard && hash01(buildingSeed(buildingIndex), edgeIndex * 10 + slot + 90) > 0.4) {
          continue;
        }
        const along = ((slot + 0.5) / slots) * edgeLength;
        const x = start.X / clipperScale + direction[0] * along - outX * setback;
        const y = start.Y / clipperScale + direction[1] * along - outY * setback;
        const roofY = roofHeightAt(x, y);
        let fits = roofY > 0;
        for (const [side, ahead, riseLimit] of [
          [0, 2.6, 1.05],
          [0.8, 1.5, 0.5],
          [-0.8, 1.5, 0.5],
        ]) {
          if (fits && roofHeightAt(x - outX * ahead + direction[0] * side, y - outY * ahead + direction[1] * side) < roofY + riseLimit) {
            fits = false;
          }
        }
        for (const side of [0.6, -0.6]) {
          if (fits && Math.abs(roofHeightAt(x + direction[0] * side, y + direction[1] * side) - roofY) > 0.3) {
            fits = false;
          }
        }
        if (!(!fits || !isClear(x, y, 2.4))) {
          occupied.push([x, y]);
          dormerList.push(x, roofY - 0.1, -y, Math.atan2(outX, -outY), 0);
          dormerCount++;
        }
      }
    });
  }
  if (chimneyList) {
    let chimneyBudget = Math.min(9, (1 + roofArea / 130) | 0);
    for (const [start, end, direction, isFirewall] of edges) {
      const edgeLength = vectorLength(end.X - start.X, end.Y - start.Y) / clipperScale;
      if (!(!isFirewall || edgeLength < 7 || chimneyBudget < 1)) {
        for (const t of edgeLength > 16 ? [0.3, 0.7] : [0.5]) {
          placeChimney(
            start.X / clipperScale + direction[0] * edgeLength * t - direction[1] * 0.75,
            start.Y / clipperScale + direction[1] * edgeLength * t + direction[0] * 0.75,
            direction[0],
            direction[1],
            1,
          );
          chimneyBudget--;
        }
      }
    }
    if (topPaths) {
      for (let i = 0; i < chimneyBudget; i++) {
        const path = topPaths[i % topPaths.length];
        const pointIndex = Math.floor(hash01(buildingSeed(buildingIndex), i + 20) * path.length);
        const start = path[pointIndex];
        const end = path[(pointIndex + 1) % path.length];
        const t = 0.15 + 0.7 * hash01(buildingSeed(buildingIndex), i + 50);
        const edgeLength = vectorLength(end.X - start.X, end.Y - start.Y) || 1;
        placeChimney(
          (start.X + (end.X - start.X) * t) / clipperScale,
          (start.Y + (end.Y - start.Y) * t) / clipperScale,
          (end.X - start.X) / edgeLength,
          (end.Y - start.Y) / edgeLength,
          (hash01(buildingSeed(buildingIndex), i + 80) * 3) | 0,
        );
      }
    }
  }
  if (style == 0 && topPaths && eaveY > 8 && hash01(buildingSeed(buildingIndex), 140) < 0.5) {
    const path = topPaths[0];
    const point = path[(hash01(buildingSeed(buildingIndex), 141) * path.length) | 0];
    const x = point.X / clipperScale;
    const y = point.Y / clipperScale;
    const roofY = roofHeightAt(x, y);
    if (roofY > 0 && isClear(x, y, 1.2)) {
      dormerList.push(x, roofY - 0.1, -y, hash01(buildingSeed(buildingIndex), 142) * 6.28, 1);
    }
  }
}
