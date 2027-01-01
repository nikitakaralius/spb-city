import { vectorLength } from '../../shared/math/vector-length.ts';
import { bridgeRampFootprint } from '../../shared/landmarks/nevsky-bridge.ts';
import { CITY_MIN_X, CITY_MIN_Y, TILE_COLUMNS, TILE_SIZE, hash01, tileIndexAt } from '../../shared/city/grid.ts';
import { tileTouchesBridgeApproach } from '../landmarks/nevsky-bridge.ts';
import { createYardFinder, drawYardsOnMap } from '../places/courtyards.ts';
import { drawSummerGardenMask, overlapsSummerGarden } from '../landmarks/central-sights.ts';
import { isSleepingDistrict, listParkingSpots } from './district-helpers.ts';
import { constructionBounds } from '../landmarks/city-landmarks/add-new-metro-sites.ts';
import { workerCityState } from './worker-city.ts';
import { buildingRings, roadSegmentsAt } from './tile-geometry.ts';
import { facadeKindOf } from '../geometry/buildings/add-building-roof.ts';
import { isNearPath } from '../geometry/roads.ts';
import { describeCanopy, facadeEntranceSpots, ringMetrics } from '../geometry/facades.ts';
import { indexSegments } from '../props/street-lamps.ts';
import { MASK_CLEARINGS, TREE_CLEARINGS, YARD_CLEARINGS } from './exclusions.ts';
import type { GreenPolygon } from '../../shared/city/decode/map-layers.ts';

const canvasesBySize: Record<number, OffscreenCanvasRenderingContext2D> = {};

export const scratchContext = (size: number) => {
  const context =
    canvasesBySize[size] ||
    (canvasesBySize[size] = new OffscreenCanvas(size, size).getContext('2d', {
      willReadFrequently: true,
    })!);
  if (context.canvas.width < size) {
    context.canvas.width = context.canvas.height = size;
  }
  context.setTransform(1, 0, 0, 1, 0, 0);
  context.globalAlpha = 1;
  context.clearRect(0, 0, size, size);
  return context;
};

export const shrinkCanvas = (context: OffscreenCanvasRenderingContext2D) => {
  context.canvas.width = context.canvas.height = 1;
};

const MASK_CUTOUTS = [
  [317, -10675, 365, -10626],
  [319, -10754, 363, -10675],
];

const roadsideGapsByTile = new Map<number, number[][]>();

/** участки линий, зажатые между двумя параллельными проезжими частями */
export const findRoadsideGaps = (tile: number) => {
  let gaps = roadsideGapsByTile.get(tile);
  if (gaps) {
    return gaps;
  }
  if (roadsideGapsByTile.size > 40) {
    roadsideGapsByTile.clear();
  }
  roadsideGapsByTile.set(tile, (gaps = []));
  const lanes = [];
  for (const road of workerCityState.roadsByTileWorkerCity.get(tile) || []) {
    if (road.roadClass < 1 || road.roadClass > 3) {
      continue;
    }
    const points = road.points;
    for (let i = 0; i < points.length - 2; i += 2) {
      lanes.push([points[i], points[i + 1], points[i + 2] - points[i], points[i + 3] - points[i + 1], road.w / 2]);
    }
  }
  if (lanes.length) {
    for (const line of workerCityState.tramTracksByTile.get(tile) || []) {
      for (let i = 0; i < line.length - 2; i += 2) {
        const segmentLength = vectorLength(line[i + 2] - line[i], line[i + 3] - line[i + 1]);
        const pieces = Math.ceil(segmentLength / 20);
        if (segmentLength < 1) {
          continue;
        }
        const dirX = (line[i + 2] - line[i]) / segmentLength;
        const dirY = (line[i + 3] - line[i + 1]) / segmentLength;
        for (let k = 0; k < pieces; k++) {
          const from = (segmentLength * k) / pieces;
          const to = (segmentLength * (k + 1)) / pieces;
          const midX = line[i] + (dirX * (from + to)) / 2;
          const midY = line[i + 1] + (dirY * (from + to)) / 2;
          const clearance = [99, 99];
          for (const lane of lanes) {
            const lengthSq = lane[2] * lane[2] + lane[3] * lane[3] || 1;
            const t = ((midX - lane[0]) * lane[2] + (midY - lane[1]) * lane[3]) / lengthSq;
            if (t < 0 || t > 1) {
              continue;
            }
            const offX = lane[0] + lane[2] * t - midX;
            const offY = lane[1] + lane[3] * t - midY;
            const distance = vectorLength(offX, offY) - lane[4];
            if (distance < 1.6) {
              clearance[0] = 0;
              break;
            }
            const side = -offX * dirY + offY * dirX > 0 ? 1 : 0;
            if (Math.abs(lane[2] * dirX + lane[3] * dirY) / Math.sqrt(lengthSq) > 0.94 && distance < clearance[side]) {
              clearance[side] = distance;
            }
          }
          if (clearance[0] && clearance[0] < 14 && clearance[1] < 14) {
            gaps.push([
              line[i] + dirX * from,
              line[i + 1] + dirY * from,
              line[i] + dirX * to,
              line[i + 1] + dirY * to,
              Math.min(clearance[0], clearance[1]),
            ]);
          }
        }
      }
    }
  }
  return gaps;
};

export const ringArea = (ring: ArrayLike<number>) => {
  let doubleArea = 0;
  for (let i = 0; i < ring.length; i += 2) {
    const j = (i + 2) % ring.length;
    doubleArea += ring[i] * ring[j + 1] - ring[j] * ring[i + 1];
  }
  return Math.abs(doubleArea / 2);
};

const isPointInRing = (ring: ArrayLike<number>, x: number, y: number) => {
  let inside = false;
  for (let i = 0, j = ring.length - 2; i < ring.length; j = i, i += 2) {
    if (ring[i + 1] > y != ring[j + 1] > y && x < ((ring[j] - ring[i]) * (y - ring[i + 1])) / (ring[j + 1] - ring[i + 1]) + ring[i]) {
      inside = !inside;
    }
  }
  return inside;
};

const hasNestedArea = (areas: GreenPolygon[], area: GreenPolygon) =>
  areas.some((other) => {
    if (other === area || other.kind != 5 || other.hole) {
      return false;
    }
    let centerX = 0;
    let centerY = 0;
    const pointCount = other.outline.length / 2;
    for (let i = 0; i < pointCount; i++) {
      centerX += other.outline[i * 2] / pointCount;
      centerY += other.outline[i * 2 + 1] / pointCount;
    }
    const outerArea = ringArea(area.outline);
    return (
      isPointInRing(area.outline, centerX, centerY) &&
      ringArea(other.outline) < outerArea * 0.85 &&
      ringArea(other.outline) > outerArea * 0.1
    );
  });

export const hasNestedAreaAcrossTiles = (tile: number, area: GreenPolygon) =>
  hasNestedArea(workerCityState.workerCity.greensByTile.get(tile) || [], area) ||
  [1, -1, TILE_COLUMNS, -TILE_COLUMNS].some((offset) => {
    const areas = workerCityState.workerCity.greensByTile.get(tile + offset) || [];
    return areas.some((other) => {
      if (other.kind != 5 || other.hole) {
        return false;
      }
      let shared = 0;
      for (let i = 0; i < area.outline.length; i += 2) {
        for (let j = 0; j < other.outline.length; j += 2) {
          if (Math.abs(area.outline[i] - other.outline[j]) + Math.abs(area.outline[i + 1] - other.outline[j + 1]) < 1.2) {
            shared++;
            break;
          }
        }
      }
      return shared > 1 && hasNestedArea(areas, other);
    });
  });

export const stripLiftAt = (x: number, y: number) => (x > -335 && x < 20 && Math.abs((x + 335) * 0.578 - (y - 138) * 0.816) < 16 ? 0.058 : 0);

/** рисует цветами маску поверхности земли плитки */
export function paintGroundMask(tile: number, size: number, isDetailed: boolean, originX: number, originY: number) {
  const context = scratchContext(size);
  const scale = size / TILE_SIZE;
  const isOutskirts = vectorLength(originX + 250, originY + 250) > 4600;
  context.setTransform(scale, 0, 0, -scale, -originX * scale, (originY + TILE_SIZE) * scale);
  context.fillStyle = isOutskirts ? 'rgb(210,0,0)' : 'rgb(0,0,0)';
  context.fillRect(originX, originY, TILE_SIZE, TILE_SIZE);
  context.lineJoin = 'round';
  context.lineCap = 'round';
  const tracePath = (points: ArrayLike<number>) => {
    context.moveTo(points[0], points[1]);
    for (let i = 2; i < points.length; i += 2) {
      context.lineTo(points[i], points[i + 1]);
    }
  };
  const roads = (workerCityState.roadsByTileWorkerCity.get(tile) || []).filter((road) => road.roadClass < 6);
  if (isOutskirts) {
    context.strokeStyle = 'rgb(0,0,0)';
    for (const road of roads) {
      if (road.roadClass && road.roadClass < 5) {
        context.lineWidth = road.w + 5.5;
        context.beginPath();
        tracePath(road.points);
        context.stroke();
      }
    }
  }
  if (!isOutskirts) {
    context.fillStyle = 'rgb(0,255,0)';
    context.fillRect(originX, originY, TILE_SIZE, TILE_SIZE);
    context.strokeStyle = 'rgb(0,0,0)';
    for (const road of roads) {
      if (road.roadClass && !(road.roadClass > 4)) {
        context.lineWidth = road.w + (road.roadClass < 4 ? 30 : 15);
        context.beginPath();
        tracePath(road.points);
        context.stroke();
      }
    }
    for (const clearing of MASK_CLEARINGS) {
      context.fillStyle = 'rgb(0,0,0)';
      context.beginPath();
      context.arc(clearing[0], clearing[1], clearing[2], 0, 7);
      context.fill();
    }
  }
  if (!isOutskirts) {
    drawYardsOnMap(context, tileYardPlots(tile, originX, originY), 'rgb(255,0,0)', 'rgb(0,0,255)');
  }
  const bigLots = (workerCityState.areasByTile.get(tile) || []).filter((lot) => lot.kind == 3);
  if (bigLots.length) {
    const outlines = [];
    for (let row = -1; row < 2; row++) {
      for (let col = -1; col < 2; col++) {
        const tileIndex = tileIndexAt(originX + 250 + col * TILE_SIZE, originY + 250 + row * TILE_SIZE);
        const first = workerCityState.workerCity.buildings.firstInTile[tileIndex];
        if (first >= 0) {
          for (let i = first; i < first + workerCityState.workerCity.buildings.countInTile[tileIndex]; i++) {
            if (workerCityState.workerCity.buildings.baseHeightQuarters[i] < 8) {
              outlines.push(buildingRings(i)[0]);
            }
          }
        }
      }
    }
    context.fillStyle = context.strokeStyle = 'rgb(0,255,0)';
    for (const lot of bigLots) {
      context.save();
      context.beginPath();
      tracePath(lot.outline);
      context.closePath();
      if (lot.lotLength * lot.w < 16000) {
        context.fill();
      } else {
        context.clip();
        context.lineWidth = 34;
        context.beginPath();
        for (const outline of outlines) {
          tracePath(outline);
          context.closePath();
        }
        context.stroke();
      }
      context.restore();
    }
  }
  const paintPatches = (layer: number) => {
    const patches = workerCityState.squaresByTile.get(tile);
    if (patches) {
      for (let i = 0; i < patches.length; i++) {
        const patch = patches[i];
        if (!(patch.isHole || patch.layer != layer)) {
          context.fillStyle =
            patch.maskColor ||
            (vectorLength(patch.outline[0] - 405, patch.outline[1] + 9680) < 190 ||
            vectorLength(patch.outline[0] - 2215, patch.outline[1] - 1695) < 200
              ? 'rgb(50,0,50)'
              : 'rgb(50,0,0)');
          context.beginPath();
          tracePath(patch.outline);
          context.closePath();
          for (; patches[i + 1] && patches[i + 1].isHole;) {
            tracePath(patches[++i].outline);
            context.closePath();
          }
          context.fill('evenodd');
        }
      }
    }
  };
  paintPatches(0);
  const greens = workerCityState.workerCity.greensByTile.get(tile) || [];
  for (let i = 0; i < greens.length; i++) {
    const green = greens[i];
    if (!green.hole) {
      context.fillStyle =
        green.kind == 4
          ? originX < -4600 && originY >= 1000 && originY < 3000
            ? 'rgb(0,50,255)'
            : 'rgb(0,0,255)'
          : green.kind == 6
            ? 'rgb(0,255,0)'
            : green.kind == 5
              ? hasNestedAreaAcrossTiles(tile, green)
                ? 'rgb(0,0,255)'
                : 'rgb(150,60,40)'
              : 'rgb(255,0,0)';
      context.beginPath();
      tracePath(green.outline);
      context.closePath();
      for (; greens[i + 1] && greens[i + 1].hole;) {
        tracePath(greens[++i].outline);
        context.closePath();
      }
      context.fill('evenodd');
    }
  }
  if (overlapsSummerGarden(originX, originY, TILE_SIZE)) {
    drawSummerGardenMask(context, tracePath);
  }
  if (tileTouchesBridgeApproach(originX, originY, TILE_SIZE)) {
    context.fillStyle = 'rgb(0,0,0)';
    context.beginPath();
    tracePath(bridgeRampFootprint);
    context.closePath();
    context.fill();
  }
  for (const cutout of MASK_CUTOUTS) {
    if (cutout[0] < originX + TILE_SIZE && cutout[2] > originX && cutout[1] < originY + TILE_SIZE && cutout[3] > originY) {
      context.fillStyle = 'rgb(0,0,0)';
      context.fillRect(cutout[0], cutout[1], cutout[2] - cutout[0], cutout[3] - cutout[1]);
    }
  }
  if (!isOutskirts) {
    context.save();
    context.beginPath();
    for (const green of greens) {
      tracePath(green.outline);
      context.closePath();
    }
    context.clip();
  }
  if (isOutskirts && workerCityState.squaresByTile.get(tile)) {
    context.save();
    context.beginPath();
    context.rect(originX - 9, originY - 9, TILE_SIZE + 18, TILE_SIZE + 18);
    for (const patch of workerCityState.squaresByTile.get(tile)!) {
      if (!patch.layer) {
        tracePath(patch.outline);
        context.closePath();
      }
    }
    context.clip('evenodd');
  }
  for (const line of workerCityState.pathsByTile.get(tile) || []) {
    if (!line.kind) {
      context.strokeStyle = 'rgb(0,0,255)';
      context.lineWidth = Math.max(2, 1.2 / scale);
      context.beginPath();
      tracePath(line.path);
      context.stroke();
    }
  }
  if (!isOutskirts || workerCityState.squaresByTile.get(tile)) {
    context.restore();
  }
  paintPatches(1);
  for (const line of workerCityState.pathsByTile.get(tile) || []) {
    if (line.kind) {
      context.strokeStyle = line.kind == 3 || line.kind == 2 ? 'rgb(0,255,0)' : line.kind == 1 ? 'rgb(0,0,0)' : 'rgb(0,0,255)';
      context.lineWidth = Math.max(line.kind == 3 ? 4.2 : line.kind == 2 ? 3.2 : line.kind == 1 ? 5 : 2, 1.2 / scale);
      context.beginPath();
      tracePath(line.path);
      context.stroke();
    }
  }
  {
    const [minX, minY, maxX, maxY] = constructionBounds;
    if (minX < originX + TILE_SIZE && maxX > originX && minY < originY + TILE_SIZE && maxY > originY) {
      context.fillStyle = 'rgb(0,70,150)';
      context.fillRect(minX, minY, maxX - minX, maxY - minY);
      context.fillRect((minX + maxX) / 2 - 4, maxY, 8, 17);
    }
  }
  if (isSleepingDistrict(originX + 250, originY + 250)) {
    context.strokeStyle = 'rgb(0,0,0)';
    context.lineWidth = 11;
    context.beginPath();
    for (let row = -1; row < 2; row++) {
      for (let col = -1; col < 2; col++) {
        const tileIndex = tileIndexAt(originX + 250 + col * TILE_SIZE, originY + 250 + row * TILE_SIZE);
        const buildings = workerCityState.workerCity.buildings;
        const first = buildings.firstInTile[tileIndex];
        if (first >= 0) {
          for (let i = first; i < first + buildings.countInTile[tileIndex]; i++) {
            if (buildings.style[i] == 3 && buildings.baseHeightQuarters[i] < 8 && facadeKindOf(i) == 7) {
              tracePath(buildingRings(i)[0]);
              context.closePath();
            }
          }
        }
      }
    }
    context.stroke();
  }
  for (const lot of workerCityState.areasByTile.get(tile) || []) {
    if (
      lot.kind != 3 &&
      ((context.fillStyle = lot.kind ? 'rgb(0,0,255)' : 'rgb(0,255,0)'),
      context.beginPath(),
      tracePath(lot.outline),
      context.closePath(),
      context.fill(),
      !isDetailed && !lot.kind)
    ) {
      for (const [x, y, dirX, dirY] of listParkingSpots(lot)) {
        const roll = hash01(Math.round(x * 4), Math.round(y * 4));
        if (roll < (lot.lotLength * lot.w > 3500 ? 0.3 : 0.5) && (roll * 61) % 1 < 0.62) {
          context.fillStyle = (roll * 31) % 1 < 0.7 ? 'rgb(0,0,0)' : 'rgb(0,60,190)';
          context.beginPath();
          tracePath([
            x - dirX * 2.3 - dirY * 1.2,
            y - dirY * 2.3 + dirX * 1.2,
            x + dirX * 2.3 - dirY * 1.2,
            y + dirY * 2.3 + dirX * 1.2,
            x + dirX * 2.3 + dirY * 1.2,
            y + dirY * 2.3 - dirX * 1.2,
            x - dirX * 2.3 + dirY * 1.2,
            y - dirY * 2.3 - dirX * 1.2,
          ]);
          context.fill();
        }
      }
    }
  }
  if (isDetailed && workerCityState.workerCity.buildings.firstInTile[tile] >= 0) {
    const roadSegments = roadSegmentsAt(tile);
    context.strokeStyle = 'rgb(0,255,0)';
    context.lineCap = 'butt';
    const strokeLine = (fromX: number, fromY: number, toX: number, toY: number, width: number) => {
      context.lineWidth = width;
      context.beginPath();
      context.moveTo(fromX, fromY);
      context.lineTo(toX, toY);
      context.stroke();
    };
    for (
      let building = workerCityState.workerCity.buildings.firstInTile[tile],
        end = building + workerCityState.workerCity.buildings.countInTile[tile];
      building < end;
      building++
    ) {
      for (const [x, y, dirX, dirY] of facadeEntranceSpots(building, roadSegments)) {
        const normalX = dirY;
        const normalY = -dirX;
        strokeLine(x, y, x + normalX * 3, y + normalY * 3, 4.4);
        strokeLine(x, y, x + normalX * 9, y + normalY * 9, 1.9);
        strokeLine(x - dirX * 9, y - dirY * 9, x + dirX * 9, y + dirY * 9, 2.6);
      }
    }
    context.lineCap = 'round';
  }
  const buildings = workerCityState.workerCity.buildings;
  const first = buildings.firstInTile[tile];
  if (first >= 0) {
    context.fillStyle = 'rgb(0,0,0)';
    context.strokeStyle = 'rgb(0,0,0)';
    context.lineWidth = 2.6;
    context.beginPath();
    for (let i = first; i < first + buildings.countInTile[tile]; i++) {
      if (!(buildings.baseHeightQuarters[i] > 8)) {
        tracePath(buildingRings(i)[0]);
        context.closePath();
      }
    }
    context.fill();
    if (isOutskirts) {
      context.stroke();
    }
  }
  if (first >= 0) {
    for (let i = first; i < first + buildings.countInTile[tile]; i++) {
      if (buildings.flags[i] & 2 && buildings.baseHeightQuarters[i] < 16) {
        const rings = buildingRings(i);
        const box = ringMetrics(rings[0]);
        if (box.area < 45) {
          continue;
        }
        const canopyKind = describeCanopy(i, rings, tile, box).kind;
        context.fillStyle = context.strokeStyle = canopyKind == 1 ? 'rgb(0,0,0)' : 'rgb(0,255,0)';
        context.lineWidth = canopyKind ? 1 : 9;
        context.beginPath();
        tracePath(rings[0]);
        context.closePath();
        context.fill();
        context.stroke();
      }
    }
  }
  if (!isDetailed) {
    context.strokeStyle = 'rgb(0,255,0)';
    for (const road of roads) {
      if (!(road.z && road.z.some((z: number) => z > 1))) {
        context.lineWidth = road.w;
        context.beginPath();
        tracePath(road.points);
        context.stroke();
      }
    }
  }
  const ponds = workerCityState.workerCity.waterByTile.get(tile);
  if (ponds) {
    context.globalCompositeOperation = 'lighten';
    context.fillStyle = 'rgb(0,0,60)';
    context.beginPath();
    for (const pond of ponds) {
      tracePath(pond.outline);
      context.closePath();
    }
    context.fill('evenodd');
    context.globalCompositeOperation = 'source-over';
  }
  const pixels = context.getImageData(0, 0, size, size).data;
  if (size > 512) {
    shrinkCanvas(context);
  }
  return pixels;
}

/** круг x, y, радиус или газон со своим контуром */
type Blocker = number[] & { outline?: ArrayLike<number> };

/** рамка дома, его кольца и номер */
type BuildingBounds = [minX: number, minY: number, maxX: number, maxY: number, rings: number[][], buildingIndex: number];

/** проверки точек и лучей против контуров домов плитки */
export const buildingHits = (() => {
  let cachedTile = -1;
  let cachedBoxes: BuildingBounds[] = [];
  const anyOffsetBlocked = (tile: number, x: number, y: number, angle: number, offsets: number[][]) =>
    offsets.some(([along, across]) => {
      const cos = Math.cos(angle);
      const sin = Math.sin(angle);
      const px = x + along * cos + across * sin;
      const py = y + along * sin - across * cos;
      return hits.in(tile, px, py) || isInPond(tile, px, py);
    });
  const boxesFor = (tile: number) => {
    if (cachedTile == tile) {
      return cachedBoxes;
    }
    cachedTile = tile;
    cachedBoxes = [];
    const buildings = workerCityState.workerCity.buildings;
    const minX = CITY_MIN_X + (tile % TILE_COLUMNS) * TILE_SIZE - 120;
    const minY = CITY_MIN_Y + ((tile / TILE_COLUMNS) | 0) * TILE_SIZE - 120;
    const size = TILE_SIZE + 240;
    for (const key of [
      tile,
      tile - 1,
      tile + 1,
      tile - TILE_COLUMNS,
      tile + TILE_COLUMNS,
      tile - TILE_COLUMNS - 1,
      tile - TILE_COLUMNS + 1,
      tile + TILE_COLUMNS - 1,
      tile + TILE_COLUMNS + 1,
    ]) {
      const first = buildings.firstInTile[key];
      if (!(first === undefined || first < 0)) {
        for (let i = first; i < first + buildings.countInTile[key]; i++) {
          if (buildings.baseHeightQuarters[i] > 32 || buildings.heightQuarters[i] - buildings.baseHeightQuarters[i] < 4) {
            continue;
          }
          const rings = buildingRings(i);
          const outline = rings[0];
          let minX2 = 1000000000;
          let minY2 = 1000000000;
          let maxX = -1000000000;
          let maxY = -1000000000;
          for (let i = 0; i < outline.length; i += 2) {
            minX2 = Math.min(minX2, outline[i]);
            maxX = Math.max(maxX, outline[i]);
            minY2 = Math.min(minY2, outline[i + 1]);
            maxY = Math.max(maxY, outline[i + 1]);
          }
          if (minX2 < minX + size && maxX > minX && minY2 < minY + size && maxY > minY) {
            cachedBoxes.push([minX2, minY2, maxX, maxY, rings, i]);
          }
        }
      }
    }
    return cachedBoxes;
  };
  const hits = {
    hitsAtOffsets: anyOffsetBlocked,
    hitsSquare: (tile: number, x: number, y: number, half: number) =>
      anyOffsetBlocked(tile, x, y, 0, [
        [0, 0],
        [half, half],
        [-half, half],
        [half, -half],
        [-half, -half],
      ]),
    in(tile: number, x: number, y: number, maxBase = 12) {
      for (const box of boxesFor(tile)) {
        if (
          workerCityState.workerCity.buildings.baseHeightQuarters[box[5]] <= maxBase &&
          x > box[0] &&
          x < box[2] &&
          y > box[1] &&
          y < box[3]
        ) {
          let inside = false;
          for (const ring of box[4]) {
            for (let i = 0, j = ring.length - 2; i < ring.length; j = i, i += 2) {
              if (
                ring[i + 1] > y != ring[j + 1] > y &&
                x < ((ring[j] - ring[i]) * (y - ring[i + 1])) / (ring[j + 1] - ring[i + 1]) + ring[i]
              ) {
                inside = !inside;
              }
            }
          }
          if (inside) {
            return true;
          }
        }
      }
      return false;
    },
    ray(tile: number, x: number, y: number, dirX: number, dirY: number, distance: number, minHeight: number) {
      for (const box of boxesFor(tile)) {
        if (!(
          workerCityState.workerCity.buildings.baseHeightQuarters[box[5]] > 12 ||
          workerCityState.workerCity.buildings.heightQuarters[box[5]] < minHeight * 4 ||
          box[0] > x + distance ||
          box[2] < x - distance ||
          box[1] > y + distance ||
          box[3] < y - distance
        )) {
          for (const ring of box[4]) {
            for (let i = 0, j = ring.length - 2; i < ring.length; j = i, i += 2) {
              const ex = ring[i] - ring[j];
              const ey = ring[i + 1] - ring[j + 1];
              const det = dirX * ey - dirY * ex;
              if (Math.abs(det) < 0.000001) {
                continue;
              }
              const offX = ring[j] - x;
              const offY = ring[j + 1] - y;
              const reach = (offX * ey - offY * ex) / det;
              const u = (offX * dirY - offY * dirX) / det;
              if (reach > 0 && reach < distance && u >= 0 && u <= 1) {
                distance = reach;
              }
            }
          }
        }
      }
      return distance;
    },
  };
  return hits;
})();

/** прямоугольные участки во дворах плитки */
export const tileYardPlots = createYardFinder({
  hash: hash01,
  tileSize: TILE_SIZE,
  hits: buildingHits,
  inWat: (tile: number, x: number, y: number) => isInPond(tile, x, y),
  far: (originX: number, originY: number) => {
    const centerDistance = vectorLength(originX + 250, originY + 250);
    return centerDistance > 4600 || centerDistance < 1500;
  },
  free: (tile: number) => indexSegments(roadSegmentsAt(tile)),
  busy: (tile: number) => {
    const circles: Blocker[] = (workerCityState.areasByTile.get(tile) || []).map((site) => [site.x, site.y, vectorLength(site.lotLength, site.w) / 2]);
    const segments = [];
    for (const line of workerCityState.pathsByTile.get(tile) || []) {
      for (let i = 0; i < line.path.length - 2; i += 2) {
        segments.push(line.path[i], line.path[i + 1], line.path[i + 2], line.path[i + 3], line.kind == 3 ? 2.2 : 1, 0);
      }
    }
    for (const line of workerCityState.passagesByTileWorkerCity.get(tile) || []) {
      const points = line.path;
      const pointCount = points.length;
      circles.push([points[0], points[1], 6], [points[pointCount - 2], points[pointCount - 1], 6]);
    }
    for (const zone of MASK_CLEARINGS) {
      circles.push(zone);
    }
    for (const zone of YARD_CLEARINGS) {
      circles.push(zone);
    }
    for (const zone of TREE_CLEARINGS) {
      circles.push(zone);
    }
    for (const zone of workerCityState.extraClearSpots) {
      circles.push(zone);
    }
    for (const green of workerCityState.workerCity.greensByTile.get(tile) || []) {
      if (!green.hole) {
        circles.push(green as unknown as Blocker);
      }
    }
    const isNearRoad = indexSegments(segments);
    return (x: number, y: number, radius: number) =>
      isNearRoad(x, y, radius) ||
      isNearPath(tile, x, y, radius + 1.5) ||
      circles.some((blocker) =>
        blocker.outline ? isPointInRing(blocker.outline, x, y) : vectorLength(blocker[0] - x, blocker[1] - y) < blocker[2] + radius,
      );
  },
});

export const isInPond = (tile: number, x: number, y: number) => {
  for (const pond of workerCityState.workerCity.waterByTile.get(tile) || []) {
    const points = pond.outline;
    let inside = false;
    for (let i = 0, j = points.length - 2; i < points.length; j = i, i += 2) {
      if (
        points[i + 1] > y != points[j + 1] > y &&
        x < ((points[j] - points[i]) * (y - points[i + 1])) / (points[j + 1] - points[i + 1]) + points[i]
      ) {
        inside = !inside;
      }
    }
    if (inside) {
      return true;
    }
  }
  return false;
};

export const ENTRANCE_PROBE_OFFSETS = [
  [-1.2, 0.6],
  [1.2, 0.6],
  [-1.2, 1.7],
  [1.2, 1.7],
  [-3, 1.6],
];

export const ROADSIDE_PROBE_OFFSETS = [
  [-2, -0.6],
  [2, -0.6],
  [2, 0.6],
  [-2, 0.6],
  [2.9, 0.6],
];
