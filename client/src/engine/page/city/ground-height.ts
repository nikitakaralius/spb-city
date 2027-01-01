import { roadSurface } from '../../shared/driving/road-surface.ts';
import { buildBridgeCeiling } from '../../shared/city/road-fixes.ts';
import { Matrix4, Vector3 } from 'three';
import { vectorLength } from '../../shared/math/vector-length.ts';
import { CITY_MIN_X, CITY_MIN_Y, TILE_COLUMNS, TILE_ROWS, TILE_SIZE, projectLonLat, tileIndexAt } from '../../shared/city/grid.ts';
import { distanceOutsideCity } from './bounds.ts';
import { distanceToSegment, rememberByCell } from './cells.ts';
import { queryElement } from '../boot/page-context.ts';
import { tileStreamingState } from '../tiles/tile-streaming.ts';
import { placePlayer, placementState, player, setPlayerMode } from '../player/placement.ts';
import { showToast } from '../ui/hud.ts';
import { streetLightsState, towerLightSpots } from '../render/street-lights.ts';
import { launchShip, riverFestivalState } from '../places/river-festival.ts';
import { clamp } from '../../shared/math/scalar.ts';
import type { City } from '../../shared/city/decode.ts';
import type { LeafEdges } from '../render/night-lights/create-night-lights/tower-lights.ts';
import type { PierIndex } from './bridge-piers.ts';
import type { Road, WaterPolygon } from '../../shared/city/decode/roads-and-water.ts';
import type { Vec2, Vec3 } from '../../shared/math/vec3.ts';
import type { BridgeCeiling } from '../../shared/city/road-fixes.ts';

/** Дворцовый мост от воркера: где стоит, где петли крыльев и ось, вокруг которой они поднимаются. */
export interface PalaceBridge {
  /** начало x, y и косинус с синусом направления */
  at: number[];
  startBank: number[];
  endBank: number[];
  bridgeLength: number;
  leafStart: number;
  leafEnd: number;
  startHinge: number[];
  endHinge: number[];
  axis: number[];
  /** w: точка моста в координатах сцены, ставится при приёме памятников */
  fixedSpan?: { w: (along: number, across: number) => Vec2 };
}

export const groundHeightState = {
  isInsidePier: undefined! as PierIndex | ((x: number, y: number) => boolean),
  bridgeRaise: 0,
  bridgeRaiseGoal: 0,
  isBridgeRaisedByPlayers: false,
  palaceBridge: undefined as PalaceBridge | undefined,
};

const isInsideWaterAreas = (areas: WaterPolygon[], x: number, y: number) => {
  let isInside = false;
  for (const area of areas) {
    const points = area.outline;
    for (let i = 0, previous = points.length - 2; i < points.length; previous = i, i += 2) {
      if (
        points[i + 1] > y != points[previous + 1] > y &&
        x < ((points[previous] - points[i]) * (y - points[i + 1])) / (points[previous + 1] - points[i + 1]) + points[i]
      ) {
        isInside = !isInside;
      }
    }
  }
  return isInside;
};

/** Клетка без берега целиком вода или целиком суша. По клетке с берегом ответ зависит от точки, для неё остаются контуры плитки. */
const createWaterLookup = (city: City) =>
  rememberByCell<boolean | WaterPolygon[]>(({ x, y, reach }) => {
    const areas = city.waterByTile.get(tileIndexAt(x, y));
    if (!areas) {
      return false;
    }
    for (const { outline } of areas) {
      for (let i = 0, previous = outline.length - 2; i < outline.length; previous = i, i += 2) {
        const dx = outline[i] - outline[previous];
        const dy = outline[i + 1] - outline[previous + 1];
        if (distanceToSegment(x, y, outline[previous], outline[previous + 1], dx, dy) < reach) {
          return areas;
        }
      }
    }
    return isInsideWaterAreas(areas, x, y);
  });

let waterCity: City | undefined, waterAt: ReturnType<typeof createWaterLookup>;

/** точка внутри контура воды, за городом берётся край */
export function isWaterAt(x: number, y: number) {
  if (distanceOutsideCity(x, y) >= 0) {
    x = clamp(x, CITY_MIN_X + 1, CITY_MIN_X + TILE_COLUMNS * TILE_SIZE - 1);
    y = clamp(y, CITY_MIN_Y + 1, CITY_MIN_Y + TILE_ROWS * TILE_SIZE - 1);
  }
  const { city } = tileStreamingState;
  if (city !== waterCity) {
    waterCity = city;
    waterAt = createWaterLookup(city);
  }
  const water = waterAt(x, y);
  return typeof water == 'object' ? water !== null && isInsideWaterAreas(water, x, y) : water;
}

export const elevatedRoadsByTile = new Map<number, Road[]>();

export const roadsByTile = new Map<number, Road[]>();

groundHeightState.isInsidePier = () => false;

/** отрезок приподнятой дороги: начало, вектор, высоты и до какого расстояния от оси тянется полотно */
interface DeckPiece {
  road: Road;
  x: number;
  y: number;
  dx: number;
  dy: number;
  startHeight: number;
  rise: number;
  reach: number;
}

const deckPiecesOf = (road: Road): DeckPiece[] => {
  const pieces: DeckPiece[] = [];
  const points = road.points;
  for (let i = 0; i < points.length - 2; i += 2) {
    const startHeight = road.z ? road.z[i / 2] : 0;
    const endHeight = road.z ? road.z[i / 2 + 1] : 0;
    if (!road.isBridge && startHeight < 0.3 && endHeight < 0.3) {
      continue;
    }
    pieces.push({
      road,
      x: points[i],
      y: points[i + 1],
      dx: points[i + 2] - points[i],
      dy: points[i + 3] - points[i + 1],
      startHeight,
      rise: endHeight - startHeight,
      reach: road.w / 2 + (road.own ? 0.5 : road.isOverWater ? 2.1 : 0.9),
    });
  }
  return pieces;
};

const createDeckLookup = () =>
  rememberByCell(({ x, y, reach }) =>
    (elevatedRoadsByTile.get(tileIndexAt(x, y)) || [])
      .flatMap(deckPiecesOf)
      .filter((piece) => distanceToSegment(x, y, piece.x, piece.y, piece.dx, piece.dy) < reach + piece.reach),
  );

let deckCity: City | undefined, deckAt: ReturnType<typeof createDeckLookup>;

/** точка над крыльями Дворцового моста: разведённые, они дорогой не считаются */
const isOverRaisedLeaves = (road: Road, x: number, y: number) => {
  const { palaceBridge, bridgeRaise } = groundHeightState;
  if (!palaceBridge || !(bridgeRaise > 0.02) || !road.nameIndex || tileStreamingState.city.names[road.nameIndex - 1] != 'Дворцовый мост') {
    return false;
  }
  const { startBank, endBank, bridgeLength, leafStart, leafEnd } = palaceBridge;
  const alongBridge = ((x - startBank[0]) * (endBank[0] - startBank[0]) + (y - startBank[1]) * (endBank[1] - startBank[1])) / bridgeLength;
  return alongBridge > leafStart && alongBridge < leafEnd;
};

/** высота полотна моста под точкой, минус 9 если нет */
export function roadDeckHeightAt(x: number, y: number, maxHeight: number) {
  const { city } = tileStreamingState;
  if (city !== deckCity) {
    deckCity = city;
    deckAt = createDeckLookup();
  }
  let highest = -9;
  const pieces = deckAt(x, y);
  if (!pieces) {
    return highest;
  }
  for (const piece of pieces) {
    const t = clamp(((x - piece.x) * piece.dx + (y - piece.y) * piece.dy) / (piece.dx * piece.dx + piece.dy * piece.dy + 1e-9), 0, 1);
    if (vectorLength(piece.x + piece.dx * t - x, piece.y + piece.dy * t - y) >= piece.reach) {
      continue;
    }
    const deckHeight = piece.startHeight + piece.rise * t + 0.15;
    if (deckHeight < maxHeight + 1.1 && deckHeight > highest && !isOverRaisedLeaves(piece.road, x, y)) {
      highest = deckHeight;
    }
  }
  return highest;
}

let surfaceCity: City | undefined, vehicleSurface: ReturnType<typeof roadSurface>;
export function vehicleGroundAt(x: number, y: number, maxHeight: number) {
  const city = tileStreamingState.city;
  if (!city) return groundHeightAt(x, y, maxHeight);
  if (city !== surfaceCity) {
    surfaceCity = city;
    vehicleSurface = roadSurface(city, buildBridgeCeiling(city.roads) as BridgeCeiling | undefined);
  }
  return vehicleSurface(x, y, maxHeight - .35, isWaterAt,
    groundHeightState.bridgeRaise > .02 ? groundHeightState.palaceBridge : null);
}

export function groundHeightAt(x: number, y: number, maxHeight: number) {
  const deckHeight = roadDeckHeightAt(x, y, maxHeight);
  return isWaterAt(x, y) ? (deckHeight > -9 ? deckHeight : null) : Math.max(deckHeight, 0.15);
}

/** попадает ли точка моста на соседнюю дорогу той же высоты */
export function isOnAnotherRoad(ownRoad: Road, x: number, y: number, height: number, directionX: number, directionY: number) {
  for (const road of elevatedRoadsByTile.get(tileIndexAt(x, y)) || []) {
    if (road === ownRoad || road.roadClass > 4) {
      continue;
    }
    const points = road.points;
    for (let i = 0; i < points.length - 2; i += 2) {
      const dx = points[i + 2] - points[i];
      const dy = points[i + 3] - points[i + 1];
      const pieceLength = vectorLength(dx, dy) || 1;
      const along = ((x - points[i]) * dx + (y - points[i + 1]) * dy) / pieceLength;
      if (along < 0 || along > pieceLength) {
        continue;
      }
      if (
        Math.abs((x - points[i]) * dy - (y - points[i + 1]) * dx) / pieceLength <
          road.w / 2 + (Math.abs(directionX * dx + directionY * dy) / pieceLength > 0.9 ? 2.6 : -0.2) &&
        Math.abs((road.z ? road.z[i / 2] + ((road.z[i / 2 + 1] - road.z[i / 2]) * along) / pieceLength : 0) - height) < 1.3
      ) {
        return true;
      }
    }
  }
  return false;
}

const roadsNearCache = new Map<number, Set<Road>>();

/** дороги в плитках вокруг точки */
export const roadsNear = (x: number, y: number, tileRadius: number) => {
  const key = (Math.floor((x - CITY_MIN_X) / TILE_SIZE) * 10000 + Math.floor((y - CITY_MIN_Y) / TILE_SIZE)) * 2 + tileRadius;
  let roads = roadsNearCache.get(key);
  if (roads) {
    return roads;
  }
  if (roadsNearCache.size > 60) {
    roadsNearCache.clear();
  }
  roadsNearCache.set(key, (roads = new Set<Road>()));
  for (let rowOffset = -tileRadius; rowOffset <= tileRadius; rowOffset++) {
    for (let columnOffset = -tileRadius; columnOffset <= tileRadius; columnOffset++) {
      for (const road of roadsByTile.get(tileIndexAt(x + columnOffset * TILE_SIZE, y + rowOffset * TILE_SIZE)) || []) {
        roads.add(road);
      }
    }
  }
  return roads;
};

/** название ближайшей улицы */
export function streetNameAt(x: number, y: number, maxDistance = 45) {
  let nearest = maxDistance;
  let nameIndex = 0;
  for (const road of roadsNear(x, y, 0)) {
    if (!road.nameIndex) {
      continue;
    }
    const points = road.points;
    for (let i = 0; i < points.length - 2; i += 2) {
      const dx = points[i + 2] - points[i];
      const dy = points[i + 3] - points[i + 1];
      const t = clamp(((x - points[i]) * dx + (y - points[i + 1]) * dy) / (dx * dx + dy * dy + 1e-9), 0, 1);
      const distance = vectorLength(points[i] + dx * t - x, points[i + 1] + dy * t - y) - road.w / 2;
      if (distance < nearest) {
        nearest = distance;
        nameIndex = road.nameIndex;
      }
    }
  }
  return nameIndex ? tileStreamingState.city.names[nameIndex - 1] : '';
}

/** адрес и название дома, на который смотрит игрок */
export function addressInFront(x: number, y: number) {
  const buildings = tileStreamingState.city.buildings;
  const lookX = Math.sin(player.yaw);
  const lookY = Math.cos(player.yaw);
  let bestScore = 28;
  let address: '' | string[] = '';
  for (let rowOffset = -1; rowOffset < 2; rowOffset++) {
    for (let columnOffset = -1; columnOffset < 2; columnOffset++) {
      const tileIndex = tileIndexAt(x + columnOffset * 250, y + rowOffset * 250);
      const firstBuilding = buildings.firstInTile[tileIndex];
      if (!(firstBuilding === undefined || firstBuilding < 0)) {
        for (let buildingIndex = firstBuilding; buildingIndex < firstBuilding + buildings.countInTile[tileIndex]; buildingIndex++) {
          const nameIndex = buildings.name!.get(buildingIndex);
          if (buildings.houseNumberIndex[buildingIndex] < 0 && !nameIndex) {
            continue;
          }
          const ringStart = buildings.ring[buildings.firstRing[buildingIndex]];
          const ringEnd = buildings.ring[buildings.firstRing[buildingIndex] + 1];
          if (!(Math.abs(buildings.pointX[ringStart] - x) > 140 || Math.abs(buildings.pointY[ringStart] - y) > 140)) {
            for (let pointIndex = ringStart; pointIndex < ringEnd; pointIndex++) {
              const nextPoint = pointIndex + 1 < ringEnd ? pointIndex + 1 : ringStart;
              const dx = buildings.pointX[nextPoint] - buildings.pointX[pointIndex];
              const dy = buildings.pointY[nextPoint] - buildings.pointY[pointIndex];
              const t = clamp(
                ((x - buildings.pointX[pointIndex]) * dx + (y - buildings.pointY[pointIndex]) * dy) / (dx * dx + dy * dy + 1e-9),
                0,
                1,
              );
              const toWallX = buildings.pointX[pointIndex] + dx * t - x;
              const toWallY = buildings.pointY[pointIndex] + dy * t - y;
              const distance = vectorLength(toWallX, toWallY);
              const score = distance + (distance > 1 ? 5 - (5 * (toWallX * lookX + toWallY * lookY)) / distance : 0);
              if (score < bestScore) {
                bestScore = score;
                address = [
                  buildings.houseNumberIndex[buildingIndex] >= 0
                    ? tileStreamingState.city.names[buildings.street[buildingIndex] - 1] +
                      ', ' +
                      tileStreamingState.city.nums[buildings.houseNumberIndex[buildingIndex]]
                    : '',
                  nameIndex ? tileStreamingState.city.names[nameIndex - 1] : '',
                ];
              }
            }
          }
        }
      }
    }
  }
  return address;
}

const distanceToPalaceBridge = () => vectorLength(player.x + 430, player.y - 240);

/** разводит или сводит мост, пешехода с моста убирает на берег */
export function raisePalaceBridge(isRaised: boolean) {
  groundHeightState.isBridgeRaisedByPlayers = isRaised;
  if (isRaised == !!groundHeightState.bridgeRaiseGoal) {
    return;
  }
  groundHeightState.bridgeRaiseGoal = isRaised ? 1 : 0;
  queryElement('#bbr').classList.toggle('on', !!groundHeightState.bridgeRaiseGoal);
  showToast(groundHeightState.bridgeRaiseGoal ? 'Дворцовый мост разводится, идёт бриг с алыми парусами' : 'Дворцовый мост сводится');
  if (groundHeightState.bridgeRaiseGoal) {
    launchShip();
    riverFestivalState.burstDelay = 8;
  }
  if (isRaised && placementState.playerMode == 'walk' && distanceToPalaceBridge() < 130) {
    placePlayer(-262, 196, 287);
  }
}

/** разводит или сводит мост и подводит к нему игрока */
export function togglePalaceBridge() {
  if (placementState.playerMode == 'sub') {
    placementState.playerMode = 'walk';
  }
  raisePalaceBridge(!groundHeightState.bridgeRaiseGoal);
  const distance = distanceToPalaceBridge();
  if (
    groundHeightState.bridgeRaiseGoal &&
    placementState.playerMode != 'boat' &&
    (distance > 900 || (placementState.playerMode == 'walk' && distance > 450))
  ) {
    if (placementState.playerMode == 'fly') {
      setPlayerMode('walk');
    }
    placePlayer(-262, 196, 287);
  }
}

export const bridgeLeaves: [leafMatrix: Matrix4, hinge: number[], side: number][] = [];

/** поворачивает створки Дворцового моста и сообщает подсветке их положение */
export function stepPalaceBridge(dt: number) {
  if (!groundHeightState.palaceBridge) {
    return;
  }
  const gap = groundHeightState.bridgeRaiseGoal - groundHeightState.bridgeRaise;
  if (Math.abs(gap) > 0.0001) {
    groundHeightState.bridgeRaise = clamp(groundHeightState.bridgeRaise + (Math.sign(gap) * dt) / 9, 0, 1);
  }
  const openness = groundHeightState.bridgeRaise * groundHeightState.bridgeRaise * (3 - 2 * groundHeightState.bridgeRaise);
  const axis = new Vector3(...groundHeightState.palaceBridge.axis as Vec3).normalize();
  for (const [leafMatrix, hinge, side] of bridgeLeaves) {
    leafMatrix
      .makeTranslation(hinge[0], hinge[1], hinge[2])
      .multiply(new Matrix4().makeRotationAxis(axis, side * openness * 0.76))
      .multiply(new Matrix4().makeTranslation(-hinge[0], -hinge[1], -hinge[2]));
  }
  if (streetLightsState.nightLights) {
    if (!streetLightsState.nightLights.lightCounts.leaf && bridgeLeaves.length) {
      const [hingeA, hingeB] = bridgeLeaves.map((bridgeLeaf) => bridgeLeaf[1]);
      const halfSpan = [(hingeB[0] - hingeA[0]) / 2, 0, (hingeB[2] - hingeA[2]) / 2];
      streetLightsState.nightLights.addTowerLights({
        tower: [...projectLonLat(30.1781, 59.98703), 10],
        tips: towerLightSpots,
        leaf: bridgeLeaves.map(([leafMatrix, hinge], leafIndex): LeafEdges => [
          leafMatrix,
          hinge,
          halfSpan.map((component) => (leafIndex ? -component * 0.99 : component * 0.99)),
          [axis.x * 14.6, 0, axis.z * 14.6],
        ]),
      });
    } else if (streetLightsState.nightLights.lightCounts.leaf && Math.abs(gap) > 0.0001) {
      streetLightsState.nightLights.lightCounts.leaf();
    }
  }
}
