import { voLayer } from '../../facades/layer.ts';
import { vectorLength } from '../../../shared/math/vector-length.ts';
import { hash01 } from '../../../shared/city/grid.ts';
import { buildingSeed } from '../../geometry/buildings/kit.ts';
import { buildingRings } from '../tile-geometry.ts';
import { streetFrontKind } from '../../geometry/buildings.ts';
import type { StreetTileParts } from '../build-street-tile.ts';

/** сосульки под карнизом старых домов, лежат в сетке снега */
export function addIcicles({ first, originX, originY, buildings, tile, segments, snowMesh }: Pick<StreetTileParts, 'first' | 'originX' | 'originY' | 'buildings' | 'tile' | 'segments' | 'snowMesh'>) {
  if (first >= 0 && vectorLength(originX + 250, originY + 250) < 5400) {
    for (let buildingIndex = first; buildingIndex < first + buildings.countInTile[tile]; buildingIndex++) {
      const height = buildings.heightQuarters[buildingIndex] / 4;
      if (
        buildings.style[buildingIndex] > 1 ||
        buildings.baseHeightQuarters[buildingIndex] > 9 ||
        buildings.flags[buildingIndex] & 1 ||
        height < 6 ||
        height > 30 ||
        hash01(buildingSeed(buildingIndex), 88) > 0.7
      ) {
        continue;
      }
      const outline = buildingRings(buildingIndex)[0];
      const pointCount = outline.length;
      for (let i = 0; i < pointCount; i += 2) {
        const next = (i + 2) % pointCount;
        const edgeLength = vectorLength(outline[next] - outline[i], outline[next + 1] - outline[i + 1]);
        if (edgeLength < 5 || (voLayer && voLayer.owner(buildings, buildingIndex, outline, i)) || !streetFrontKind(outline, i, segments)) {
          continue;
        }
        const dirX = (outline[next] - outline[i]) / edgeLength;
        const dirY = (outline[next + 1] - outline[i + 1]) / edgeLength;
        const snowVertex = (along: number, y: number, texV: number) =>
          snowMesh.addVertex(
            outline[i] + dirX * along + dirY * 0.46 - originX,
            y,
            -(outline[i + 1] + dirY * along - dirX * 0.46 - originY),
            31,
            dirY,
            0,
            dirX,
            255,
            255,
            255,
            along,
            texV,
          );
        const lowStart = snowVertex(0.4, height - 1.22, 0.95);
        const lowEnd = snowVertex(edgeLength - 0.4, height - 1.22, 0.95);
        const highEnd = snowVertex(edgeLength - 0.4, height - 0.27, 0);
        const highStart = snowVertex(0.4, height - 0.27, 0);
        snowMesh.quad(lowStart, lowEnd, highEnd, highStart);
      }
    }
  }
}
