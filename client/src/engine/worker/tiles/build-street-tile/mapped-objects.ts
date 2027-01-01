import { placeBusStop } from './mapped-objects/roadside-objects.ts';
import { placeMetroEntrance } from './mapped-objects/metro-entrances.ts';
import { workerCityState } from '../worker-city.ts';
import { YARD_CLEARINGS } from '../exclusions.ts';
import { vectorLength } from '../../../shared/math/vector-length.ts';
import { isInSummerGarden } from '../../landmarks/central-sights.ts';
import { buildingHits } from '../ground-mask.ts';
import { hash01 } from '../../../shared/city/grid.ts';
import type { StreetTileParts } from '../build-street-tile.ts';

/** объекты с карты: знаки переходов, остановки, метро, памятники */
export function placeMappedObjects({ tile, isInTile, findNearestRoad, addInstance, buildings, instances, isOnRoad, originX, originY }: Pick<StreetTileParts, 'tile' | 'isInTile' | 'findNearestRoad' | 'addInstance' | 'buildings' | 'instances' | 'isOnRoad' | 'originX' | 'originY'>) {
  for (const node of workerCityState.pointsByTile.get(tile) || []) {
    const [nodeType, x, y] = node;
    if (
      !(
        !nodeType ||
        !isInTile(x, y) ||
        YARD_CLEARINGS.some((circle) => vectorLength(x - circle[0], y - circle[1]) < circle[2]) ||
        (nodeType > 4 && (isInSummerGarden(x, y) || buildingHits.hitsSquare(tile, x, y, nodeType == 5 ? 1.6 : 0.6)))
      ) &&
      nodeType != 1
    ) {
      if (nodeType == 2) {
        placeBusStop({ findNearestRoad, x, y, tile, addInstance });
      } else if (nodeType == 4) {
        placeMetroEntrance({ x, y, findNearestRoad, tile, buildings, instances, isOnRoad, originX, originY, addInstance });
      } else if (nodeType >= 5) {
        const near = findNearestRoad(x, y, 70);
        addInstance(
          nodeType == 5 ? 'stat' : 'bust',
          x,
          y,
          0.1,
          near && near.distance > 1 ? Math.atan2(near.x - x, -(near.y - y)) : 0,
          1,
          1,
          1,
          hash01(x, y),
        );
      }
    }
  }
}
