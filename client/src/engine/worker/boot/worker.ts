import { cityEnabled } from '../../shared/driving/enabled.ts';
import { roadArt } from '../tiles/street.ts';
import { SKIPPED_BRIDGES } from '../tiles/exclusions.ts';
import { buildPalaceBridge } from '../landmarks/city-landmarks/build-palace-bridge.ts';
import { tileIndexAt } from '../../shared/city/grid.ts';
import { decodeCity } from '../../shared/city/decode.ts';
import { buildTrafficSignals } from '../../shared/traffic/signals.ts';
import { releaseBuffer } from '../../shared/geometry/mesh-unpack.ts';
import { patchDistrictBuilding } from '../../shared/city/district-data.ts';
import { spitPavedAreas } from '../../shared/landmarks/elagin-palace.ts';
import { embankmentPavedAreas } from '../../shared/landmarks/park-300-embankment.ts';
import { strelnaPavedAreas } from '../../shared/landmarks/datsan-yard.ts';
import { gardenPavedAreas } from '../../shared/city/garden-plantings.ts';
import { getFountains } from '../../shared/city/fountains.ts';
import { flattenWrongBuildings } from '../../shared/city/flattened-buildings.ts';
import { buildPowerWires, decodeDistrictSync, decodeExtraAreas } from '../tiles/district-helpers.ts';
import { decodeGroundAreas } from '../landmarks/outer-landmarks.ts';
import { lakhtaSiteAreas } from '../landmarks/lakhta-center.ts';
import { buildFacadeAtlas } from '../props/shop-windows.ts';
import { buildFoliageAtlas } from '../props/trees.ts';
import { makeHeightProfile } from '../geometry/mesh-processing.ts';
import { handleBuildRequest } from '../tiles/worker-pipeline/handle-build-request.ts';
import { encodedTileData } from '../tiles/tile-data.ts';
import { workerCityState } from '../tiles/worker-city.ts';
import { bucketByGrid, createGridIndex } from '../tiles/grid-index.ts';
import { makeJunctionTest } from '../geometry/roads.ts';
import { buildTile } from '../tiles/build-tile.ts';
import { buildStreetTile } from '../tiles/build-street-tile.ts';
import type { BridgeDeck } from '../../shared/driving/road-strips.ts';
import type { CityPaths } from '../../shared/city/decode/map-layers.ts';
import type { DiameterSection } from '../landmarks/outer-landmarks.ts';
import type { LandmarkTag } from '../../shared/landmarks/landmark-reply.ts';
import type { WorkerReply } from './worker-reply.ts';

/** просьба построить памятники; без preview, more, box и far строятся главные */
export interface LandmarkBuildRequest {
  /** стены Зимнего дворца: отрезки x, y, x, y */
  win: number[][];
  bridgeProfile: number[][];
  /** районы за пределами плиток, сжатые */
  sub: string;
  /** дальности ближнего и среднего вида; без них просьба пропускается */
  near?: number[];
  tags: LandmarkTag[];
  /** где стоит игрок */
  at: number[];
  needsOcclusion?: unknown;
  diameterSections?: DiameterSection[];
  preview?: number;
  /** пары: номер клетки у страницы и ключ клетки */
  more?: number[][];
  src?: number;
  nearCircle?: number[] | null;
  box?: number;
  far?: number;
  /** первый свободный номер клетки */
  no?: number;
}

/** та же просьба с готовым профилем разводного моста */
export type PreparedLandmarkRequest = LandmarkBuildRequest & { prof: ReturnType<typeof makeHeightProfile> };

interface TextureJob {
  foliageAtlasSize: 1024 | 2048;
  canvasOptions: CanvasRenderingContext2DSettings;
  landmarkRequest?: undefined;
  raw?: undefined;
}

interface LandmarkJob {
  foliageAtlasSize?: undefined;
  landmarkRequest: LandmarkBuildRequest;
  raw?: undefined;
}

/** данные города: приходят воркеру плиток первыми */
interface CityJob {
  foliageAtlasSize?: undefined;
  landmarkRequest?: undefined;
  raw: ArrayBuffer;
  sub: string;
  skipDiameterLamps: boolean;
  cap: boolean;
  clearSpots: number[][];
  viewCorridors: number[][];
}

/** плитка: kind 1 улица, 0 дома */
interface TileJob {
  foliageAtlasSize?: undefined;
  landmarkRequest?: undefined;
  raw?: undefined;
  tileIndex: number;
  kind: number;
}

/** задания, которые страница шлёт воркеру */
export type WorkerJob = TextureJob | LandmarkJob | CityJob | TileJob;

/** у глобальной postMessage в типах страницы другая форма */
type PostReply = (reply: WorkerReply, transfer?: Transferable[]) => void;

onmessage = (incoming: MessageEvent<WorkerJob>) => {
  const message = incoming.data;
  if (message.foliageAtlasSize) {
    const facadeAtlas = buildFacadeAtlas(message.canvasOptions);
    const foliageAtlas = buildFoliageAtlas(message.foliageAtlasSize);
    (postMessage as PostReply)([facadeAtlas, foliageAtlas], [facadeAtlas.buffer, foliageAtlas.buffer]);
    return;
  }
  if (message.landmarkRequest) {
    if (message.landmarkRequest.near) {
      handleBuildRequest(
        {
          ...message.landmarkRequest,
          prof: makeHeightProfile(message.landmarkRequest.bridgeProfile),
        },
        (data, transfer) => (postMessage as PostReply)(data, transfer),
      ).catch((error) =>
        (postMessage as PostReply)({
          error: String((error && error.message) || error),
        }),
      );
    }
    return;
  }
  if (message.raw) {
    workerCityState.workerCity = decodeCity(new Uint8Array(message.raw), true);
    releaseBuffer(message.raw);
    if (message.sub) {
      const railData = decodeDistrictSync(message.sub);
      workerCityState.workerCity.rail.push(...railData.railLines);
      workerCityState.areasByTile = bucketByGrid(railData.footprints, (item) => item.outline, 1);
      workerCityState.linesByTile = bucketByGrid(buildPowerWires(railData.powerLines), (line) => [line[0], line[1], line[3], line[4]], 1);
      patchDistrictBuilding(workerCityState.workerCity, tileIndexAt);
    }
    flattenWrongBuildings(workerCityState.workerCity, tileIndexAt);
    workerCityState.extraClearSpots = (message.clearSpots || []).concat(getFountains().map((item) => [item.x, item.y, item.w ? 15 : item.r + 1]));
    workerCityState.squaresByTile = bucketByGrid(
      decodeGroundAreas().concat(spitPavedAreas, lakhtaSiteAreas, strelnaPavedAreas, gardenPavedAreas, embankmentPavedAreas),
      (item) => item.outline,
      2,
    );
    workerCityState.viewCorridors = message.viewCorridors || [];
    workerCityState.zayachyFlag = message.skipDiameterLamps;
    workerCityState.workerCity.cap = message.cap;
    workerCityState.workerCity.nameSkip = ['']
      .concat(workerCityState.workerCity.names)
      .map((streetName) => (streetName == 'Дворцовый мост' ? streetName : ''));
    workerCityState.roadsByTileWorkerCity = bucketByGrid(workerCityState.workerCity.roads, (road) => road.points, 30);
    {
      const patches = workerCityState.workerCity.paths;
      workerCityState.workerCity.paths = null as unknown as CityPaths;
      workerCityState.pathsByTile = createGridIndex(
        patches.count,
        (i: number) => {
          let minX = 1000000000;
          let minY = 1000000000;
          let maxX = -1000000000;
          let maxY = -1000000000;
          for (let k = patches.a[i]; k < patches.a[i + 1]; k += 2) {
            const x = patches.coordinates[k];
            const y = patches.coordinates[k + 1];
            minX = Math.min(minX, x);
            maxX = Math.max(maxX, x);
            minY = Math.min(minY, y);
            maxY = Math.max(maxY, y);
          }
          return [minX, minY, maxX, maxY];
        },
        4,
        (i: number) => ({
          kind: patches.types[i],
          path: patches.coordinates.subarray(patches.a[i], patches.a[i + 1]),
        }),
      );
    }
    if (cityEnabled) {
      const city = workerCityState.workerCity;
      workerCityState.paintTracks = bucketByGrid(city.tram, line => line, 30);
      roadArt.prepareTracks!(workerCityState.roadsByTileWorkerCity, workerCityState.paintTracks);
      roadArt.prepareDeck!(buildPalaceBridge(null, true) as BridgeDeck, city.roads.find(road =>
        road.isBridge && road.z && road.points.length > 10 && SKIPPED_BRIDGES.has(city.nameSkip[road.nameIndex])));
    }
    workerCityState.tramTracksByTile = bucketByGrid(workerCityState.workerCity.tram, (line) => line, 4);
    workerCityState.railwaysByTile = bucketByGrid(workerCityState.workerCity.rail, (line) => line, 4);
    workerCityState.passagesByTileWorkerCity = bucketByGrid(workerCityState.workerCity.passages, (item) => item.path, 1);
    workerCityState.isInTunnel = makeJunctionTest();
    workerCityState.stairsByTile = bucketByGrid(buildTrafficSignals(workerCityState.workerCity).list, (item) => [item[0], item[1]], cityEnabled ? 32 : 12);
    {
      const nodes = workerCityState.workerCity.streetNodes;
      const nodeCount = nodes.length;
      const positions = new Float32Array(nodeCount * 2);
      const types = new Uint8Array(nodeCount);
      const extras = new Uint16Array(nodeCount);
      nodes.forEach((node: number[], i: number) => {
        types[i] = node[0];
        positions[i * 2] = node[1];
        positions[i * 2 + 1] = node[2];
        extras[i] = node[3];
      });
      workerCityState.workerCity.streetNodes = nodes.filter((node: number[]) => node[0] == 4);
      workerCityState.pointsByTile = createGridIndex(
        nodeCount,
        (i: number) => [positions[i * 2], positions[i * 2 + 1], positions[i * 2], positions[i * 2 + 1]],
        1,
        (i: number) => [types[i], positions[i * 2], positions[i * 2 + 1], extras[i]],
      );
    }
    workerCityState.lampsByTile = bucketByGrid(workerCityState.workerCity.pointsOfInterest, (item) => [item[0], item[1]], 1);
    if (encodedTileData) {
      const extraData = decodeExtraAreas(encodedTileData);
      ((target, source) => {
        for (const [key, items] of source) {
          const existing = target.get(key);
          if (existing) {
            existing.push(...items);
          } else {
            target.set(key, items);
          }
        }
      })(
        workerCityState.areasByTile,
        bucketByGrid(extraData.areas, (item) => item.outline, 1),
      );
      for (const [key, items] of bucketByGrid(extraData.paths, (item) => item.path, 4)) {
        workerCityState.pathsByTile.add(key, items);
      }
    }
    (postMessage as PostReply)({
      ready: 1,
    });
    return;
  }
  try {
    const [result, transferList] = message.kind ? buildStreetTile(message.tileIndex) : buildTile(message.tileIndex);
    (postMessage as PostReply)(result, transferList);
  } catch (error) {
    (postMessage as PostReply)({
      error: String((error && (error as Error).stack) || error),
      tileIndex: message.tileIndex,
      kind: message.kind,
    });
  }
};
