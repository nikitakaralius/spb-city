import { TILE_SIZE, hash01 } from '../../../shared/city/grid.ts';
import { workerCityState } from '../../tiles/worker-city.ts';
import { buildingSeed } from '../../geometry/buildings/kit.ts';
import { facadeKindOf } from '../../geometry/buildings/add-building-roof.ts';
import { buildingHits } from '../../tiles/ground-mask.ts';
import { facadeGrid } from '../../geometry/facades.ts';
import { addShopLight } from '../shop-lights.ts';
import { ROW_HEIGHT, addWallBoard, claimAtlasSlot } from './sign-atlas.ts';
import { findStreetWall } from './walls.ts';
import type { AtlasSlot } from './sign-atlas.ts';
import type { PointOfInterest } from '../../../shared/city/decode/map-layers.ts';
import type { SignWall } from './walls.ts';
import type { TileSigns } from '../shop-signs.ts';

type SignMeasure = ReturnType<typeof measureSign>;

type PlacedSign = SignMeasure & { center: number };

type SignColors = ReturnType<typeof signColors>;

/** шрифт, надпись и размеры доски под фасад дома */
const measureSign = (context: OffscreenCanvasRenderingContext2D, wall: SignWall, title: string, roll: number, colorRoll: number) => {
  const { buildings } = workerCityState.workerCity;
  const font = ['600 26px Arial', '700 26px Georgia', '700 27px "Trebuchet MS"', '800 25px Verdana', '700 28px "Arial Narrow"'][
    (roll * 5) | 0
  ];
  context.font = font;
  const label = colorRoll > 0.6 ? title.toUpperCase() : title;
  const textWidth = Math.min(500, context.measureText(label).width);
  const boardPixels = textWidth + 34;
  const isOldHouse = wall.style < 2 || wall.style == 6;
  const isPanelHouse = wall.style == 3 && facadeKindOf(wall.b) == 7 && buildings.baseHeightQuarters[wall.b] < 4;
  const grid = facadeGrid(wall.wallLength, wall.height, wall.style, hash01(buildingSeed(wall.b), 1), isPanelHouse ? 7 : 0);
  const boardHeight = isOldHouse
    ? Math.max(0.4, Math.min(0.62, grid.floorHeight * 0.32 - 0.62))
    : isPanelHouse
      ? grid.floorHeight * 0.17
      : 0.62;
  const boardWidth = Math.min((boardPixels / ROW_HEIGHT) * boardHeight, wall.wallLength - 0.5);
  const baseY = isOldHouse
    ? grid.firstFloorY + grid.floorHeight - 0.14 - boardHeight
    : isPanelHouse
      ? grid.firstFloorY + grid.floorHeight * 0.9 - boardHeight / 2
      : Math.min(wall.height - 0.9, 3);
  return { font, label, boardPixels, isOldHouse, boardHeight, boardWidth, baseY };
};

/** свободное место для доски рядом с заведением, null если стена занята */
const findSignCenter = (wall: SignWall, along: number, boardWidth: number) => {
  for (const shift of [0, boardWidth, -boardWidth, 2 * boardWidth, -2 * boardWidth, 3 * boardWidth, -3 * boardWidth]) {
    const candidate = Math.max(boardWidth / 2 + 0.25, Math.min(wall.wallLength - boardWidth / 2 - 0.25, along + shift));
    if (!wall.occupiedSpans.some(([from, to]) => candidate - boardWidth / 2 < to && candidate + boardWidth / 2 > from)) {
      return candidate;
    }
  }
  return null;
};

/** цвета доски и букв */
const signColors = (roll: number, colorRoll: number, isOldHouse: boolean) => {
  const background = [
    '#14181c',
    '#f1efe9',
    '#7c1f1c',
    '#1d3a2c',
    '#1c2f55',
    '#2b211b',
    '#c8892a',
    ...(isOldHouse ? ['#26313a', '#3a2f28', '#4a1d22'] : ['#17191d', '#23392f', '#5a1a24']),
  ][(((roll * 97) % 1) * 10) | 0];
  const textColor = background == '#f1efe9' ? ['#1b1b1b', '#9c1f1a', '#1f4d33'][(colorRoll * 3) | 0] : '#fbf6e8';
  return { background, textColor };
};

/** рисует доску в атласе */
const drawSign = (context: OffscreenCanvasRenderingContext2D, { font, label, boardPixels }: SignMeasure, { background, textColor }: SignColors, { left, top }: AtlasSlot) => {
  context.fillStyle = background;
  context.fillRect(left, top + 1, boardPixels, ROW_HEIGHT - 2);
  context.font = font;
  context.fillStyle = textColor;
  context.fillText(label, left + 17, top + ROW_HEIGHT / 2 + 1, boardPixels - 30);
};

/** свет над вывеской и, если есть место, у двери */
const addSignLight = (signs: TileSigns, wall: SignWall, sign: PlacedSign, title: string, colorRoll: number) => {
  const { tile, isBlocked, lights, replaced } = signs;
  const { center, boardWidth, baseY } = sign;
  const nx = wall.dy;
  const ny = -wall.dx;
  const doorAlong = center + boardWidth / 2 + 0.5;
  const hasDoorLight =
    doorAlong < wall.wallLength - 0.35 &&
    baseY > 2.3 &&
    !wall.occupiedSpans.some(([from, to]) => doorAlong > from - 0.25 && doorAlong < to + 0.25 && to != center + boardWidth / 2 + 0.15) &&
    !isBlocked(wall, doorAlong, 0.3) &&
    !buildingHits.in(tile, wall.startX + wall.dx * doorAlong + nx * 0.95, wall.startY + wall.dy * doorAlong + ny * 0.95, 20);
  if (wall.custom) replaced.add(lights.length);
  addShopLight(lights, wall, center, boardWidth, baseY, title, colorRoll, hasDoorLight ? doorAlong : 0);
  if (lights[lights.length - 1]) {
    wall.occupiedSpans.push([doorAlong - 0.3, doorAlong + 0.3]);
  }
};

/** рисует в атласе торцевую вывеску с первой буквой названия */
const drawBladeSign = (context: OffscreenCanvasRenderingContext2D, label: string, { background, textColor }: SignColors, { left, top }: AtlasSlot) => {
  context.fillStyle = background;
  context.fillRect(left, top + 1, ROW_HEIGHT - 1, ROW_HEIGHT - 2);
  context.strokeStyle = context.fillStyle = textColor;
  context.lineWidth = 1.5;
  context.strokeRect(left + 3, top + 4, ROW_HEIGHT - 7, ROW_HEIGHT - 8);
  context.font = '700 25px Georgia';
  context.textAlign = 'center';
  context.fillText(label.replace(/[^\p{L}\d]/gu, '')[0] || '•', left + ROW_HEIGHT / 2 - 0.5, top + ROW_HEIGHT / 2 + 1);
  context.textAlign = 'left';
};

/** торцевая вывеска поперёк стены старого дома */
const addBladeSign = (signs: TileSigns, wall: SignWall, sign: PlacedSign, colors: SignColors, colorRoll: number) => {
  const { tile, originX, originY, isBlocked, context, mesh, atlas } = signs;
  const { label, center, boardWidth, baseY, isOldHouse } = sign;
  const nx = wall.dy;
  const ny = -wall.dx;
  const bladeAlong = center - boardWidth / 2 - 0.35;
  const isWanted =
    isOldHouse &&
    (colorRoll * 13) % 1 < 0.45 &&
    bladeAlong > 0.4 &&
    baseY > 2.75 &&
    !wall.occupiedSpans.some(([from, to]) => bladeAlong > from - 0.1 && bladeAlong < to + 0.1 && to != center + boardWidth / 2 + 0.15) &&
    !isBlocked(wall, bladeAlong, 0.2) &&
    !buildingHits.in(tile, wall.startX + wall.dx * bladeAlong + nx * 0.95, wall.startY + wall.dy * bladeAlong + ny * 0.95, 20);
  const slot = isWanted ? claimAtlasSlot(atlas, ROW_HEIGHT, ROW_HEIGHT + 1) : null;
  if (!slot) {
    return;
  }
  drawBladeSign(context, label, colors, slot);
  for (const side of [1, -1]) {
    const bladeVertex = (out: number, y: number, texU: number, texV: number) =>
      mesh.addVertex(
        wall.startX + wall.dx * (bladeAlong + side * 0.03) + nx * out - originX,
        y,
        -(wall.startY + wall.dy * (bladeAlong + side * 0.03) + ny * out - originY),
        24,
        wall.dx * side,
        0,
        -wall.dy * side,
        200,
        200,
        200,
        (slot.left + texU) / 2,
        (slot.top + texV) / 2,
        255,
      );
    const leftOut = side > 0 ? 0.88 : 0.16;
    const rightOut = side > 0 ? 0.16 : 0.88;
    const lowY = baseY - 0.12;
    if (!wall.custom)
      mesh.quad(
        bladeVertex(rightOut, lowY, ROW_HEIGHT - 1, ROW_HEIGHT - 1),
        bladeVertex(leftOut, lowY, 0, ROW_HEIGHT - 1),
        bladeVertex(leftOut, lowY + 0.72, 0, 1),
        bladeVertex(rightOut, lowY + 0.72, ROW_HEIGHT - 1, 1),
      );
  }
};

/** вывески заведений из данных города */
export const placeShopSigns = (signs: TileSigns, places: PointOfInterest[]) => {
  const { originX, originY, walls, segments, isBlocked, context, atlas } = signs;
  const seenNames = new Set<string>();
  for (const [x, y, title] of places) {
    if (x < originX || y < originY || x >= originX + TILE_SIZE || y >= originY + TILE_SIZE) {
      continue;
    }
    const { bestWall, bestAlong } = findStreetWall(walls, segments, x, y);
    if (!bestWall) {
      continue;
    }
    const placeKey = title + (bestWall.startX | 0) + (bestWall.startY | 0);
    if (seenNames.has(placeKey)) {
      continue;
    }
    seenNames.add(placeKey);
    const roll = hash01(x * 3, y * 5);
    const colorRoll = hash01(x * 7, y);
    const sign = measureSign(context, bestWall, title, roll, colorRoll);
    const { boardPixels, boardWidth } = sign;
    if (boardWidth < 1) {
      continue;
    }
    const center = findSignCenter(bestWall, bestAlong, boardWidth);
    if (center === null || isBlocked(bestWall, center, boardWidth)) {
      continue;
    }
    bestWall.occupiedSpans.push([center - boardWidth / 2 - 0.15, center + boardWidth / 2 + 0.15]);
    const slot = claimAtlasSlot(atlas, boardPixels, Math.ceil(boardPixels) + 2);
    if (!slot) {
      break;
    }
    const colors = signColors(roll, colorRoll, sign.isOldHouse);
    drawSign(context, sign, colors, slot);
    if (!bestWall.custom) {
      addWallBoard(signs, bestWall, center, boardWidth, sign.baseY, sign.boardHeight, 0.17, slot);
    }
    const placedSign = { ...sign, center };
    addSignLight(signs, bestWall, placedSign, title, colorRoll);
    addBladeSign(signs, bestWall, placedSign, colors, colorRoll);
  }
};
