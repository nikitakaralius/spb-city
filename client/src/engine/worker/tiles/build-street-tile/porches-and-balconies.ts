import { voLayer, voFit } from '../../facades/layer.ts';
import {
  facadeEntranceSpots,
  pickMainFacadeEdge,
  facadeGrid,
  isBalconyBay,
  isInsideNeighbour,
  isRareFacade,
  pickBayWindows,
  hasPortico,
} from '../../geometry/facades.ts';
import { buildingHits, ENTRANCE_PROBE_OFFSETS } from '../ground-mask.ts';
import { facadeKindOf, ringOrientedBox } from '../../geometry/buildings/add-building-roof.ts';
import { buildingRings } from '../tile-geometry.ts';
import { hash01 } from '../../../shared/city/grid.ts';
import { buildingSeed } from '../../geometry/buildings/kit.ts';
import { vectorLength } from '../../../shared/math/vector-length.ts';
import {
  makeNeighbourHeightProbe,
  findTurretCorner,
  streetFrontKind,
  isEdgeBlocked,
  CORNER_TURRET_MARGIN,
} from '../../geometry/buildings.ts';
import { workerCityState } from '../worker-city.ts';
import type { StreetTileParts } from '../build-street-tile.ts';

/** дом вдобавок к частям плитки */
interface FacadeHouseParts extends StreetTileParts {
  buildingIndex: number;
  height: number;
  style: number;
}

/** крыльца и балконы домов плитки */
export function placePorchesAndBalconies({ busy, first, buildings, tile, segments, addInstance }: Pick<StreetTileParts, 'busy' | 'first' | 'buildings' | 'tile' | 'segments' | 'addInstance'>) {
  if (first >= 0) {
    for (let buildingIndex = first; buildingIndex < first + buildings.countInTile[tile]; buildingIndex++) {
      const style = buildings.style[buildingIndex];
      const height = (buildings.heightQuarters[buildingIndex] - buildings.baseHeightQuarters[buildingIndex]) / 4;
      if (style == 2 || style == 8) {
        placeModernPorchesAndBalconies({ buildingIndex, segments, tile, addInstance, buildings, height, style });
        continue;
      }
      if (
        (style != 0 && style != 1) ||
        isRareFacade(style, height, hash01(buildingSeed(buildingIndex), 1)) ||
        buildings.baseHeightQuarters[buildingIndex] > 9 ||
        buildings.flags[buildingIndex] & 1 ||
        height < 9 ||
        (buildings.wallColorIndex[buildingIndex] && style == 0 && hash01(buildingSeed(buildingIndex), 42) < 0.5) ||
        hash01(buildingSeed(buildingIndex), 41) > (style ? 0.75 : 0.62)
      ) {
        continue;
      }
      placeOldHouseBalconies({ busy, buildings, buildingIndex, height, segments, style, addInstance });
    }
  }
}

/** убирает крыльца, попавшие под поднятую дорогу */
export function removePorchesUnderRoads({ tile, instances, originX, originY }: Pick<StreetTileParts, 'tile' | 'instances' | 'originX' | 'originY'>) {
  for (const road of workerCityState.roadsByTileWorkerCity.get(tile) || []) {
    if (road.z) {
      for (let i = 0; i < road.points.length - 2; i += 2) {
        if (Math.max(road.z[i / 2], road.z[i / 2 + 1]) > 0.6) {
          for (let k = instances.porch.length - 8; k >= 0; k -= 8) {
            const x = instances.porch[k] + originX - road.points[i];
            const y = originY - instances.porch[k + 2] - road.points[i + 1];
            const dx = road.points[i + 2] - road.points[i];
            const dy = road.points[i + 3] - road.points[i + 1];
            const t = Math.max(0, Math.min(1, (x * dx + y * dy) / (dx * dx + dy * dy + 0.000001)));
            if (vectorLength(x - dx * t, y - dy * t) < road.w / 2 + 1.2) {
              instances.porch.splice(k, 8);
            }
          }
        }
      }
    }
  }
}

/** подъезды и балконы панельного или кирпичного дома */
function placeModernPorchesAndBalconies({ buildingIndex, segments, tile, addInstance, buildings, height, style }: Pick<FacadeHouseParts, 'buildingIndex' | 'segments' | 'tile' | 'addInstance' | 'buildings' | 'height' | 'style'>) {
  for (const entrance of facadeEntranceSpots(buildingIndex, segments)) {
    if (!buildingHits.hitsAtOffsets(tile, entrance[0], entrance[1], Math.atan2(entrance[3], entrance[2]), ENTRANCE_PROBE_OFFSETS)) {
      addInstance('porch', entrance[0], entrance[1], 0.15, Math.atan2(entrance[3], entrance[2]), 1, 1, 1, entrance[4]);
    }
  }
  const facadeKind = facadeKindOf(buildingIndex);
  if ((facadeKind == 1 || facadeKind == 2) && buildings.baseHeightQuarters[buildingIndex] < 4 && !(buildings.flags[buildingIndex] & 1)) {
    const outline = buildingRings(buildingIndex)[0];
    const pointCount = outline.length;
    const mainEdge = pickMainFacadeEdge(buildingIndex, outline, segments);
    const mainAxis = ringOrientedBox(outline);
    const roll = hash01(buildingSeed(buildingIndex), 1);
    if (roll > 0.1) {
      for (let i = 0; i < pointCount; i += 2) {
        const next = (i + 2) % pointCount;
        const edgeLength = vectorLength(outline[next] - outline[i], outline[next + 1] - outline[i + 1]);
        if (edgeLength < 14) {
          continue;
        }
        const dirX = (outline[next] - outline[i]) / edgeLength;
        const dirY = (outline[next + 1] - outline[i + 1]) / edgeLength;
        if (i != mainEdge && edgeLength < 19 && Math.abs(dirX * mainAxis[0] + dirY * mainAxis[1]) < 0.4) {
          continue;
        }
        const grid = facadeGrid(edgeLength, height, style, roll, facadeKind);
        for (let bay = 1; bay < grid.bayCount - 1; bay++) {
          if (!isBalconyBay(bay, i == mainEdge, grid.bayCount)) {
            continue;
          }
          const x = outline[i] + dirX * (bay + 0.5) * grid.bayWidth;
          const y = outline[i + 1] + dirY * (bay + 0.5) * grid.bayWidth;
          if (!isInsideNeighbour(tile, buildingIndex, x + dirY * 1.5, y - dirX * 1.5, grid.firstFloorY + grid.floorHeight, buildings.heightQuarters[buildingIndex] / 4)) {
            for (let floor = 1; floor < grid.floorCount; floor++) {
              const roll = hash01(buildingIndex * 7 + bay, i * 9 + floor);
              addInstance(
                roll < 0.42 ? 'glazedBalcony' : 'panelBalcony',
                x,
                y,
                grid.firstFloorY + floor * grid.floorHeight,
                Math.atan2(dirY, dirX),
                Math.min(2.9, grid.bayWidth - 0.12),
                1,
                1,
                roll < 0.42 ? roll / 0.42 : (roll - 0.42) / 0.58,
              );
            }
          }
        }
      }
    }
  }
}

/** балконы дореволюционного или сталинского дома: по оси, по краям или на одном случайном окне */
function placeOldHouseBalconies({ busy, buildings, buildingIndex, height, segments, style, addInstance }: Pick<FacadeHouseParts, 'busy' | 'buildings' | 'buildingIndex' | 'height' | 'segments' | 'style' | 'addInstance'>) {
  const outline = buildingRings(buildingIndex)[0];
  const pointCount = outline.length;
  const roll = hash01(buildingSeed(buildingIndex), 1);
  const isWallBlocked = makeNeighbourHeightProbe(buildingIndex);
  const turretEdge = findTurretCorner(buildingIndex, outline, height, segments, isWallBlocked);
  for (let i = 0; i < pointCount; i += 2) {
    const next = (i + 2) % pointCount;
    const ax = outline[i];
    const ay = outline[i + 1];
    const edgeLength = vectorLength(outline[next] - ax, outline[next + 1] - ay);
    if (edgeLength < 6) {
      continue;
    }
    const dirX = (outline[next] - ax) / edgeLength;
    const dirY = (outline[next + 1] - ay) / edgeLength;
    const nx = dirY;
    const ny = -dirX;
    const owned = voLayer && voLayer.owner(buildings, buildingIndex, outline, i);
    if ((owned && !owned.house.fit) || !streetFrontKind(outline, i, segments) || isEdgeBlocked(isWallBlocked, outline, i)) {
      continue;
    }
    const grid = facadeGrid(edgeLength, height, style, roll);
    const bayWindows = pickBayWindows(buildingIndex, i, edgeLength, height, style, outline, isWallBlocked);
    const from = turretEdge >= 0 && i == (turretEdge + 2) % pointCount ? CORNER_TURRET_MARGIN + 0.3 : 0.3;
    const to = edgeLength - (i == turretEdge ? CORNER_TURRET_MARGIN + 0.3 : 0.3);
    const patternRoll = hash01(buildingSeed(buildingIndex), 43);
    const columns: number[][] = [];
    if (bayWindows.length) {
      if (bayWindows.length == 1 && grid.bayCount > 6) {
        columns.push([1.5, 1], [grid.bayCount - 1.5, 1]);
      }
    } else if (patternRoll < 0.4) {
      columns.push(grid.bayCount % 2 ? [grid.bayCount / 2, 1] : [grid.bayCount / 2, 2]);
    } else if (patternRoll < 0.75 && grid.bayCount >= 5) {
      columns.push([1.5, 1], [grid.bayCount - 1.5, 1]);
    } else if (grid.bayCount >= 7) {
      columns.push([grid.bayCount % 2 ? grid.bayCount / 2 : grid.bayCount / 2 - 0.5, 1], [1.5, 1], [grid.bayCount - 1.5, 1]);
    } else {
      columns.push([0.5 + ((hash01(buildingSeed(buildingIndex), 44) * grid.bayCount) | 0), 1]);
    }
    for (let floor = 1; floor < grid.floorCount - (grid.floorCount > 4 ? 1 : 0) && !(floor > 1 && hash01(buildingSeed(buildingIndex), 45) < 0.4); floor++) {
      for (const [column, bays] of columns) {
        const center = column * grid.bayWidth;
        const balconyWidth = bays == 2 ? grid.bayWidth + 1.7 : 1.9;
        if (!(
          (bays == 2 && floor > 1 && !bayWindows.length && hasPortico(buildingIndex, style, edgeLength, grid)) ||
          center - balconyWidth / 2 < from ||
          center + balconyWidth / 2 > to ||
          bayWindows.some(
            (bayWindow) => center + balconyWidth / 2 > bayWindow[0] - 0.2 && center - balconyWidth / 2 < bayWindow[0] + bayWindow[1] + 0.2,
          ) ||
          [-0.5, 0.5].some((side) =>
            isWallBlocked(ax + dirX * (center + balconyWidth * side) + nx * 0.8, ay + dirY * (center + balconyWidth * side) + ny * 0.8),
          )
        )) {
          if (owned) voFit(busy, owned, [ax, ay], center, floor, 'ironBalcony', balconyWidth,
            (x: number, y: number, h: number, width: number) => addInstance('ironBalcony', x, y, h, Math.atan2(nx, -ny), width, 1, 1, roll));
          else addInstance(
            'ironBalcony',
            ax + dirX * center,
            ay + dirY * center,
            grid.firstFloorY + floor * grid.floorHeight + 0.62,
            Math.atan2(nx, -ny),
            balconyWidth,
            1,
            1,
            roll,
          );
        }
      }
    }
  }
}
