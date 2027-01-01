import { isClearedSpot, removedWaterRings } from '../binary-format.ts';
import type { CityPack } from './packed-streams.ts';
import type { RoadControls, RoadEdge, RoadRules } from '../../driving/road-traffic.ts';

/** дорога: ломаная с шириной, полосами и высотами */
export interface Road {
  /** 0 магистраль, 1..3 улицы, 4 дворы, 5 рельсы и съезды, 6 пешеходные */
  roadClass: number;
  isBridge: boolean;
  isOneWay: boolean;
  isOverWater: boolean;
  w: number;
  laneCount: number;
  /** номер названия плюс один, 0: без названия */
  nameIndex: number;
  points: Float32Array;
  z: Float32Array | null;
  index: number;
  /** правила движения и знаки, есть только в сборке с городом */
  rules?: RoadRules;
  controls?: RoadControls;
  peakHeight?: number;
  trackLift?: number;
  maxSidewalkOffset?: number;
  /** бортики: сторона, от и до вдоль дороги */
  bord?: number[][];
  /** нормали стыка на концах по номеру точки */
  joins?: Record<number, number[]>;
  dry?: number;
  /** полотно моста строится отдельно */
  own?: number;
  in?: number;
  wide?: number;
  isShortNetwork?: number;
  clipDashes?: boolean;
  /** дальше то, что посчитано при первом обращении */
  edges?: RoadEdge[];
  sidewalkOffsets?: Map<number, number>;
  parkingOccupancy?: number;
  nearbySegments?: NearbySegment[];
  bounds?: number[];
  activity?: RoadActivity;
}

/** отрезок чужой дороги рядом */
export type NearbySegment = [road: Road, x: number, y: number, dx: number, dy: number, length: number, z0: number, z1: number];

/** оживлённость улицы */
export interface RoadActivity {
  busyness: number;
  b: number;
  embankmentFactor: number;
  industrial: number;
}

/** многоугольник воды, у каждого ребра свой вид берега */
export interface WaterPolygon {
  hole: number;
  outline: Float32Array;
  bankKinds: Uint8Array;
}

/** ось реки или канала */
export interface WaterLine {
  nameIndex: number;
  points: number[];
}

/** точка на улице: вид, место, число при точке */
export type StreetNode = [kind: number, x: number, y: number, value: number];

/** дороги с шириной, полосами и высотами мостов */
export const readRoads = ({ header, openStream }: CityPack) => {
  const roadStream = openStream('g_rd');
  const roadPointStream = openStream('g_rp');
  const roadHeightStream = openStream('g_rz');
  const roads: Road[] = [];
  let curX = 0;
  let curY = 0;
  for (let roadId = 0; roadId < header.roads; roadId++) {
    const flags = roadStream.readUnsigned();
    const width = roadStream.readUnsigned() / 2;
    const lanes = roadStream.readUnsigned();
    const nameId = roadStream.readUnsigned();
    const size = roadStream.readUnsigned();
    const hasHeights = roadStream.readUnsigned();
    const points = new Float32Array(size * 2);
    const heights = hasHeights ? new Float32Array(size) : null;
    for (let k = 0; k < size; k++) {
      curX += roadPointStream.readSigned();
      curY += roadPointStream.readSigned();
      points[k * 2] = curX / 4;
      points[k * 2 + 1] = curY / 4;
      if (hasHeights) {
        heights![k] = roadHeightStream.readUnsigned() / 5;
      }
    }
    roads.push({
      roadClass: flags & 7,
      isBridge: !!(flags & 8) || roadId == 16669 || roadId == 16677,
      isOneWay: !!(flags & 16),
      isOverWater: !!(flags & 32),
      w: width,
      laneCount: lanes,
      nameIndex: nameId,
      points,
      z: heights,
      index: roadId,
      edges: undefined,
      sidewalkOffsets: undefined,
    });
  }
  return roads;
};

/** ломаные трамвайных и железных путей */
export const readPolylines = ({ openStream }: CityPack, key: string, count: number, scale: number) => {
  const stream = openStream(key);
  const lines: Float32Array[] = [];
  let x = 0;
  let y = 0;
  for (let i = 0; i < count; i++) {
    const size = stream.readUnsigned();
    const points = new Float32Array(size * 2);
    for (let k = 0; k < size; k++) {
      x += stream.readSigned();
      y += stream.readSigned();
      points[k * 2] = x / scale;
      points[k * 2 + 1] = y / scale;
    }
    lines.push(points);
  }
  return lines;
};

/** вода по плиткам: многоугольники с видом берега у каждого ребра */
export const readWaterByTile = ({ header, openStream }: CityPack) => {
  const waterStream = openStream('g_wt');
  const waterPointStream = openStream('g_wp');
  const waterByTile = new Map<number, WaterPolygon[]>();
  let curX = 0;
  let curY = 0;
  for (let i = 0, tileId = 0; i < header.wt; i++) {
    tileId += waterStream.readUnsigned();
    let ringCount = waterStream.readUnsigned();
    const polygons: WaterPolygon[] = [];
    for (; ringCount--;) {
      const packed = waterStream.readUnsigned();
      const size = packed >> 1;
      const points = new Float32Array(size * 2);
      const edges = new Uint8Array(size);
      for (let k = 0; k < size; k++) {
        curX += waterPointStream.readSigned();
        curY += waterPointStream.readSigned();
        points[k * 2] = curX / 4;
        points[k * 2 + 1] = curY / 4;
        edges[k] = waterStream.readUnsigned();
      }
      if (!removedWaterRings.has(points[0] + ',' + points[1])) {
        polygons.push({
          hole: packed & 1,
          outline: points,
          bankKinds: edges,
        });
      }
    }
    waterByTile.set(tileId, polygons);
  }
  return waterByTile;
};

/** оси рек и каналов с названиями */
export const readWaterLines = ({ header, openStream }: CityPack) => {
  const waterLineStream = openStream('g_wl');
  const waterLines: WaterLine[] = [];
  let curX = 0;
  let curY = 0;
  for (let i = 0; i < header.wl; i++) {
    const nameId = waterLineStream.readUnsigned();
    const size = waterLineStream.readUnsigned();
    const points: number[] = [];
    for (let k = 0; k < size; k++) {
      curX += waterLineStream.readSigned();
      curY += waterLineStream.readSigned();
      points.push(curX * 4, curY * 4);
    }
    waterLines.push({
      nameIndex: nameId,
      points,
    });
  }
  return waterLines;
};

/** точки на улицах: вид, место и число при точке */
export const readStreetNodes = ({ header, openStream }: CityPack) => {
  const nodeStream = openStream('g_nd');
  const streetNodes: StreetNode[] = [];
  let curX = 0;
  let curY = 0;
  for (let i = 0; i < header.nd; i++) {
    const packed = nodeStream.readUnsigned();
    curX += nodeStream.readSigned();
    curY += nodeStream.readSigned();
    if (!((packed & 7) > 4 && isClearedSpot(curX / 2, curY / 2))) {
      streetNodes.push([packed & 7, curX / 2, curY / 2, packed >> 3]);
    }
  }
  return streetNodes;
};
