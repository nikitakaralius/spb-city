import { roadArt } from '../street.ts';
import { SKIPPED_BRIDGES } from '../exclusions.ts';
import { workerCityState } from '../worker-city.ts';
import { vectorLength } from '../../../shared/math/vector-length.ts';
import type { StreetTileParts } from '../build-street-tile.ts';

/** полосы по правилам дороги, null если правил нет */
type LaneLayout = Exclude<ReturnType<typeof roadArt.layout>, false>;

/** разметка дорог, рельсы трамвая и железная дорога */
export function addRoadSurfaces({ roads, addRoadRibbon, tramLines, tile }: Pick<StreetTileParts, 'roads' | 'addRoadRibbon' | 'tramLines' | 'tile'>) {
  for (const road of roads) {
    if ((road.roadClass > 4 && !(road.rules?.forward != null && road.laneCount > 1)) || road.w < 4.5 || SKIPPED_BRIDGES.has(workerCityState.workerCity.nameSkip[road.nameIndex])) {
      continue;
    }
    const layout = roadArt.layout(road);
    const laneCount = (layout as LaneLayout)?.lanes ?? (road.roadClass > 3 || road.w < 6.5 ? 1 : road.laneCount || Math.max(road.isOneWay ? 1 : 2, Math.round(road.w / 3.5)));
    let leftShared = 0;
    let rightShared = 0;
    let totalLength = 0;
    for (let i = 0; i < road.points.length - 2; i += 2) {
      const path = road.points;
      const dx = path[i + 2] - path[i];
      const dy = path[i + 3] - path[i + 1];
      const segmentLength = vectorLength(dx, dy);
      if (segmentLength < 6) {
        continue;
      }
      const midX = path[i] + dx / 2;
      const midY = path[i + 1] + dy / 2;
      const sideOffset = road.w / 2 + 0.7;
      const isOnOtherRoad = (x: number, y: number) =>
        roads.some((other) => {
          if (other === road || other.roadClass > 4 || other.roadClass < 1) {
            return false;
          }
          const path = other.points;
          for (let i = 0; i < path.length - 2; i += 2) {
            const dx = path[i + 2] - path[i];
            const dy = path[i + 3] - path[i + 1];
            const lengthSq = dx * dx + dy * dy || 1;
            const t = Math.max(0, Math.min(1, ((x - path[i]) * dx + (y - path[i + 1]) * dy) / lengthSq));
            const ex = path[i] + dx * t - x;
            const ey = path[i + 1] + dy * t - y;
            if (ex * ex + ey * ey < (other.w * other.w) / 4) {
              return true;
            }
          }
          return false;
        });
      totalLength += segmentLength;
      if (isOnOtherRoad(midX - (dy / segmentLength) * sideOffset, midY + (dx / segmentLength) * sideOffset)) {
        leftShared += segmentLength;
      }
      if (isOnOtherRoad(midX + (dy / segmentLength) * sideOffset, midY - (dx / segmentLength) * sideOffset)) {
        rightShared += segmentLength;
      }
    }
    addRoadRibbon(
      road.points,
      road.z,
      road.w,
      5,
      [
        laneCount * 10 + roadArt.dividerMode(road),
        ((layout as LaneLayout)?.bits || 0) + (road.isOneWay && !((layout as NonNullable<LaneLayout>)?.bits & 15) ? 128 : 0) + (leftShared > totalLength * 0.5 ? 64 : 0) + (rightShared > totalLength * 0.5 ? 32 : 0),
        Math.min(255, Math.round(road.w * 8)),
      ],
      road.z ? 0.1 : 0.05,
      road.w * 0.5 + 6,
      road.isBridge ? road.peakHeight : 9,
    );
  }
  for (const [path, heights] of tramLines) {
    addRoadRibbon(path, heights, 2.5, 7, [120, 116, 110], 0.05, 0, heights ? Math.max(...(heights as Float32Array)) : 0);
  }
  for (const footpath of workerCityState.railwaysByTile.get(tile) || []) {
    addRoadRibbon(footpath, null, 3.2, 13, [110, 100, 92], 0.2, 0);
  }
}
