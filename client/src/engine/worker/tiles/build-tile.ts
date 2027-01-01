import { cityEnabled } from '../../shared/driving/enabled.ts';
import { roadClear } from './street.ts';
import { voLayer } from '../facades/layer.ts';
import { addBuildings } from './build-tile/buildings.ts';
import { packWalls } from './build-tile/walls.ts';
import { addLand, addEmbankments } from './build-tile/embankments.ts';
import { plantTrees } from './build-tile/trees.ts';
import { CITY_MIN_X, CITY_MIN_Y, TILE_COLUMNS, TILE_SIZE } from '../../shared/city/grid.ts';
import { releaseBuffer } from '../../shared/geometry/mesh-unpack.ts';
import { buildFences } from '../props/fences.ts';
import { buildBridgeApproach } from '../landmarks/nevsky-bridge.ts';
import { buildRailwayBridge } from '../places/construction-works.ts';
import { buildGardenHedges, overlapsSummerGarden } from '../landmarks/central-sights.ts';
import { workerCityState } from './worker-city.ts';
import { TileMeshBuilder, roadSegmentsAt } from './tile-geometry.ts';
import { PooledArray } from './grid-index.ts';
import { toClipperPath } from '../geometry/polygon-clipping.ts';
import { appendRoofCaps } from '../geometry/buildings.ts';
import { buildingsState } from '../geometry/buildings/kit.ts';
import { addRoad } from '../geometry/roads.ts';
import { isInPond, paintGroundMask } from './ground-mask.ts';
import { addBox, outbuildingContext } from '../geometry/facades.ts';
import { placeStreetLamps } from '../props/street-lamps.ts';
import { SKIPPED_BRIDGES } from './exclusions.ts';
import { sortTrianglesBySize } from './build-tile/sort-triangles.ts';
import type { Buildings } from '../../shared/city/decode/buildings.ts';
import type { OutbuildingContext } from '../geometry/facades.ts';
import type { WaterPolygon } from '../../shared/city/decode/roads-and-water.ts';

/** всё, чем пользуются части плитки */
export interface TileParts {
  tile: number;
  originX: number;
  originY: number;
  buildings: Buildings;
  firstBuilding: number;
  roadSegments: number[];
  context: OutbuildingContext;
  /** стены, по шестнадцать чисел */
  wallData: PooledArray<Float64Array>;
  mesh: TileMeshBuilder;
  roofItems: number[];
  dormerList: number[];
  ponds: WaterPolygon[];
  groundMesh: TileMeshBuilder;
  parapetSegments: number[];
  stairSpots: number[];
  groundMask: Uint8ClampedArray;
}

/** строит всю геометрию плитки: дома, воду, дороги, деревья */
export function buildTile(tile: number) {
  const column = tile % TILE_COLUMNS;
  const row = (tile / TILE_COLUMNS) | 0;
  const originX = CITY_MIN_X + column * TILE_SIZE;
  const originY = CITY_MIN_Y + row * TILE_SIZE;
  const buildings = workerCityState.workerCity.buildings;
  const transfers: ArrayBuffer[] = [];
  const wallData = new PooledArray(Float64Array, 32768);
  const mesh = new TileMeshBuilder();
  const roofItems: number[] = [];
  const dormerList: number[] = [];
  const roadSegments = roadSegmentsAt(tile);
  const context = outbuildingContext(tile);
  mesh.wallData = wallData;
  buildingsState.roofCapture = workerCityState.workerCity.cap ? [] : null;
  const firstBuilding = buildings.firstInTile[tile];
  const topY = addBuildings({
    tile,
    originX,
    originY,
    buildings,
    firstBuilding,
    roadSegments,
    context,
    wallData,
    mesh,
    roofItems,
    dormerList,
  });
  const { wallCount, walls, cornices } = packWalls(wallData, transfers);
  const landMesh = new TileMeshBuilder();
  const groundMesh = new TileMeshBuilder();
  const ponds = workerCityState.workerCity.waterByTile.get(tile) || [];
  const pondPaths = ponds.map((pond) => toClipperPath(pond.outline, originX, originY));
  addLand(ponds, pondPaths, landMesh);

  const fenceSegments: number[] = [];
  buildFences(groundMesh, originX, originY, TILE_SIZE, fenceSegments);
  const parapetSegments: number[] = [];
  const stairSpots: number[] = [];
  addEmbankments({ ponds, originX, originY, groundMesh, tile, parapetSegments, stairSpots });
  if (overlapsSummerGarden(originX, originY, TILE_SIZE)) {
    buildGardenHedges(groundMesh, addBox, {
      originX,
      originY,
      tileSize: TILE_SIZE,
    });
  }
  buildRailwayBridge(groundMesh, addBox, {
    originX,
    originY,
    tileSize: TILE_SIZE,
    wet: (x: number, y: number) => isInPond(Math.floor((x - CITY_MIN_X) / TILE_SIZE) + Math.floor((y - CITY_MIN_Y) / TILE_SIZE) * TILE_COLUMNS, x, y),
  });
  for (const road of workerCityState.roadsByTileWorkerCity.get(tile) || []) {
    if (
      (road.isBridge || road.z) &&
      !SKIPPED_BRIDGES.has(workerCityState.workerCity.nameSkip && workerCityState.workerCity.nameSkip[road.nameIndex])
    ) {
      addRoad(groundMesh, road, originX, originY, tile);
    }
  }
  buildBridgeApproach(groundMesh, addBox, originX, originY, TILE_SIZE);
  const groundMask = paintGroundMask(tile, 256, false, originX, originY);
  const trees = plantTrees({ originX, originY, groundMask, tile, roadSegments });
  if (cityEnabled) roadClear.trees(trees, workerCityState.roadsByTileWorkerCity.get(tile), originX, originY);
  const treeArray = new Float32Array(trees);
  const maskImage = new Uint16Array(65536);
  for (let i = 0; i < 65536; i++) {
    maskImage[i] = ((groundMask[i * 4] >> 3) << 11) | ((groundMask[i * 4 + 1] >> 3) << 6) | ((groundMask[i * 4 + 2] >> 3) << 1) | 1;
  }
  transfers.push(treeArray.buffer, maskImage.buffer);
  releaseBuffer(groundMask.buffer);
  const roofItemArray = new Float32Array(roofItems);
  transfers.push(roofItemArray.buffer);
  const dormerArray = new Float32Array(dormerList);
  transfers.push(dormerArray.buffer);
  const lamps = placeStreetLamps(tile);
  const lampArray = new Float32Array(lamps);
  const parapetArray = new Float32Array(parapetSegments);
  const stairArray = new Float32Array(stairSpots);
  const fenceArray = new Float32Array(fenceSegments);
  transfers.push(fenceArray.buffer, lampArray.buffer, parapetArray.buffer, stairArray.buffer);
  const buildingEnd = mesh.indices.length;
  mesh.join(groundMesh);
  const totalEnd = mesh.indices.length;
  const [groundEnd, largeEnd, mediumEnd, smallEnd, coarseEnd] = sortTrianglesBySize(mesh, buildingEnd, totalEnd);
  const land = landMesh.out(transfers);
  if (land) {
    mesh.add(land);
  }
  const roofCaps = buildingsState.roofCapture ? appendRoofCaps(mesh, originX, originY) : null;
  if (voLayer) voLayer.compact(tile, mesh);
  buildingsState.roofCapture = null;
  return [
    {
      tileIndex: tile,
      kind: 0,
      originX,
      originY,
      top: topY,
      walls,
      corn: cornices,
      wallCount,
      roofIndexCount: buildingEnd,
      fullRangeEnd: totalEnd,
      roofIndexStart: groundEnd,
      startWithoutTiny: largeEnd,
      startWithoutSmall: mediumEnd,
      startWithoutMedium: smallEnd,
      compactRangeStart: coarseEnd,
      roofCapRange: roofCaps,
      roof: mesh.out(transfers),
      land,
      groundImage: maskImage,
      trees: treeArray,
      chimneys: roofItemArray,
      dormersAndAntennas: dormerArray,
      lamps: lampArray,
      parapets: parapetArray,
      waterStairs: stairArray,
      fences: fenceArray,
    },
    transfers,
  ] satisfies [object, ArrayBuffer[]];
}
