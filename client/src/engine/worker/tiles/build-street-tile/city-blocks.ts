import { clipperScale, clipPaths, offsetPaths, clipToPolygons, triangulatePolygon } from '../../geometry/polygon-clipping.ts';
import { findRoadsideGaps } from '../ground-mask.ts';
import { vectorLength } from '../../../shared/math/vector-length.ts';
import type { Vec3 } from '../../../shared/math/vec3.ts';
import type { StreetTileParts } from '../build-street-tile.ts';

/** кварталы плитки: всё, что осталось между дорогами, без узких щелей */
export function cutCityBlocks({ tileUnits, roadPolygons, tile, originX, originY }: Pick<StreetTileParts, 'tileUnits' | 'roadPolygons' | 'tile' | 'originX' | 'originY'>) {
  const margin = 15 * clipperScale;
  const outerFrame = [
    [
      {
        X: -margin,
        Y: -margin,
      },
      {
        X: tileUnits + margin,
        Y: -margin,
      },
      {
        X: tileUnits + margin,
        Y: tileUnits + margin,
      },
      {
        X: -margin,
        Y: tileUnits + margin,
      },
    ],
  ];
  const roadUnion = roadPolygons.length ? clipPaths(1, roadPolygons, []) : [];
  let blocks = clipPaths(2, outerFrame, roadUnion);
  {
    const rawBlocks = blocks;
    const gaps = findRoadsideGaps(tile);
    blocks = offsetPaths(offsetPaths(blocks, -1.6, 0), 1.6, 0);
    if (gaps.length) {
      const gapPaths = offsetPaths(
        gaps.map((gap: number[]) =>
          [0, 2].map((k) => ({
            X: Math.round((gap[k] - originX) * clipperScale),
            Y: Math.round((gap[k + 1] - originY) * clipperScale),
          })),
        ),
        6,
        1,
      );
      blocks = clipPaths(1, blocks, offsetPaths(offsetPaths(clipPaths(0, rawBlocks, gapPaths), -0.5, 0), 0.5, 0));
    }
  }
  const tileSquare = [
    [
      {
        X: 0,
        Y: 0,
      },
      {
        X: tileUnits,
        Y: 0,
      },
      {
        X: tileUnits,
        Y: tileUnits,
      },
      {
        X: 0,
        Y: tileUnits,
      },
    ],
  ];
  blocks = clipPaths(0, blocks, tileSquare);
  return { blocks, tileSquare };
}

/** земля кварталов и бордюр по их краю */
export function addBlockGround({ blocks, pondPaths, tileUnits, ground }: Pick<StreetTileParts, 'blocks' | 'pondPaths' | 'tileUnits' | 'ground'>) {
  for (const island of clipToPolygons(2, blocks, pondPaths)) {
    {
      const outline = island.outer;
      let doubleArea = 0;
      let isOnBorder = 0;
      for (let i = 0; i < outline.length; i++) {
        const a = outline[i];
        const b = outline[(i + 1) % outline.length];
        doubleArea += a.X * b.Y - b.X * a.Y;
        if (a.X <= 2 || a.Y <= 2 || a.X >= tileUnits - 2 || a.Y >= tileUnits - 2) {
          isOnBorder = 1;
        }
      }
      if (!isOnBorder && Math.abs(doubleArea) < 14 * clipperScale * clipperScale) {
        continue;
      }
    }
    triangulatePolygon(ground, island, (x, y) => ground.addVertex(x, 0.15, -y, 1, 0, 1, 0, 128, 128, 128, x, y));
    for (const contour of [island.outer, ...island.holes]) {
      for (let i = 0; i < contour.length; i++) {
        const a = contour[i];
        const b = contour[(i + 1) % contour.length];
        if ((a.X == b.X && (a.X <= 2 || a.X >= tileUnits - 2)) || (a.Y == b.Y && (a.Y <= 2 || a.Y >= tileUnits - 2))) {
          continue;
        }
        const dx = (b.X - a.X) / clipperScale;
        const dy = (b.Y - a.Y) / clipperScale;
        const edgeLength = vectorLength(dx, dy);
        if (edgeLength < 0.02) {
          continue;
        }
        const normal: Vec3 = [dy / edgeLength, 0, dx / edgeLength];
        const curbColor: Vec3 = [158, 146, 140];
        const inward = [normal[0] * 0.3, -normal[2] * 0.3];
        ground.quad(
          ground.addVertex(a.X / clipperScale, 0, -a.Y / clipperScale, 2, ...normal, ...curbColor, 0, 0),
          ground.addVertex(b.X / clipperScale, 0, -b.Y / clipperScale, 2, ...normal, ...curbColor, edgeLength, 0),
          ground.addVertex(b.X / clipperScale, 0.15, -b.Y / clipperScale, 2, ...normal, ...curbColor, edgeLength, 0.15),
          ground.addVertex(a.X / clipperScale, 0.15, -a.Y / clipperScale, 2, ...normal, ...curbColor, 0, 0.15),
        );
        ground.quad(
          ground.addVertex(a.X / clipperScale, 0.16, -a.Y / clipperScale, 2, 0, 1, 0, ...curbColor, 0, 0),
          ground.addVertex(b.X / clipperScale, 0.16, -b.Y / clipperScale, 2, 0, 1, 0, ...curbColor, edgeLength, 0),
          ground.addVertex(
            b.X / clipperScale - inward[0],
            0.16,
            -(b.Y / clipperScale - inward[1]),
            2,
            0,
            1,
            0,
            ...curbColor,
            edgeLength,
            0.2,
          ),
          ground.addVertex(a.X / clipperScale - inward[0], 0.16, -(a.Y / clipperScale - inward[1]), 2, 0, 1, 0, ...curbColor, 0, 0.2),
        );
      }
    }
  }
}

/** нижний слой асфальта под всей плиткой, кроме воды */
export function addRoadwayGround({ ponds, tileSquare, pondPaths, ground }: Pick<StreetTileParts, 'ponds' | 'tileSquare' | 'pondPaths' | 'ground'>) {
  for (const polygon of ponds.length
    ? clipToPolygons(2, tileSquare, pondPaths)
    : [
        {
          outer: tileSquare[0],
          holes: [],
        },
      ]) {
    triangulatePolygon(ground, polygon, (x, y) => ground.addVertex(x, 0, -y, 0, 0, 1, 0, 70, 71, 74, x, y));
  }
}
