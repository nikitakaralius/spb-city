import { race } from '../race/mode.ts';
import { hooks } from '../../../game.ts';
import { vectorLength } from '../../shared/math/vector-length.ts';
import { CITY_MIN_X, CITY_MIN_Y, TILE_COLUMNS, TILE_ROWS, TILE_SIZE } from '../../shared/city/grid.ts';
import { VIEWPOINTS } from '../city/viewpoints.ts';
import { queryElement } from '../boot/page-context.ts';
import { isMobile } from '../render/renderer.ts';
import { frameStats } from '../boot/quality-level.ts';
import { tileStreamingState } from '../tiles/tile-streaming.ts';
import { placementState, player } from '../player/placement.ts';
import { roadsByTile } from '../city/ground-height.ts';
import { floodState } from '../water/flood.ts';
import { hudState } from './hud.ts';
import { metroModeState } from '../player/metro-mode.ts';
import { backSize, BATTLE_PALETTE, battleReach, CITY_PALETTE, minimapSize, northPlace } from './minimap-look.ts';
import type { MapPalette } from './minimap-look.ts';
import type { Flag } from '../../shared/math/scalar.ts';
import type { Road } from '../../shared/city/decode/roads-and-water.ts';
import type { Scene } from '../places/scene-engine.ts';

export const cityMapState = {
  mapZoom: 1,
  mapCenterX: 0,
  mapCenterY: 0,
};

let cityMapCanvas: OffscreenCanvas | null = null;

export let isMapOpen = false;

/** булавка: места, которые на этом масштабе слиплись */
export interface MapPin {
  screenX: number;
  screenY: number;
  places: Scene[];
}

type MapContext = CanvasRenderingContext2D | OffscreenCanvasRenderingContext2D;

export let mapPins: MapPin[] = [];

const MAP_WIDTH = 4096;

export const mapPixelsPerMeter = MAP_WIDTH / (TILE_COLUMNS * TILE_SIZE);

const prepareMapContext = (pixelsPerMeter: number) => {
  const context = cityMapCanvas!.getContext('2d')!;
  context.fillStyle = '#23262a';
  context.fillRect(0, 0, cityMapCanvas!.width, cityMapCanvas!.height);
  context.setTransform(
    pixelsPerMeter,
    0,
    0,
    -pixelsPerMeter,
    -CITY_MIN_X * pixelsPerMeter,
    (CITY_MIN_Y + TILE_ROWS * TILE_SIZE) * pixelsPerMeter,
  );
  return context;
};

type WithReleaseTimer = { releaseTimer?: ReturnType<typeof setTimeout> };

function ensureCityMap() {
  clearTimeout((ensureCityMap as WithReleaseTimer).releaseTimer);
  if (!cityMapCanvas) {
    cityMapCanvas = new OffscreenCanvas(MAP_WIDTH, Math.round(TILE_ROWS * TILE_SIZE * mapPixelsPerMeter));
    paintMapTiles(prepareMapContext(mapPixelsPerMeter), 0, 0, TILE_COLUMNS - 1, TILE_ROWS - 1, 1);
  }
}

const releaseCityMapLater = () => {
  clearTimeout((ensureCityMap as WithReleaseTimer).releaseTimer);
  (ensureCityMap as WithReleaseTimer).releaseTimer = setTimeout(
    () => {
      if (cityMapCanvas && !isMapOpen) {
        cityMapCanvas.width = cityMapCanvas.height = 1;
        cityMapCanvas = null;
      }
    },
    isMobile ? 1500 : 30000,
  );
};

/** этажи, которые висят над землёй: карте они не нужны, четверти метра */
const HANGING = 9;

/** Дома с дворами и обводкой. Дом записан в одной плитке, а стоять может и в соседней. */
function paintCourtyardHouses(context: MapContext, minColumn: number, minRow: number, maxColumn: number, maxRow: number, palette: MapPalette) {
  const { firstInTile, countInTile, baseHeightQuarters, firstRing, ring, pointX, pointY } = tileStreamingState.city.buildings;
  context.fillStyle = palette.buildings;
  context.strokeStyle = palette.outline!;
  context.lineWidth = 1;
  for (let row = Math.max(0, minRow); row <= Math.min(TILE_ROWS - 1, maxRow); row++) {
    for (let column = Math.max(0, minColumn); column <= Math.min(TILE_COLUMNS - 1, maxColumn); column++) {
      const tileIndex = row * TILE_COLUMNS + column;
      const first = firstInTile[tileIndex];
      for (let building = first; first >= 0 && building < first + countInTile[tileIndex]; building++) {
        if (baseHeightQuarters[building] > HANGING) {
          continue;
        }
        context.beginPath();
        for (let ringIndex = firstRing[building]; ringIndex < firstRing[building + 1]; ringIndex++) {
          context.moveTo(pointX[ring[ringIndex]], pointY[ring[ringIndex]]);
          for (let pointIndex = ring[ringIndex] + 1; pointIndex < ring[ringIndex + 1]; pointIndex++) {
            context.lineTo(pointX[pointIndex], pointY[pointIndex]);
          }
          context.closePath();
        }
        context.fill('evenodd');
        context.stroke();
      }
    }
  }
}

/** рисует дома, воду и дороги заданных плиток */
export function paintMapTiles(
  context: MapContext,
  minColumn: number,
  minRow: number,
  maxColumn: number,
  maxRow: number,
  isWholeCity?: Flag,
  palette: MapPalette = CITY_PALETTE,
) {
  const buildings = tileStreamingState.city.buildings;
  const waterShapes = [];
  const roads = new Set<Road>();
  context.fillStyle = palette.buildings;
  context.beginPath();
  for (let row = Math.max(0, minRow); row <= Math.min(TILE_ROWS - 1, maxRow); row++) {
    for (let column = Math.max(0, minColumn); column <= Math.min(TILE_COLUMNS - 1, maxColumn); column++) {
      const tileIndex = row * TILE_COLUMNS + column;
      const firstBuilding = buildings.firstInTile[tileIndex];
      const tileWater = tileStreamingState.city.waterByTile.get(tileIndex);
      if (tileWater) {
        waterShapes.push(tileWater);
      }
      if (!isWholeCity) {
        for (const road of roadsByTile.get(tileIndex) || []) {
          roads.add(road);
        }
      }
      if (firstBuilding >= 0 && !palette.outline) {
        for (let buildingIndex = firstBuilding; buildingIndex < firstBuilding + buildings.countInTile[tileIndex]; buildingIndex++) {
          const ringStart = buildings.ring[buildings.firstRing[buildingIndex]];
          const ringEnd = buildings.ring[buildings.firstRing[buildingIndex] + 1];
          if (!(isWholeCity && Math.abs(buildings.pointX[ringStart]) > 5000 && buildingIndex & 1)) {
            context.moveTo(buildings.pointX[ringStart], buildings.pointY[ringStart]);
            for (let pointIndex = ringStart + 1; pointIndex < ringEnd; pointIndex++) {
              context.lineTo(buildings.pointX[pointIndex], buildings.pointY[pointIndex]);
            }
          }
        }
      }
    }
  }
  context.fill();
  if (palette.outline) {
    paintCourtyardHouses(context, minColumn - 1, minRow - 1, maxColumn + 1, maxRow + 1, palette);
  }
  context.fillStyle = palette.water;
  for (const waterShape of waterShapes) {
    context.beginPath();
    for (const waterRing of waterShape) {
      context.moveTo(waterRing.outline[0], waterRing.outline[1]);
      for (let i = 2; i < waterRing.outline.length; i += 2) {
        context.lineTo(waterRing.outline[i], waterRing.outline[i + 1]);
      }
      context.closePath();
    }
    context.fill('evenodd');
    context.strokeStyle = palette.water;
    context.lineWidth = 2;
    context.stroke();
  }
  for (const roadClass of [3, 2, 1, 0]) {
    context.strokeStyle = palette.roads[roadClass];
    context.lineWidth = palette.roadWidths[roadClass];
    context.beginPath();
    for (const road of isWholeCity ? tileStreamingState.city.roads : roads) {
      if (road.roadClass == roadClass) {
        context.moveTo(road.points[0], road.points[1]);
        for (let i = 2; i < road.points.length; i += 2) {
          context.lineTo(road.points[i], road.points[i + 1]);
        }
      }
    }
    context.stroke();
  }
}

const toMapPoint = (x: number, y: number) => [(x - CITY_MIN_X) * mapPixelsPerMeter, (CITY_MIN_Y + TILE_ROWS * TILE_SIZE - y) * mapPixelsPerMeter];

/** большая карта: метро, находки, видовые точки, игрок */
export function drawCityMap() {
  if (race.enabled) return;
  const mapCanvas = queryElement<HTMLCanvasElement>('#mapc');
  const canvasWidth = (mapCanvas.width = innerWidth * devicePixelRatio);
  const canvasHeight = (mapCanvas.height = innerHeight * devicePixelRatio);
  const context = mapCanvas.getContext('2d')!;
  context.fillStyle = '#1b1d20';
  context.fillRect(0, 0, canvasWidth, canvasHeight);
  context.imageSmoothingQuality = 'high';
  const pixelScale = (cityMapState.mapZoom * canvasWidth) / 1400;
  context.setTransform(
    pixelScale,
    0,
    0,
    pixelScale,
    canvasWidth / 2 - cityMapState.mapCenterX * pixelScale,
    canvasHeight / 2 - cityMapState.mapCenterY * pixelScale,
  );
  context.lineJoin = 'round';
  context.drawImage(cityMapCanvas!, 0, 0);
  context.setTransform(1, 0, 0, 1, 0, 0);
  context.textBaseline = 'middle';
  if (cityMapState.mapZoom > 1.2 && hooks.allows('metro')) {
    const pixelRatio = devicePixelRatio;
    const shownLabels: number[][] = [];
    context.font = `800 ${11 * pixelRatio}px system-ui`;
    context.textAlign = 'center';
    for (const [stationName, stationX, stationY] of metroModeState.metroStations) {
      const mapPoint = toMapPoint(stationX, stationY);
      const x = canvasWidth / 2 + (mapPoint[0] - cityMapState.mapCenterX) * pixelScale;
      const y = canvasHeight / 2 + (mapPoint[1] - cityMapState.mapCenterY) * pixelScale;
      if (
        !(x < 0 || y < 0 || x > canvasWidth || y > canvasHeight) &&
        ((context.fillStyle = '#2f6fd0'),
        context.beginPath(),
        context.arc(x, y, 8.5 * pixelRatio, 0, 7),
        context.fill(),
        (context.fillStyle = '#fff'),
        context.fillText('М', x, y + 0.5 * pixelRatio),
        cityMapState.mapZoom > 4)
      ) {
        context.font = `600 ${12 * pixelRatio}px system-ui`;
        const labelWidth = context.measureText(stationName).width;
        if (
          !shownLabels.some((label) => Math.abs(label[0] - x) < (label[2] + labelWidth) / 2 && Math.abs(label[1] - y) < 14 * pixelRatio)
        ) {
          shownLabels.push([x, y, labelWidth]);
          context.strokeStyle = '#1b1d20';
          context.lineWidth = 4 * pixelRatio;
          context.strokeText(stationName, x, y + 18 * pixelRatio);
          context.fillText(stationName, x, y + 18 * pixelRatio);
        }
        context.font = `800 ${11 * pixelRatio}px system-ui`;
      }
    }
    context.textAlign = 'left';
  }
  {
    const pixelRatio = devicePixelRatio;
    context.font = `800 ${11 * pixelRatio}px system-ui`;
    context.textAlign = 'center';
    const pinRadius = (innerWidth < innerHeight ? 12 : 11) * pixelRatio;
    mapPins = [];
    for (const { description: place } of hudState.placeScenes.entries) {
      if (place.hidden || !hudState.placeScenes.on(place)) {
        continue;
      }
      const mapPoint = toMapPoint(place.x, place.y);
      const x = canvasWidth / 2 + (mapPoint[0] - cityMapState.mapCenterX) * pixelScale;
      const y = canvasHeight / 2 + (mapPoint[1] - cityMapState.mapCenterY) * pixelScale;
      if (x < -pinRadius || y < -pinRadius || x > canvasWidth + pinRadius || y > canvasHeight + pinRadius) {
        continue;
      }
      const nearPin = mapPins.find((pin) => vectorLength(pin.screenX - x, pin.screenY - y) < pinRadius * 2.3);
      if (nearPin) {
        nearPin.places.push(place);
      } else {
        mapPins.push({
          screenX: x,
          screenY: y,
          places: [place],
        });
      }
    }
    for (const { screenX: x, screenY: y, places } of mapPins) {
      const firstPlace = places[0];
      const placeCount = places.length;
      if (placeCount > 1) {
        const foundCount = places.filter((place) => hudState.placeScenes.found[place.id]).length;
        drawBadge(context, x, y, pinRadius * 1.25, foundCount == placeCount ? '★' : '?', foundCount == placeCount);
        context.fillStyle = '#17181a';
        context.beginPath();
        context.arc(x + pinRadius * 1.05, y - pinRadius * 0.95, pinRadius * 0.68, 0, 7);
        context.fill();
        context.fillStyle = '#fff';
        context.font = `800 ${pinRadius * 0.95}px system-ui`;
        context.fillText(placeCount as unknown as string, x + pinRadius * 1.05, y - pinRadius * 0.9);
        continue;
      }
      const isFound = hudState.placeScenes.found[firstPlace.id];
      drawBadge(context, x, y, isFound ? pinRadius * 0.85 : pinRadius, isFound ? '★' : '?', isFound);
      if (isFound && cityMapState.mapZoom > 3) {
        context.font = `600 ${12 * pixelRatio}px system-ui`;
        context.strokeStyle = '#1b1d20';
        context.lineWidth = 4 * pixelRatio;
        context.strokeText(firstPlace.title!, x, y + 17 * pixelRatio);
        context.fillText(firstPlace.title!, x, y + 17 * pixelRatio);
        context.font = `800 ${11 * pixelRatio}px system-ui`;
      }
    }
    context.textAlign = 'left';
  }
  {
    const fontSize = 13 * devicePixelRatio;
    context.font = `600 ${fontSize}px system-ui`;
    context.textBaseline = 'middle';
    const shownBoxes: number[][] = [];
    for (const [placeName, placeX, placeY] of VIEWPOINTS) {
      const mapPoint = toMapPoint(placeX, placeY);
      const x = canvasWidth / 2 + (mapPoint[0] - cityMapState.mapCenterX) * pixelScale;
      const y = canvasHeight / 2 + (mapPoint[1] - cityMapState.mapCenterY) * pixelScale;
      context.fillStyle = '#ffce54';
      context.beginPath();
      context.arc(x, y, 4 * devicePixelRatio, 0, 7);
      context.fill();
      const textWidth = context.measureText(placeName).width;
      const labelBox = [x + 9 * devicePixelRatio, y - fontSize * 0.7, textWidth, fontSize * 1.4];
      if (
        !shownBoxes.some(
          (shownBox) =>
            labelBox[0] < shownBox[0] + shownBox[2] &&
            shownBox[0] < labelBox[0] + labelBox[2] &&
            labelBox[1] < shownBox[1] + shownBox[3] &&
            shownBox[1] < labelBox[1] + labelBox[3],
        )
      ) {
        shownBoxes.push(labelBox);
        context.strokeStyle = '#1b1d20';
        context.lineWidth = 4 * devicePixelRatio;
        context.strokeText(placeName, labelBox[0], y);
        context.fillStyle = '#fff';
        context.fillText(placeName, labelBox[0], y);
      }
    }
  }
  hooks.drawCityMap({
    canvas: context,
    toMap: (x: number, y: number) => {
      const mapPoint = toMapPoint(x, y);
      return [
        canvasWidth / 2 + (mapPoint[0] - cityMapState.mapCenterX) * pixelScale,
        canvasHeight / 2 + (mapPoint[1] - cityMapState.mapCenterY) * pixelScale,
      ];
    },
    scale: pixelScale * mapPixelsPerMeter,
  });
  context.setTransform(1, 0, 0, 1, 0, 0);
  const playerPoint = toMapPoint(player.x, player.y);
  const playerX = canvasWidth / 2 + (playerPoint[0] - cityMapState.mapCenterX) * pixelScale;
  const playerY = canvasHeight / 2 + (playerPoint[1] - cityMapState.mapCenterY) * pixelScale;
  context.translate(playerX, playerY);
  context.rotate(player.yaw);
  context.scale(devicePixelRatio, devicePixelRatio);
  context.fillStyle = '#ff5a3c';
  context.strokeStyle = '#fff';
  context.lineWidth = 2;
  context.beginPath();
  context.moveTo(0, -13);
  context.lineTo(9, 10);
  context.lineTo(0, 5);
  context.lineTo(-9, 10);
  context.closePath();
  context.fill();
  context.stroke();
}

export function toggleCityMap(shouldOpen?: boolean) {
  if (race.enabled) return;
  if (frameStats) {
    frameStats.note('map');
  }
  isMapOpen = shouldOpen ?? !isMapOpen;
  queryElement('#map').classList.toggle('on', isMapOpen);
  if (isMapOpen) {
    if (document.exitPointerLock) {
      document.exitPointerLock();
    }
    const playerPoint = toMapPoint(player.x, player.y);
    cityMapState.mapCenterX = playerPoint[0];
    cityMapState.mapCenterY = playerPoint[1];
    cityMapState.mapZoom = 2.2;
    ensureCityMap();
    drawCityMap();
  } else {
    releaseCityMapLater();
  }
  document.body.classList.toggle('mapon', isMapOpen);
}

let minimapBackCanvas: HTMLCanvasElement;

let minimapScale = 0;

let minimapCenterX = 1000000000;

let minimapCenterY = 0;

const CITY_BACK_SIZE = 520;

const badgeCache: Record<string, HTMLCanvasElement> = {};

const drawBadge = (context: MapContext, x: number, y: number, radius: number, symbol: string, isFound?: Flag) => {
  const cacheKey = symbol + radius + (isFound ? 1 : 0);
  const halfSize = radius + 4;
  let badgeCanvas = badgeCache[cacheKey];
  if (!badgeCanvas) {
    badgeCanvas = badgeCache[cacheKey] = document.createElement('canvas');
    badgeCanvas.width = badgeCanvas.height = halfSize * 4;
    const badgeContext = badgeCanvas.getContext('2d')!;
    badgeContext.scale(2, 2);
    paintBadge(badgeContext, halfSize, halfSize, radius, symbol, isFound!);
  }
  context.drawImage(badgeCanvas, x - halfSize, y - halfSize, halfSize * 2, halfSize * 2);
};

const paintBadge = (context: MapContext, x: number, y: number, radius: number, symbol: string, isFound: Flag) => {
  context.beginPath();
  context.arc(x, y, radius, 0, 7);
  context.fillStyle = isFound ? '#ff2d8a' : '#ffd12e';
  context.fill();
  context.lineWidth = radius * 0.2;
  context.strokeStyle = '#17181a';
  context.stroke();
  context.fillStyle = isFound ? '#fff' : '#17181a';
  context.font = `900 ${radius * 1.5}px system-ui`;
  context.textAlign = 'center';
  context.textBaseline = 'middle';
  context.fillText(symbol, x, y + radius * 0.08);
};

const drawNorth = (context: MapContext, [x, y]: number[]) => {
  context.font = '800 24px system-ui';
  context.textAlign = 'center';
  context.textBaseline = 'middle';
  context.strokeStyle = '#14171a';
  context.lineWidth = 6;
  context.lineJoin = 'round';
  context.strokeText('С', x, y);
  context.fillStyle = '#fff';
  context.fillText('С', x, y);
};

/** миникарта: город, вода, находки, полиция, стрелка игрока */
export function drawMinimap() {
  if (race.enabled) return race.map?.mini(paintMapTiles);
  const miniCanvas = queryElement<HTMLCanvasElement>('#mini');
  const context = miniCanvas.getContext('2d')!;
  const { battle } = hooks;
  if (battle && miniCanvas.clientWidth && miniCanvas.width != minimapSize(miniCanvas.clientWidth)) {
    miniCanvas.width = miniCanvas.height = minimapSize(miniCanvas.clientWidth);
  }
  const canvasSize = miniCanvas.width;
  const minimapBackSize = battle ? backSize(canvasSize) : CITY_BACK_SIZE;
  const palette = battle ? BATTLE_PALETTE : CITY_PALETTE;
  const pixelScale = battle
    ? canvasSize / 2 / battleReach(placementState.playerMode, player.eyeHeight)
    : 1.6 *
      (player.eyeHeight > 200 ? 0.4 : hooks.police.wanted ? (placementState.playerMode == 'car' ? 1.5 : 2.4) : 1) *
      2 *
      mapPixelsPerMeter;
  if (
    pixelScale != minimapScale ||
    Math.max(Math.abs(player.x - minimapCenterX), Math.abs(player.y - minimapCenterY)) > (minimapBackSize - canvasSize) / 2 / pixelScale
  ) {
    minimapScale = pixelScale;
    minimapCenterX = player.x;
    minimapCenterY = player.y;
    const halfSpan = minimapBackSize / 2 / pixelScale;
    minimapBackCanvas ??= document.createElement('canvas');
    if (minimapBackCanvas.width != minimapBackSize) {
      minimapBackCanvas.width = minimapBackCanvas.height = minimapBackSize;
    }
    const backContext = minimapBackCanvas.getContext('2d')!;
    backContext.setTransform(1, 0, 0, 1, 0, 0);
    backContext.fillStyle = palette.ground;
    backContext.fillRect(0, 0, minimapBackSize, minimapBackSize);
    backContext.setTransform(
      pixelScale,
      0,
      0,
      -pixelScale,
      minimapBackSize / 2 - minimapCenterX * pixelScale,
      minimapBackSize / 2 + minimapCenterY * pixelScale,
    );
    paintMapTiles(
      backContext,
      ...([
        minimapCenterX - halfSpan - CITY_MIN_X,
        minimapCenterY - halfSpan - CITY_MIN_Y,
        minimapCenterX + halfSpan - CITY_MIN_X,
        minimapCenterY + halfSpan - CITY_MIN_Y,
      ].map((edge) => Math.floor(edge / TILE_SIZE)) as [number, number, number, number]),
      0,
      palette,
    );
  }
  context.setTransform(1, 0, 0, 1, 0, 0);
  context.fillStyle = '#1b1d20';
  context.fillRect(0, 0, canvasSize, canvasSize);
  context.translate(canvasSize / 2, canvasSize / 2);
  context.rotate(-player.yaw);
  context.drawImage(
    minimapBackCanvas,
    -minimapBackSize / 2 - (player.x - minimapCenterX) * pixelScale,
    -minimapBackSize / 2 + (player.y - minimapCenterY) * pixelScale,
  );
  if (floodState.waterLevel > 0) {
    context.setTransform(1, 0, 0, 1, 0, 0);
    context.fillStyle = 'rgba(52,110,160,.42)';
    context.fillRect(0, 0, canvasSize, canvasSize);
  }
  context.setTransform(1, 0, 0, 1, canvasSize / 2, canvasSize / 2);
  {
    const yawCos = Math.cos(player.yaw);
    const yawSin = Math.sin(player.yaw);
    const innerRadius = canvasSize / 2 - 22;
    let nearestFind = null;
    if (hudState.placeScenes) {
      for (const { description: place } of hudState.placeScenes.entries) {
        if (place.hidden || !hudState.placeScenes.on(place)) {
          continue;
        }
        const dx = (place.x - player.x) * pixelScale;
        const dy = (player.y - place.y) * pixelScale;
        const x = dx * yawCos + dy * yawSin;
        const y = dy * yawCos - dx * yawSin;
        const distance = vectorLength(x, y);
        const isFound = hudState.placeScenes.found[place.id];
        if (distance < innerRadius) {
          drawBadge(context, x, y, isFound ? 11 : 15, isFound ? '★' : '?', isFound);
        }
        if (!isFound && (!nearestFind || distance < nearestFind[2])) {
          nearestFind = [x, y, distance];
        }
      }
    }
    if (nearestFind && nearestFind[2] >= innerRadius) {
      drawBadge(context, (nearestFind[0] / nearestFind[2]) * innerRadius, (nearestFind[1] / nearestFind[2]) * innerRadius, 15, '?');
    }
  }
  if (battle) {
    drawNorth(context, northPlace(player.yaw, canvasSize / 2 - 18));
  }
  hooks.police.drawMap(context, pixelScale, canvasSize / 2 - 14);
  if (battle) {
    context.scale(1.4, 1.4);
  }
  context.fillStyle = battle ? '#fff' : '#ff5a3c';
  context.strokeStyle = battle ? '#14171a' : '#fff';
  context.lineWidth = 2.5;
  context.beginPath();
  context.moveTo(0, -13);
  context.lineTo(9, 10);
  context.lineTo(0, 5);
  context.lineTo(-9, 10);
  context.closePath();
  context.fill();
  context.stroke();
}
