import { vectorLength } from '../../../../shared/math/vector-length.ts';
import { buildingHits, ROADSIDE_PROBE_OFFSETS } from '../../ground-mask.ts';
import { hash01 } from '../../../../shared/city/grid.ts';
import type { MappedObjectParts } from '../../build-street-tile.ts';

/** остановка у края ближайшей дороги */
export function placeBusStop({ findNearestRoad, x, y, tile, addInstance }: Pick<MappedObjectParts, 'findNearestRoad' | 'x' | 'y' | 'tile' | 'addInstance'>) {
  const near = findNearestRoad(x, y, 30);
  if (!near) {
    return;
  }
  let dx = x - near.x;
  let dy = y - near.y;
  let awayLength = vectorLength(dx, dy);
  if (awayLength < 0.5) {
    dx = near.dy;
    dy = -near.dx;
    awayLength = 1;
  }
  dx /= awayLength;
  dy /= awayLength;
  const offset = near.r.w / 2 + 1.9;
  if (!buildingHits.hitsAtOffsets(tile, near.x + dx * offset, near.y + dy * offset, Math.atan2(-dx, dy), ROADSIDE_PROBE_OFFSETS)) {
    addInstance('stop', near.x + dx * offset, near.y + dy * offset, 0.15, Math.atan2(-dx, dy), 1, 1, 1, hash01(x, y));
  }
}
