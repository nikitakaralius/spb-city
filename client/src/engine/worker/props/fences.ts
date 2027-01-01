import { roadClear } from '../tiles/street.ts';
import { tileIndexAt } from '../../shared/city/grid.ts';
import { workerCityState } from '../tiles/worker-city.ts';
import { vectorLength } from '../../shared/math/vector-length.ts';
import { encodedFencesPacked } from './fences.data.ts';
import type { QuadCorners, TileMeshBuilder } from '../tiles/tile-geometry.ts';
import type { Vec3 } from '../../shared/math/vec3.ts';

const encodedFences = encodedFencesPacked;

const fenceCharCodes: Record<string, number> = {};

{
  let digit = 0;
  for (let code = 35; code < 127; code++) {
    const symbol = String.fromCharCode(code);
    if (!'\\`$"\'&<>'.includes(symbol)) {
      fenceCharCodes[symbol] = digit++;
    }
  }
}

let decodedFences: number[][] | null = null;

/** распаковывает строку оград в полилинии */
const decodeFences = () => {
  if (decodedFences) {
    return decodedFences;
  }
  decodedFences = [];
  const readPair = (pos: number) => fenceCharCodes[encodedFences[pos]] * 85 + fenceCharCodes[encodedFences[pos + 1]] - 3612;
  for (let offset = 0; offset < encodedFences.length;) {
    let header = readPair(offset);
    const height = readPair(offset + 2) / 10;
    let x = readPair(offset + 4) * 10;
    let y = readPair(offset + 6) * 10;
    const fence = [(header / 100) | 0, height];
    header %= 100;
    offset += 8;
    for (; header--; offset += 4) {
      x += readPair(offset);
      y += readPair(offset + 2);
      fence.push(x / 10, y / 10);
    }
    decodedFences.push(fence);
  }
  decodedFences = roadClear.fences(decodedFences, tileIndexAt, workerCityState.roadsByTileWorkerCity);
  return decodedFences;
};

/** цвет, вид узора, шаг столбов */
const fenceStyles: [color: number[], pattern: number, postSpacing: number][] = [
  [[24, 26, 26], 0, 2.4],
  [[52, 58, 56], 0, 2.6],
  [[150, 154, 150], 3, 3.4],
  [[46, 44, 38], 0, 7],
  [[26, 28, 28], 0, 4],
  [[92, 98, 96], 0, 3],
];

/** строит ограды плитки и отдаёт отрезки для столкновений */
export function buildFences(builder: TileMeshBuilder, originX: number, originY: number, tileSize: number, colliderSegments: number[]) {
  for (const fence of decodeFences()) {
    const [color, patternKind, postSpacing] = fenceStyles[fence[0]];
    const height = Math.min(3, fence[1]);
    const packedPattern = (height < 0.8 ? 1 : patternKind) * 64 + Math.round(height * 20);
    const plinthHeight = fence[0] > 1 && fence[0] < 5 ? (fence[0] == 2 || fence[0] == 3 ? 0.9 : 0.5) : 0;
    let runLength = 0;
    for (let i = 2; i < fence.length - 2; i += 2) {
      const startX = fence[i] - originX;
      const startY = fence[i + 1] - originY;
      const endX = fence[i + 2] - originX;
      const endY = fence[i + 3] - originY;
      const segmentLength = vectorLength(endX - startX, endY - startY);
      const midX = (startX + endX) / 2;
      const midY = (startY + endY) / 2;
      const startRun = runLength;
      runLength += segmentLength;
      if (segmentLength < 0.05 || midX < 0 || midY < 0 || midX >= tileSize || midY >= tileSize) {
        continue;
      }
      if (fence[1] > 0.4) {
        colliderSegments.push(fence[i], fence[i + 1], fence[i + 2], fence[i + 3], (plinthHeight || 0.05) + height);
      }
      const dirX = (endX - startX) / segmentLength;
      const dirY = (endY - startY) / segmentLength;
      const frontNormal = [dirY, 0, dirX];
      const backNormal = [-dirY, 0, -dirX];
      const baseHeight = plinthHeight || 0.05;
      const panelVertex = (x: number, y: number, z: number, normal: number[], u: number, v: number) => builder.addVertex(x, z, -y, 10, ...(normal as Vec3), ...(color as Vec3), u, v, packedPattern);
      const frontCorners: QuadCorners = [
        panelVertex(startX, startY, baseHeight, frontNormal, startRun, 0),
        panelVertex(endX, endY, baseHeight, frontNormal, runLength, 0),
        panelVertex(endX, endY, baseHeight + height, frontNormal, runLength, height),
        panelVertex(startX, startY, baseHeight + height, frontNormal, startRun, height),
      ];
      builder.quad(...frontCorners);
      const backCorners = [
        panelVertex(startX, startY, baseHeight, backNormal, startRun, 0),
        panelVertex(endX, endY, baseHeight, backNormal, runLength, 0),
        panelVertex(endX, endY, baseHeight + height, backNormal, runLength, height),
        panelVertex(startX, startY, baseHeight + height, backNormal, startRun, height),
      ];
      builder.quad(backCorners[1], backCorners[0], backCorners[3], backCorners[2]);
      const addPost = (along: number, halfLength: number, halfWidth: number, bottom: number, topZ: number, material: number, postColor: number[]) => {
        const corners = [
          [along - halfLength, -halfWidth],
          [along + halfLength, -halfWidth],
          [along + halfLength, halfWidth],
          [along - halfLength, halfWidth],
        ].map(([alongOffset, sideOffset]) => [
          startX + dirX * alongOffset - dirY * sideOffset,
          startY + dirY * alongOffset + dirX * sideOffset,
        ]);
        for (let side = 0; side < 4; side++) {
          const fromCorner = corners[side];
          const toCorner = corners[(side + 1) % 4];
          const edgeX = toCorner[0] - fromCorner[0];
          const edgeY = toCorner[1] - fromCorner[1];
          const edgeLength = vectorLength(edgeX, edgeY);
          const sideNormal = [edgeY / edgeLength, 0, edgeX / edgeLength];
          const sideVertex = (corner: number[], z: number, u: number) => builder.addVertex(corner[0], z, -corner[1], material, ...(sideNormal as Vec3), ...(postColor as Vec3), u, z);
          builder.quad(
            sideVertex(fromCorner, bottom, 0),
            sideVertex(toCorner, bottom, edgeLength),
            sideVertex(toCorner, topZ, edgeLength),
            sideVertex(fromCorner, topZ, 0),
          );
        }
        const capVertex = (corner: number[]) => builder.addVertex(corner[0], topZ, -corner[1], material, 0, 1, 0, ...(postColor as Vec3), corner[0], corner[1]);
        builder.quad(...(corners.map(capVertex) as QuadCorners));
      };
      if (plinthHeight) {
        addPost(segmentLength / 2, segmentLength / 2, 0.2, 0, plinthHeight, 2, [150, 128, 118]);
      }
      const spanCount = Math.max(1, Math.round(segmentLength / postSpacing));
      for (let k = i == 2 ? 0 : 1; k <= spanCount; k++) {
        const postAlong = (segmentLength * k) / spanCount;
        if (fence[0] == 2) {
          addPost(postAlong, 0.44, 0.44, 0, 1.1, 15, [206, 200, 184]);
          addPost(postAlong, 0.36, 0.36, 1.1, 2.9, 15, [164, 116, 66]);
          addPost(postAlong, 0.46, 0.46, 2.9, 3.4, 15, [216, 210, 194]);
          addPost(postAlong, 0.26, 0.26, 3.4, 3.9, 15, [206, 200, 184]);
        } else if (fence[0] == 3) {
          addPost(postAlong, 0.4, 0.4, 0, 3.3, 2, [160, 138, 126]);
          addPost(postAlong, 0.5, 0.5, 3.3, 3.55, 2, [160, 138, 126]);
          addPost(postAlong, 0.26, 0.26, 3.55, 4, 2, [160, 138, 126]);
        } else if (fence[0] == 4) {
          addPost(postAlong, 0.14, 0.14, 0, 4, 17, color);
          addPost(postAlong, 0.1, 0.1, 4, 4.4, 11, [226, 168, 62]);
        } else if (fence[0] == 5) {
          addPost(postAlong, 0.11, 0.11, 0, height + 0.15, 17, color);
          addPost(postAlong, 0.27, 0.13, 0.55, 1.1, 17, color);
        } else if (height > 0.8 || !(k & 1)) {
          addPost(postAlong, 0.035, 0.035, 0, height + 0.06, 17, color);
        }
      }
    }
  }
}
