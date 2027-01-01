import { cityEnabled } from '../../shared/driving/enabled.ts';
import { roadClear } from './street.ts';
import { addMarkings } from './build-street-tile/markings.ts';
import { voLayer } from '../facades/layer.ts';
import { outlineRoads } from './build-street-tile/road-outline.ts';
import { cutCityBlocks, addBlockGround, addRoadwayGround } from './build-street-tile/city-blocks.ts';
import { createRoadRibbon } from './build-street-tile/road-ribbon.ts';
import { addRoadSurfaces } from './build-street-tile/road-surfaces.ts';
import { addCrosswalks } from './build-street-tile/crosswalks.ts';
import { addPassages } from './build-street-tile/passages.ts';
import { createEntranceTest, createParkTest, createLandmarkTest } from './build-street-tile/no-parking-zones.ts';
import { parkAlongRoads, removeCarsInsideBuildings } from './build-street-tile/roadside-parking.ts';
import { fillYards } from './build-street-tile/yards.ts';
import { placePorchesAndBalconies, removePorchesUnderRoads } from './build-street-tile/porches-and-balconies.ts';
import { placeWindowTrim } from './build-street-tile/window-trim.ts';
import { addIcicles } from './build-street-tile/icicles.ts';
import { createNearestRoadFinder, createRoadwayTest } from './build-street-tile/road-probes.ts';
import { placeMappedObjects } from './build-street-tile/mapped-objects.ts';
import { placeTrafficSignals } from './build-street-tile/traffic-signals.ts';
import { placeParkBenches } from './build-street-tile/park-benches.ts';
import { addArchGates } from './build-street-tile/arch-gates.ts';
import { addSiteFences } from './build-street-tile/site-fences.ts';
import { placeStreetProps } from './build-street-tile/street-props.ts';
import { createWireDrawer, addContactNetwork } from './build-street-tile/overhead-wires.ts';
import { placePlaygrounds } from './build-street-tile/playgrounds.ts';
import { buildSignsWithLights, packInstances, packGroundMask, collectYardPaths } from './build-street-tile/tile-output.ts';
import { CITY_MIN_X, CITY_MIN_Y, TILE_COLUMNS, TILE_SIZE } from '../../shared/city/grid.ts';
import { MeshBuilder } from '../../shared/geometry/mesh-builder.ts';
import { facadeTrimBuilders } from '../../shared/geometry/facade-trim.ts';
import { isOnBridgeApproach } from '../landmarks/nevsky-bridge.ts';
import { createStreetKit } from '../props/street-clutter.ts';
import { createLooseKit } from '../props/loose-placement.ts';
import { extendStreetKit } from '../props/sidewalk-furniture/extend-street-kit.ts';
import { createYardKit } from '../places/courtyards.ts';
import { getStatuePrototypes } from '../landmarks/central-sights.ts';
import { workerCityState } from './worker-city.ts';
import { SubTileMeshBuilder, TileMeshBuilder, roadSegmentsAt } from './tile-geometry.ts';
import { collectObstacleCells } from './obstacle-cells.ts';
import { clipperScale, toClipperPath } from '../geometry/polygon-clipping.ts';
import { liftLinesOntoBridges } from '../geometry/roads.ts';
import { paintGroundMask } from './ground-mask.ts';
import { addBox } from '../geometry/facades.ts';
import type { Path } from 'clipper-lib';
import type { Buildings } from '../../shared/city/decode/buildings.ts';
import type { ExtendedStreetKit } from '../props/sidewalk-furniture/extend-street-kit.ts';
import type { NearestRoadFinder } from './build-street-tile/road-probes.ts';
import type { Road, WaterPolygon } from '../../shared/city/decode/roads-and-water.ts';
import type { TramTrack } from '../../shared/driving/road-render.ts';
import type { Rasterize } from '../../shared/driving/road-obstacles.ts';

/** экземпляры предметов по видам, восемь чисел на предмет */
export type StreetInstances = Record<'stop' | 'bench', number[]> & Record<string, number[]>;

/** свободные предметы, по пять чисел на предмет */
export type LooseProps = number[] & {
  /** доставляет мелочь у детских площадок */
  yard?: () => void;
};

/** предметы улиц и дворов плитки */
export type TilePropKit = ExtendedStreetKit & ReturnType<typeof createYardKit>;

/** всё, чем пользуются части уличного слоя */
export interface StreetTileParts {
  tile: number;
  originX: number;
  originY: number;
  tileUnits: number;
  roads: Road[];
  tramLines: TramTrack[];
  roadPolygons: Path[];
  ponds: WaterPolygon[];
  pondPaths: Path[];
  blocks: Path[];
  tileSquare: Path[];
  ground: TileMeshBuilder;
  decals: TileMeshBuilder;
  snowMesh: TileMeshBuilder;
  solids: SubTileMeshBuilder;
  propKit: TilePropKit;
  looseProps: LooseProps;
  cars: number[];
  instances: StreetInstances;
  segments: number[];
  buildings: Buildings;
  /** первый дом плитки, меньше нуля если домов нет */
  first: number;
  /** занятые места лепнины, чтобы не ставить её дважды */
  busy: Set<string>;
  transfers: ArrayBuffer[];
  isInTile: PlaceTest;
  isAtEntrance: PlaceTest;
  isInPark: PlaceTest;
  isNearLandmark: PlaceTest;
  isOnRoad: PlaceTest;
  isOnRoadway: PlaceTest;
  isOnLawn: PlaceTest;
  findNearestRoad: NearestRoadFinder;
  addInstance: AddInstance;
  addRoadRibbon: ReturnType<typeof createRoadRibbon>;
  addWire: ReturnType<typeof createWireDrawer>;
}

/** место предмета с карты вдобавок к частям плитки */
export interface MappedObjectParts extends StreetTileParts {
  x: number;
  y: number;
}

export type PlaceTest = (x: number, y: number) => boolean;

export type AddInstance = (kind: string, x: number, y: number, height: number, angle: number, ...extra: number[]) => void;

/** уличный слой плитки: дороги, тротуары, машины, реквизит, провода */
export function buildStreetTile(tile: number) {
  const column = tile % TILE_COLUMNS;
  const row = (tile / TILE_COLUMNS) | 0;
  const originX = CITY_MIN_X + column * TILE_SIZE;
  const originY = CITY_MIN_Y + row * TILE_SIZE;
  const transfers: ArrayBuffer[] = [];
  const ground = new TileMeshBuilder();
  const decals = new TileMeshBuilder();
  const roads = (workerCityState.roadsByTileWorkerCity.get(tile) || []).filter((road) => road.roadClass < 6);
  const groundMask = paintGroundMask(tile, 1024, true, originX, originY);
  const ponds = workerCityState.workerCity.waterByTile.get(tile) || [];
  const pondPaths = ponds.map((pond) => toClipperPath(pond.outline, originX, originY));
  const tileUnits = TILE_SIZE * clipperScale;
  const tramLines = liftLinesOntoBridges(tile, roads);
  const roadPolygons = outlineRoads({ tramLines, originX, originY, roads });
  const { blocks, tileSquare } = cutCityBlocks({ tileUnits, roadPolygons, tile, originX, originY });
  addBlockGround({ blocks, pondPaths, tileUnits, ground });
  addRoadwayGround({ ponds, tileSquare, pondPaths, ground });
  const addRoadRibbon = createRoadRibbon({ tile, originX, originY, decals, roads });
  addRoadSurfaces({ roads, addRoadRibbon, tramLines, tile });
  if (!cityEnabled) addCrosswalks({ tile, originX, originY, roads, decals });
  addPassages({ tile, originX, originY, ground });
  const solids = new SubTileMeshBuilder();
  const snowMesh = new TileMeshBuilder();
  const propKit = extendStreetKit(solids, addBox, snowMesh, decals, createStreetKit(solids, addBox, snowMesh)) as TilePropKit;
  const looseProps: LooseProps = [];
  Object.assign(propKit, createLooseKit(looseProps, originX, originY), createYardKit(solids, addBox, propKit));
  const onLane = cityEnabled && roadClear.corridor(roads).overlaps;
  if (onLane) roadClear.props(propKit, solids, collectObstacleCells as unknown as Rasterize, onLane, originX, originY);
  const isAtEntrance = createEntranceTest(originX, originY, tile);
  const isInPark = createParkTest(tile);
  const isNearLandmark = createLandmarkTest(originX, originY);
  const cars: number[] = [];
  parkAlongRoads({ tile, roads, isAtEntrance, isInPark, isNearLandmark, originX, originY, cars });
  fillYards({ tile, originX, originY, isAtEntrance, ponds, cars, isInPark, isNearLandmark, decals, solids, propKit });
  const instances: StreetInstances = {
    panelBalcony: [],
    glazedBalcony: [],
    porch: [],
    ironBalcony: [],
    trafficLight: [],
    stop: [],
    metro: [],
    stat: [],
    bust: [],
    bench: [],
    crossingSign: [],
    play: [],
    swing: [],
    mdoor: [],
    metroStairs: [],
  };
  const segments = roadSegmentsAt(tile);
  const buildings = workerCityState.workerCity.buildings;
  const first = buildings.firstInTile[tile];
  const isInTile = (x: number, y: number) => x >= originX && x < originX + TILE_SIZE && y >= originY && y < originY + TILE_SIZE;
  const addInstance = (kind: string, x: number, y: number, height: number, angle: number, ...extra: number[]) =>
    (height < 0.6 && isOnBridgeApproach(x, y, 0.5)) || instances[kind].push(x - originX, height, -(y - originY), angle, ...extra);
  const busy = new Set<string>();
  placePorchesAndBalconies({ busy, first, buildings, tile, segments, addInstance });
  for (const kind in facadeTrimBuilders) {
    instances[kind] = [];
  }
  placeWindowTrim({ busy, first, buildings, tile, segments, addInstance });
  addIcicles({ first, originX, originY, buildings, tile, segments, snowMesh });
  const findNearestRoad = createNearestRoadFinder(roads);
  removePorchesUnderRoads({ tile, instances, originX, originY });
  const isOnRoad = (x: number, y: number) => {
    const near = findNearestRoad(x, y, 30);
    return !!near && near.distance < near.r.w / 2 + 0.3;
  };
  placeMappedObjects({ tile, isInTile, findNearestRoad, addInstance, buildings, instances, isOnRoad, originX, originY });
  const isOnRoadway = createRoadwayTest(roads);
  if (cityEnabled) addMarkings({tile, roads, tramLines, ground, decals, originX, originY, isInTile, addInstance, instances});
  else placeTrafficSignals({ tile, isInTile, isOnRoadway, findNearestRoad, addInstance, instances, originX, originY });
  const isOnLawn = (x: number, y: number) => {
    const pixel =
      (Math.min(1023, Math.max(0, Math.floor(((TILE_SIZE - (y - originY)) * 1024) / TILE_SIZE))) * 1024 +
        Math.min(1023, Math.max(0, Math.floor(((x - originX) * 1024) / TILE_SIZE)))) *
      4;
    return groundMask[pixel] > 200 && groundMask[pixel + 1] < 60 && groundMask[pixel + 2] < 60;
  };
  placeParkBenches({ originX, originY, addInstance, isInTile, tile, isOnLawn, segments });
  addArchGates({ first, buildings, tile, segments, originX, originY, isInTile, solids });
  addSiteFences({ solids, originX, originY, segments, tile, first, buildings });
  placeStreetProps({ instances, originX, originY, tile, segments, propKit, looseProps, roads, isOnLawn, cars, snowMesh });
  const addWire = createWireDrawer({ isInTile, decals, originX, originY });
  for (const wire of workerCityState.linesByTile.get(tile) || []) {
    addWire(...(wire as Parameters<typeof addWire>));
  }
  placePlaygrounds(tile, isInTile, addInstance);
  if (looseProps.yard) {
    looseProps.yard();
  }
  addContactNetwork({ isInTile, originX, originY, blocks, tile, isOnRoadway, ground, addWire, tramLines, roads });
  if (onLane) roadClear.detail(instances, looseProps, onLane, originX, originY);
  const looseArray = new Float32Array(looseProps);
  transfers.push(looseArray.buffer);
  const furniture = buildSignsWithLights({ tile, originX, originY, transfers, instances });
  const instanceArrays = packInstances(instances, transfers);
  removeCarsInsideBuildings({ cars, tile, originX, originY });
  const carArray = new Float32Array(cars);
  const { grassBits, maskImage } = packGroundMask(groundMask);
  transfers.push(maskImage.buffer, carArray.buffer, grassBits.buffer);
  const yardData = collectYardPaths(tile, isInTile);
  if (voLayer) voLayer.append(tile, buildings, ground, originX, originY);
  const solidData = solids.out(transfers);
  return [
    {
      tileIndex: tile,
      kind: 1 as const,
      solidCells: solidData ? collectObstacleCells(solidData, transfers) : null,
      loose: looseArray,
      yardPaths: new Float32Array(yardData),
      seat: new Float32Array(propKit.seats || []),
      vases: new Float32Array(propKit.vases || []),
      originX,
      originY,
      ground: ground.out(transfers),
      prop: solidData,
      snow: snowMesh.out(transfers),
      decals: decals.out(transfers),
      groundImage: maskImage,
      grassMask: grassBits,
      park: carArray,
      inst: instanceArrays,
      statueGeometries: instanceArrays.stat || instanceArrays.bust ? getStatuePrototypes(MeshBuilder) : 0,
      ...furniture,
    },
    transfers,
  ] satisfies [object, ArrayBuffer[]];
}
